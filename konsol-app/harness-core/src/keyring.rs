//! OS keyring integration without external crate dependencies.
//!
//! Backends:
//! - Linux: `secret-tool` (Freedesktop Secret Service via DBus; prefers
//!   `/usr/bin/secret-tool`, respects `SUBQ_SECRET_TOOL_BIN` for testing).
//! - macOS: `/usr/bin/security` (Keychain). Writes use `security -i` over
//!   stdin with hex-encoded bytes and strict length bounds so the line stays
//!   well below SecurityTool's 4096-byte buffer and the secret never appears
//!   in process argv.
//! - Windows: Windows Credential Manager (`CredWriteW`/`CredReadW`/`CredDeleteW`)
//!   via `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` P/Invoke.
//!   Secrets travel only on stdin, never in argv or script text.
//!
//! Error handling invariant: raw helper stderr is NEVER returned to callers;
//! only fixed messages and allowlisted numeric exit/Win32 codes are surfaced.

pub const SERVICE: &str = "savant-harness";
pub const ACCOUNT: &str = "subq";
pub const LABEL: &str = "Savant-Harness SubQ API key";

/// Upper bound on API key length (hex-encoded length <= 1024 bytes, well under
/// macOS SecurityTool's 4096-byte interactive line buffer).
pub const MAX_KEY_BYTES: usize = 512;
#[cfg(any(target_os = "macos", test))]
const MAX_MACOS_SCRIPT_BYTES: usize = 2048;

