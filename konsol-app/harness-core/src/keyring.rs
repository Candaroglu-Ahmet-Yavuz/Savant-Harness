//! OS keyring integration without external crate dependencies.
//!
//! Backends:
//! - Linux: `secret-tool` (Freedesktop Secret Service via DBus).
//!   Respects `SUBQ_SECRET_TOOL_BIN` for testing.
//! - macOS: `/usr/bin/security` (Keychain). Writes use `security -i` over
//!   stdin with hex-encoded bytes so the secret never appears in process argv.
//! - Windows: Windows Credential Manager (`CredWriteW`/`CredReadW`/`CredDeleteW`)
//!   via PowerShell P/Invoke. Secrets travel only on stdin, never in argv.

pub const SERVICE: &str = "savant-harness";
pub const ACCOUNT: &str = "subq";
pub const LABEL: &str = "Savant-Harness SubQ API key";

/// Validate a key before storing it in any OS keyring.
pub fn validate_key(key: &str) -> Result<&str, String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err("The key contains invalid characters.".to_string());
    }
    Ok(trimmed)
}

#[cfg(any(target_os = "macos", test))]
fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(any(target_os = "macos", test))]
fn macos_store_script(key: &str) -> String {
    let hex = hex_encode(key.as_bytes());
    format!(
        "add-generic-password -U -s \"{SERVICE}\" -a \"{ACCOUNT}\" -l \"{LABEL}\" -X {hex}\nquit\n"
    )
}

// ---------------------------------------------------------------- Linux (secret-tool)

#[cfg(target_os = "linux")]
mod platform {
    use super::{ACCOUNT, LABEL, SERVICE};
    use std::io::Write;
    use std::path::Path;
    use std::process::{Command, Stdio};

    fn secret_tool_bin() -> String {
        std::env::var("SUBQ_SECRET_TOOL_BIN")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "secret-tool".to_string())
    }

    fn apply_dbus_env(cmd: &mut Command) {
        // A stale address (e.g. a dead /tmp/dbus-* socket inherited by a long-lived
        // terminal) must not block the keyring: fall back to the user bus.
        let has_dbus = std::env::var("DBUS_SESSION_BUS_ADDRESS")
            .map(|v| {
                let v = v.trim();
                if v.is_empty() {
                    return false;
                }
                match v.strip_prefix("unix:path=") {
                    Some(rest) => Path::new(rest.split(',').next().unwrap_or("")).exists(),
                    None => true,
                }
            })
            .unwrap_or(false);
        if !has_dbus {
            let uid = std::env::var("UID")
                .ok()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| {
                    Command::new("id")
                        .arg("-u")
                        .output()
                        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                        .unwrap_or_else(|_| "1000".into())
                });
            cmd.env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path=/run/user/{uid}/bus"));
        }
    }

    pub fn lookup() -> Option<String> {
        let mut cmd = Command::new(secret_tool_bin());
        apply_dbus_env(&mut cmd);
        let out = cmd
            .args(["lookup", "service", SERVICE, "account", ACCOUNT])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!key.is_empty()).then_some(key)
    }

    pub fn store(key: &str) -> Result<(), String> {
        let mut cmd = Command::new(secret_tool_bin());
        apply_dbus_env(&mut cmd);
        let mut child = cmd
            .args([
                "store",
                &format!("--label={LABEL}"),
                "service",
                SERVICE,
                "account",
                ACCOUNT,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Keyring tool (secret-tool) is unavailable.".to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(key.as_bytes())
                .map_err(|_| "Could not pass key to secret-tool.".to_string())?;
        }
        let out = child
            .wait_with_output()
            .map_err(|_| "Keyring operation failed.".to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if err.is_empty() {
                Err("Could not save the key to the system keyring.".into())
            } else {
                Err(format!("Could not save the key to the system keyring: {err}"))
            }
        }
    }

    pub fn clear() -> Result<(), String> {
        let mut cmd = Command::new(secret_tool_bin());
        apply_dbus_env(&mut cmd);
        let out = cmd
            .args(["clear", "service", SERVICE, "account", ACCOUNT])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|_| "Keyring tool (secret-tool) is unavailable.".to_string())?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if !err.is_empty() {
                return Err(format!("Could not remove the key from the system keyring: {err}"));
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- macOS (security / Keychain)

#[cfg(target_os = "macos")]
mod platform {
    use super::{macos_store_script, ACCOUNT, SERVICE};
    use std::io::Write;
    use std::process::{Command, Stdio};

    const SECURITY_BIN: &str = "/usr/bin/security";
    const ERR_SEC_ITEM_NOT_FOUND: i32 = 44;

    pub fn lookup() -> Option<String> {
        let out = Command::new(SECURITY_BIN)
            .args(["find-generic-password", "-s", SERVICE, "-a", ACCOUNT, "-w"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!key.is_empty()).then_some(key)
    }

    pub fn store(key: &str) -> Result<(), String> {
        let script = macos_store_script(key);
        let mut child = Command::new(SECURITY_BIN)
            .arg("-i")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Keychain tool (/usr/bin/security) is unavailable.".to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(script.as_bytes())
                .map_err(|_| "Could not pass key to macOS Keychain.".to_string())?;
        }
        let out = child
            .wait_with_output()
            .map_err(|_| "Keychain operation failed.".to_string())?;
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if !out.status.success() || stderr.contains("SecKeychain") || stderr.contains("security: ") {
            if stderr.is_empty() {
                return Err("Could not save the key to macOS Keychain.".into());
            }
            return Err(format!("Could not save the key to macOS Keychain: {stderr}"));
        }
        Ok(())
    }

    pub fn clear() -> Result<(), String> {
        let out = Command::new(SECURITY_BIN)
            .args(["delete-generic-password", "-s", SERVICE, "-a", ACCOUNT])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|_| "Keychain tool (/usr/bin/security) is unavailable.".to_string())?;
        if out.status.success() || out.status.code() == Some(ERR_SEC_ITEM_NOT_FOUND) {
            return Ok(());
        }
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if err.is_empty() {
            Err("Could not remove the key from macOS Keychain.".into())
        } else {
            Err(format!("Could not remove the key from macOS Keychain: {err}"))
        }
    }
}

// ---------------------------------------------------------------- Windows (Credential Manager via PowerShell P/Invoke)

#[cfg(target_os = "windows")]
mod platform {
    use super::{ACCOUNT, LABEL, SERVICE};
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const TARGET: &str = "savant-harness/subq";

    const CRED_TYPE_CS: &str = r#"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class SavantCred {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct CREDENTIAL {
        public UInt32 Flags;
        public UInt32 Type;
        public string TargetName;
        public string Comment;
        public System.Runtime.InteropServices.ComTypes.FILETIME LastWritten;
        public UInt32 CredentialBlobSize;
        public IntPtr CredentialBlob;
        public UInt32 Persist;
        public UInt32 AttributeCount;
        public IntPtr Attributes;
        public string TargetAlias;
        public string UserName;
    }
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool CredWriteW([In] ref CREDENTIAL cred, UInt32 flags);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool CredReadW(string target, UInt32 type, UInt32 reserved, out IntPtr cred);
    [DllImport("advapi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern bool CredDeleteW(string target, UInt32 type, UInt32 flags);
    [DllImport("advapi32.dll")]
    private static extern void CredFree(IntPtr buffer);

    public static int Write(string target, string user, string comment, string secret) {
        byte[] bytes = Encoding.Unicode.GetBytes(secret);
        IntPtr blob = Marshal.AllocCoTaskMem(bytes.Length);
        try {
            Marshal.Copy(bytes, 0, blob, bytes.Length);
            CREDENTIAL c = new CREDENTIAL();
            c.Type = 1; // CRED_TYPE_GENERIC
            c.TargetName = target;
            c.Comment = comment;
            c.CredentialBlobSize = (UInt32)bytes.Length;
            c.CredentialBlob = blob;
            c.Persist = 2; // CRED_PERSIST_LOCAL_MACHINE
            c.UserName = user;
            return CredWriteW(ref c, 0) ? 0 : Marshal.GetLastWin32Error();
        } finally {
            for (int i = 0; i < bytes.Length; i++) {
                Marshal.WriteByte(blob, i, 0);
                bytes[i] = 0;
            }
            Marshal.FreeCoTaskMem(blob);
        }
    }

    public static string Read(string target) {
        IntPtr ptr;
        if (!CredReadW(target, 1, 0, out ptr)) return null;
        try {
            CREDENTIAL c = (CREDENTIAL)Marshal.PtrToStructure(ptr, typeof(CREDENTIAL));
            if (c.CredentialBlob == IntPtr.Zero || c.CredentialBlobSize == 0) return "";
            byte[] bytes = new byte[c.CredentialBlobSize];
            Marshal.Copy(c.CredentialBlob, bytes, 0, bytes.Length);
            return Encoding.Unicode.GetString(bytes);
        } finally {
            CredFree(ptr);
        }
    }

    public static int Delete(string target) {
        return CredDeleteW(target, 1, 0) ? 0 : Marshal.GetLastWin32Error();
    }
}
"#;

    fn run_ps(body: &str, stdin_data: Option<&str>) -> Result<std::process::Output, String> {
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             [Console]::InputEncoding=[System.Text.UTF8Encoding]::new($false); \
             [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false); \
             Add-Type -TypeDefinition @'\n{CRED_TYPE_CS}\n'@; \
             {body}"
        );
        let mut child = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Windows Credential Manager helper (powershell.exe) is unavailable.".to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            if let Some(data) = stdin_data {
                stdin
                    .write_all(data.as_bytes())
                    .map_err(|_| "Could not pass key to Windows Credential Manager.".to_string())?;
            }
        }
        child
            .wait_with_output()
            .map_err(|_| "Windows Credential Manager operation failed.".to_string())
    }

    pub fn lookup() -> Option<String> {
        let body = format!("$v=[SavantCred]::Read('{TARGET}'); if ($null -eq $v) {{ exit 1 }}; [Console]::Out.Write($v)");
        let out = run_ps(&body, None).ok()?;
        if !out.status.success() {
            return None;
        }
        let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
        (!key.is_empty()).then_some(key)
    }

    pub fn store(key: &str) -> Result<(), String> {
        let _ = (SERVICE, ACCOUNT);
        let body = format!(
            "$k=[Console]::In.ReadToEnd(); \
             $rc=[SavantCred]::Write('{TARGET}','{ACCOUNT}','{LABEL}',$k); \
             if ($rc -ne 0) {{ [Console]::Error.Write(\"Win32 error $rc\"); exit 1 }}"
        );
        let out = run_ps(&body, Some(key))?;
        if out.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if err.is_empty() {
                Err("Could not save the key to Windows Credential Manager.".into())
            } else {
                Err(format!("Could not save the key to Windows Credential Manager: {err}"))
            }
        }
    }

    pub fn clear() -> Result<(), String> {
        let body = format!(
            "$rc=[SavantCred]::Delete('{TARGET}'); \
             if ($rc -ne 0 -and $rc -ne 1168) {{ [Console]::Error.Write(\"Win32 error $rc\"); exit 1 }}"
        );
        let out = run_ps(&body, None)?;
        if out.status.success() {
            Ok(())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if err.is_empty() {
                Err("Could not remove the key from Windows Credential Manager.".into())
            } else {
                Err(format!("Could not remove the key from Windows Credential Manager: {err}"))
            }
        }
    }
}