/// Validate a key before storing it in any OS keyring.
/// Never echoes the rejected key value in error messages.
pub fn validate_key(key: &str) -> Result<&str, String> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    if trimmed.len() > MAX_KEY_BYTES {
        return Err(format!("API key exceeds the {MAX_KEY_BYTES}-byte limit."));
    }
    if !trimmed.is_ascii() || trimmed.bytes().any(|b| b <= 0x20 || b == 0x7f) {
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
fn macos_store_script(key: &str) -> Result<String, String> {
    let checked = validate_key(key)?;
    let hex = hex_encode(checked.as_bytes());
    let script = format!(
        "add-generic-password -U -s \"{SERVICE}\" -a \"{ACCOUNT}\" -l \"{LABEL}\" -X {hex}\n"
    );
    if script.len() > MAX_MACOS_SCRIPT_BYTES {
        return Err("API key is too long for macOS Keychain input.".to_string());
    }
    Ok(script)
}

/// Extract an allowlisted numeric Win32 error code from helper stderr;
/// ignores all other text so raw stderr can never leak into user-facing errors.
#[cfg(any(target_os = "windows", test))]
fn extract_win32_code(stderr: &[u8]) -> Option<u32> {
    let text = std::str::from_utf8(stderr).ok()?.trim();
    let digits = text.strip_prefix("Win32 error ")?.trim();
    if !digits.is_empty() && digits.len() <= 10 && digits.bytes().all(|b| b.is_ascii_digit()) {
        digits.parse().ok()
    } else {
        None
    }
}

// ---------------------------------------------------------------- Linux (secret-tool)

#[cfg(target_os = "linux")]
mod platform {
    use super::{ACCOUNT, LABEL, SERVICE};
    use crate::paths::scrub_secret_env;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    fn secret_tool_bin() -> PathBuf {
        if let Some(custom) = std::env::var_os("SUBQ_SECRET_TOOL_BIN").filter(|s| !s.is_empty()) {
            return PathBuf::from(custom);
        }
        let abs = PathBuf::from("/usr/bin/secret-tool");
        if abs.is_file() {
            abs
        } else {
            PathBuf::from("secret-tool")
        }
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
                    let mut id_cmd = Command::new("/usr/bin/id");
                    scrub_secret_env(&mut id_cmd);
                    id_cmd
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
        scrub_secret_env(&mut cmd);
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
        scrub_secret_env(&mut cmd);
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
            let code = out.status.code().unwrap_or(-1);
            Err(format!("Could not save the key to the system keyring (exit {code})."))
        }
    }

    pub fn clear() -> Result<(), String> {
        let mut cmd = Command::new(secret_tool_bin());
        scrub_secret_env(&mut cmd);
        apply_dbus_env(&mut cmd);
        let out = cmd
            .args(["clear", "service", SERVICE, "account", ACCOUNT])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .output()
            .map_err(|_| "Keyring tool (secret-tool) is unavailable.".to_string())?;
        if !out.status.success() && !out.stderr.iter().all(|b| b.is_ascii_whitespace()) {
            let code = out.status.code().unwrap_or(-1);
            return Err(format!("Could not remove the key from the system keyring (exit {code})."));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- macOS (security / Keychain)

#[cfg(target_os = "macos")]
mod platform {
    use super::{macos_store_script, ACCOUNT, SERVICE};
    use crate::paths::scrub_secret_env;
    use std::io::Write;
    use std::process::{Command, Stdio};

    const SECURITY_BIN: &str = "/usr/bin/security";
    const ERR_SEC_ITEM_NOT_FOUND: i32 = 44;

    pub fn lookup() -> Option<String> {
        let mut cmd = Command::new(SECURITY_BIN);
        scrub_secret_env(&mut cmd);
        let out = cmd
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
        let script = macos_store_script(key)?;
        let mut cmd = Command::new(SECURITY_BIN);
        scrub_secret_env(&mut cmd);
        let mut child = cmd
            .arg("-i")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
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
        let stderr = String::from_utf8_lossy(&out.stderr);
        if !out.status.success() || stderr.contains("SecKeychain") || stderr.contains("security: ") {
            let code = out.status.code().unwrap_or(-1);
            return Err(format!("Could not save the key to macOS Keychain (exit {code})."));
        }
        Ok(())
    }

    pub fn clear() -> Result<(), String> {
        let mut cmd = Command::new(SECURITY_BIN);
        scrub_secret_env(&mut cmd);
        let out = cmd
            .args(["delete-generic-password", "-s", SERVICE, "-a", ACCOUNT])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .map_err(|_| "Keychain tool (/usr/bin/security) is unavailable.".to_string())?;
        if out.status.success() || out.status.code() == Some(ERR_SEC_ITEM_NOT_FOUND) {
            return Ok(());
        }
        let code = out.status.code().unwrap_or(-1);
        Err(format!("Could not remove the key from macOS Keychain (exit {code})."))
    }
}

// ---------------------------------------------------------------- Windows (Credential Manager via PowerShell P/Invoke)

#[cfg(target_os = "windows")]
mod platform {
    use super::{extract_win32_code, ACCOUNT, LABEL, SERVICE};
    use crate::paths::{scrub_secret_env, system_powershell};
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
        let ps = system_powershell()?;
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             [Console]::InputEncoding=[System.Text.UTF8Encoding]::new($false); \
             [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false); \
             Add-Type -TypeDefinition @'\n{CRED_TYPE_CS}\n'@; \
             {body}"
        );
        let mut cmd = Command::new(ps);
        scrub_secret_env(&mut cmd);
        let mut child = cmd
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Windows Credential Manager helper is unavailable.".to_string())?;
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
            match extract_win32_code(&out.stderr) {
                Some(code) => Err(format!("Could not save the key to Windows Credential Manager (Win32 error {code}).")),
                None => Err("Could not save the key to Windows Credential Manager.".to_string()),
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
            match extract_win32_code(&out.stderr) {
                Some(code) => Err(format!("Could not remove the key from Windows Credential Manager (Win32 error {code}).")),
                None => Err("Could not remove the key from Windows Credential Manager.".to_string()),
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
    fn validates_format_and_length_without_echoing_secret() {
        assert_eq!(validate_key("  sk-test-123  ").unwrap(), "sk-test-123");
        assert!(validate_key("   ").is_err());

        for bad in [
            "sk-bad-SENTINEL\nkey",
            "sk-bad-SENTINEL\rkey",
            "sk-bad-SENTINEL\0key",
            "sk-bad-SENTINEL key",
            "sk-bad-SENTINEL-ş",
        ] {
            let err = validate_key(bad).unwrap_err();
            assert!(!err.contains("SENTINEL"), "error leaked secret fragment: {err}");
        }

        let long_key = format!("sk-long-SENTINEL-{}", "a".repeat(MAX_KEY_BYTES));
        let err = validate_key(&long_key).unwrap_err();
        assert!(!err.contains("SENTINEL") && err.contains(&MAX_KEY_BYTES.to_string()), "{err}");
        assert!(macos_store_script(&long_key).is_err());

        assert_eq!(hex_encode(b"Ab0"), "416230");
        let script = macos_store_script("sk-abc_123").unwrap();
        assert!(script.len() <= MAX_MACOS_SCRIPT_BYTES && script.len() < 4096);
        assert!(script.contains("-X 736b2d6162635f313233"));
        assert!(!script.contains("sk-abc_123"));
        assert!(!script.contains("quit"));
    }

    #[test]
    fn win32_error_filter_allows_digits_only() {
        assert_eq!(extract_win32_code(b"Win32 error 5\r\n"), Some(5));
        assert_eq!(extract_win32_code(b"Win32 error 1168"), Some(1168));
        assert_eq!(extract_win32_code(b"Win32 error 5 secret-leak"), None);
        assert_eq!(extract_win32_code(b"sk-secret-value-leaked"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_store_and_clear_never_echo_helper_stderr_or_argv_secret() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("harness-kr-neg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("fake-secret-tool");
        let argv_log = dir.join("argv.log");
        // Read stdin first: a helper that exits early closes the pipe while the key is being written.
        let script = format!(
            "#!/bin/sh\ncat > /dev/null\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'STDERR-LEAK-SENTINEL-999\\n' >&2\nexit 17\n",
            argv_log.display()
        );
        std::fs::write(&fake, script).unwrap();
        let mut perms = std::fs::metadata(&fake).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&fake, perms).unwrap();

        let prev = std::env::var_os("SUBQ_SECRET_TOOL_BIN");
        // SAFETY: isolated env var read only by keyring tests in this process.
        unsafe { std::env::set_var("SUBQ_SECRET_TOOL_BIN", &fake) };
        let store_err = store("sk-fake-NEVER-IN-ERR-OR-ARGV-42").unwrap_err();
        let clear_err = clear().unwrap_err();
        match prev {
            Some(v) => unsafe { std::env::set_var("SUBQ_SECRET_TOOL_BIN", v) },
            None => unsafe { std::env::remove_var("SUBQ_SECRET_TOOL_BIN") },
        }

        let argv_seen = std::fs::read_to_string(&argv_log).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);

        assert!(!store_err.contains("STDERR-LEAK-SENTINEL") && !store_err.contains("NEVER-IN-ERR"), "{store_err}");
        assert!(store_err.contains("exit 17"), "{store_err}");
        assert!(!clear_err.contains("STDERR-LEAK-SENTINEL"), "{clear_err}");
        assert!(clear_err.contains("exit 17"), "{clear_err}");
        assert!(!argv_seen.contains("NEVER-IN-ERR"), "{argv_seen}");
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