// ---------------------------------------------------------------- other OSes

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod platform {
    pub fn lookup() -> Option<String> {
        None
    }
    pub fn store(_key: &str) -> Result<(), String> {
        Err("System keyring is not supported on this OS; set SUBQ_API_KEY instead.".into())
    }
    pub fn clear() -> Result<(), String> {
        Err("System keyring is not supported on this OS.".into())
    }
}

pub fn lookup() -> Option<String> {
    platform::lookup()
}

pub fn store(key: &str) -> Result<(), String> {
    let trimmed = validate_key(key)?;
    platform::store(trimmed)
}

pub fn clear() -> Result<(), String> {
    platform::clear()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_and_encodes_without_exposing_raw_control_chars() {
        assert_eq!(validate_key("  sk-test-123  ").unwrap(), "sk-test-123");
        assert!(validate_key("   ").is_err());
        assert!(validate_key("sk-bad\nkey").is_err());
        assert_eq!(hex_encode(b"Ab0"), "416230");
        let script = macos_store_script("a\"b\\c");
        assert!(script.contains("-X 6122625c63"));
        assert!(!script.contains("a\"b\\c"));
    }

    /// Real OS keyring round-trip (macOS Keychain / Windows Credential Manager).
    /// Run explicitly in CI: `cargo test --locked keyring_roundtrip_smoke -- --ignored`.
    #[test]
    #[ignore]
    fn keyring_roundtrip_smoke() {
        let sample = "sk-ci-smoke-0123456789";
        let _ = clear();
        assert_eq!(lookup(), None);
        store(sample).expect("store smoke key");
        assert_eq!(lookup().as_deref(), Some(sample));
        clear().expect("clear smoke key");
        assert_eq!(lookup(), None);
    }
}
