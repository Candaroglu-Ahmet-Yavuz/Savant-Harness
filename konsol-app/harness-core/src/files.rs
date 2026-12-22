//! Read-only file access shared by `subq` and the desktop app: everything stays
//! inside one folder the user chose, and secret-looking or hidden files are refused.

use std::io::{BufRead, Read};
use std::path::{Component, Path, PathBuf};

pub const MAX_READ_BYTES: usize = 200_000;

#[cfg(windows)]
const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
#[cfg(windows)]
const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

/// The two tools a model may be given for reading, as OpenAI-style JSON.
pub const READ_TOOLS: &str = r#"[
 {"type":"function","function":{"name":"list_dir","description":"List files in a folder of the open folder.",
  "parameters":{"type":"object","properties":{"path":{"type":"string","description":"Relative path; . is the open folder."}},"required":["path"]}}},
 {"type":"function","function":{"name":"read_file","description":"Read a text file of the open folder, up to ~200 KB at a time. A cut answer says which line to continue from.",
  "parameters":{"type":"object","properties":{"path":{"type":"string","description":"Relative path."},"from_line":{"type":"integer","description":"First line to read; 1 or omitted starts at the top."}},"required":["path"]}}}
]"#;

/// True for reserved Windows device names (e.g. `CON`, `NUL`, `COM1.txt`, `LPT1`)
/// or names ending in a dot or space.
pub fn is_windows_reserved_name(name: &str) -> bool {
    if name.ends_with('.') || name.ends_with(' ') {
        return true;
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

#[cfg(windows)]
fn meta_is_hidden_or_system(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    (meta.file_attributes() & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM)) != 0
}

#[cfg(not(windows))]
fn meta_is_hidden_or_system(_meta: &std::fs::Metadata) -> bool {
    false
}

/// Fail closed on Windows when metadata cannot be read or carries HIDDEN/SYSTEM bits.
pub fn has_hidden_or_system_attr(path: &Path) -> bool {
    #[cfg(windows)]
    {
        return std::fs::symlink_metadata(path).map_or(true, |m| meta_is_hidden_or_system(&m));
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        false
    }
}

fn is_dot_hidden(path: &Path) -> bool {
    path.components()
        .any(|c| matches!(c, Component::Normal(n) if n.to_string_lossy().starts_with('.')))
}

/// True if any component between `base` (exclusive) and `full` (inclusive) is
/// dot-prefixed or (on Windows) has HIDDEN/SYSTEM attributes.
fn is_hidden_under(full: &Path, base: &Path) -> bool {
    let Ok(rest) = full.strip_prefix(base) else {
        return true;
    };
    if is_dot_hidden(rest) {
        return true;
    }
    #[cfg(windows)]
    {
        let mut cur = base.to_path_buf();
        for comp in rest.components() {
            cur.push(comp);
            if has_hidden_or_system_attr(&cur) {
                return true;
            }
        }
    }
    false
}

/// Check a folder the user typed. The whole disk, the home folder and the places
/// that hold keys or hidden/system attributes are refused: reading sends file contents to the engine.
pub fn open_root(input: &str, home: &Path) -> Result<PathBuf, String> {
    let input = input.trim();
    let path = match input.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if input == "~" => home.to_path_buf(),
        None => PathBuf::from(input),
    };
    if !path.is_absolute() {
        return Err("Write the full folder path, for example ~/Projects/my-app.".into());
    }
    let root = path.canonicalize().map_err(|_| "That folder was not found.".to_string())?;
    if !root.is_dir() {
        return Err("That is a file, not a folder.".into());
    }
    let home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    // Only folders under the home folder or on a mounted drive; hidden/system folders
    // hold keys and settings.
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(unused_mut))]
    let mut allowed = vec![home.clone()];
    #[cfg(target_os = "linux")]
    allowed.extend(["/mnt".into(), "/media".into(), "/run/media".into()]);
    #[cfg(target_os = "macos")]
    allowed.push("/Volumes".into());
    let matched = allowed
        .iter()
        .find_map(|base| root.strip_prefix(base).ok().map(|rest| (base, rest)));
    match matched {
        Some((base, rest)) if !rest.as_os_str().is_empty() && !is_hidden_under(&root, base) => {}
        _ => return Err("Choose a normal project folder inside your home folder.".into()),
    }
    Ok(root)
}

/// Run one reading tool a model asked for: (what to show the user, what the model gets).
pub fn run_read_tool(root: &Path, name: &str, path: &str, from_line: usize) -> (String, String) {
    let result = match name {
        "list_dir" => list_shown(root, path),
        "read_file" => read_shown(root, path, from_line),
        _ => Err("Only list_dir and read_file exist here.".to_string()),
    };
    let what = if name == "list_dir" { "listed" } else { "read" };
    match result {
        Ok(out) => (format!("{what} {path}"), out),
        Err(e) => (format!("refused {path}"), format!("ERROR: {e}")),
    }
}

/// Open a regular, non-hidden, non-secret file inside `root` once (checks both
/// visible and canonical paths and validates the opened handle metadata).
fn open_shown_file(root: &Path, rel: &str) -> Result<(PathBuf, std::fs::File), String> {
    let real_root = root.canonicalize().map_err(|e| format!("project folder: {e}"))?;
    let resolved = confine(&real_root, rel, true)?;
    let visible = real_root.join(rel);
    if is_dot_hidden(Path::new(rel))
        || is_hidden_under(&visible, &real_root)
        || is_hidden_under(&resolved, &real_root)
    {
        return Err("hidden files are not opened".into());
    }
    let pre = std::fs::symlink_metadata(&resolved).map_err(|e| format!("{rel}: {e}"))?;
    if !pre.is_file() || meta_is_hidden_or_system(&pre) {
        return Err(if meta_is_hidden_or_system(&pre) {
            "hidden files are not opened".into()
        } else {
            "not a regular file".into()
        });
    }
    let file = std::fs::File::open(&resolved).map_err(|e| format!("{rel}: {e}"))?;
    let meta = file.metadata().map_err(|e| format!("{rel}: {e}"))?;
    if !meta.is_file() {
        return Err("not a regular file".into());
    }
    if meta_is_hidden_or_system(&meta) {
        return Err("hidden files are not opened".into());
    }
    Ok((resolved, file))
}

/// `read_file` for the desktop app, which asks for no approval: hidden/system files and
/// folders stay closed too, validated on the opened file handle.
pub fn read_shown(root: &Path, rel: &str, from_line: usize) -> Result<String, String> {
    let (_, file) = open_shown_file(root, rel)?;
    read_handle(file, from_line)
}

/// Read binary bytes (e.g. images for the side panel) under the exact same
/// confinement, hidden/system, secret, and single-handle rules as `read_shown`.
pub fn read_shown_bytes(root: &Path, rel: &str, max_bytes: u64) -> Result<(PathBuf, Vec<u8>), String> {
    let (resolved, file) = open_shown_file(root, rel)?;
    let meta = file.metadata().map_err(|e| format!("{rel}: {e}"))?;
    if meta.len() > max_bytes {
        return Err(format!("The file is larger than {} MB.", max_bytes / (1024 * 1024)));
    }
    let mut bytes = Vec::with_capacity(meta.len().min(max_bytes) as usize);
    file.take(max_bytes + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > max_bytes {
        return Err(format!("The file is larger than {} MB.", max_bytes / (1024 * 1024)));
    }
    Ok((resolved, bytes))
}

/// `list_dir` without hidden/system or secret names (checks both visible entry
/// and canonical target), for the desktop app.
pub fn list_shown(root: &Path, rel: &str) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| format!("project folder: {e}"))?;
    let dir = if rel == "." || rel.is_empty() {
        real_root.clone()
    } else {
        confine(&real_root, rel, true)?
    };
    let visible = if rel == "." || rel.is_empty() {
        real_root.clone()
    } else {
        real_root.join(rel)
    };
    if is_dot_hidden(Path::new(rel))
        || is_hidden_under(&visible, &real_root)
        || is_hidden_under(&dir, &real_root)
    {
        return Err("hidden folders are not opened".into());
    }
    list_dir_filtered(&real_root, &dir, true)
}

/// Resolve `rel` inside `root`; reject escapes, Windows prefixes/ADS, symlink escapes,
/// and secret-looking visible or canonical paths.
pub fn confine(root: &Path, rel: &str, must_exist: bool) -> Result<PathBuf, String> {
    if rel.trim().is_empty() {
        return Err("empty path".into());
    }
    let p = Path::new(rel);
    if p.is_absolute() || p.has_root() {
        return Err("absolute paths are not allowed; use a path relative to the project".into());
    }
    for comp in p.components() {
        match comp {
            Component::ParentDir => return Err("'..' is not allowed".into()),
            Component::Prefix(_) | Component::RootDir => {
                return Err("absolute paths are not allowed; use a path relative to the project".into());
            }
            Component::Normal(n) => {
                let s = n.to_string_lossy();
                #[cfg(windows)]
                if s.contains(':') {
                    return Err("alternate data streams are not allowed".into());
                }
                let _ = s;
            }
            Component::CurDir => {}
        }
    }
    let root_c = root.canonicalize().map_err(|e| format!("project folder: {e}"))?;
    let joined = root_c.join(p);
    if is_secret_path(&joined) {
        return Err("that file looks like a secret and is blocked".into());
    }
    let resolved = if must_exist {
        joined.canonicalize().map_err(|e| format!("{rel}: {e}"))?
    } else {
        // Canonicalize the nearest existing ancestor to catch symlink escapes.
        let mut anc = joined.as_path();
        while !anc.exists() {
            anc = anc.parent().ok_or("invalid path")?;
        }
        let anc_c = anc.canonicalize().map_err(|e| format!("{rel}: {e}"))?;
        let rest = joined.strip_prefix(anc).map_err(|_| "invalid path".to_string())?;
        anc_c.join(rest)
    };
    if !resolved.starts_with(&root_c) {
        return Err("path is outside the project folder".into());
    }
    if is_secret_path(&resolved) {
        return Err("that file looks like a secret and is blocked".into());
    }
    Ok(resolved)
}

pub fn is_secret_path(p: &Path) -> bool {
    let full = p.to_string_lossy().to_ascii_lowercase().replace('\\', "/");
    if full.contains("/.ssh/")
        || full.ends_with("/.ssh")
        || full.contains("/.git/config")
        || full.split('/').any(|seg| matches!(seg, "credentials" | "secrets" | ".aws" | ".gnupg"))
    {
        return true;
    }
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".pem")
        || name.ends_with(".key")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || name.contains("api-key")
        || name.contains("apikey")
        || name.contains("credentials")
        || name.contains("secret")
        || name.contains("password")
        || name == "auth.json"
        || name == "tokens.json"
        || name == "token.json"
        || name == ".netrc"
        || name == ".npmrc"
        || name.ends_with(".p12")
        || name.ends_with(".pfx")
        || name.ends_with(".kdbx")
        || name.starts_with("id_ecdsa")
        || name.starts_with("id_dsa")
}

fn list_dir_filtered(real_root: &Path, dir: &Path, hide_hidden: bool) -> Result<String, String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        // No secret names, pipes or sockets, and no links that lead outside or to secrets/hidden targets.
        .filter(|e| {
            let visible = e.path();
            let Ok(real) = visible.canonicalize() else { return false };
            if !(real.is_dir() || real.is_file()) || !real.starts_with(real_root) {
                return false;
            }
            if is_secret_path(&visible) || is_secret_path(&real) {
                return false;
            }
            if hide_hidden
                && (is_hidden_under(&visible, real_root) || is_hidden_under(&real, real_root))
            {
                return false;
            }
            true
        })
        .map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            if e.path().is_dir() { format!("{n}/") } else { n }
        })
        .filter(|n| n != ".git/" && n != "target/" && n != "node_modules/")
        .collect();
    names.sort();
    names.truncate(300);
    Ok(names.join("\n"))
}

pub fn list_dir(root: &Path, rel: &str) -> Result<String, String> {
    let real_root = root.canonicalize().map_err(|e| e.to_string())?;
    let dir = if rel == "." || rel.is_empty() {
        real_root.clone()
    } else {
        confine(&real_root, rel, true)?
    };
    list_dir_filtered(&real_root, &dir, false)
}

pub fn read_file(root: &Path, rel: &str) -> Result<String, String> {
    read_from(root, rel, 1)
}

/// `read_file` starting at a given line, for files larger than one answer.
pub fn read_from(root: &Path, rel: &str, from_line: usize) -> Result<String, String> {
    let p = confine(root, rel, true)?;
    // Check before open so a FIFO/pipe never blocks waiting for a writer.
    if !std::fs::symlink_metadata(&p).map_err(|e| e.to_string())?.is_file() {
        return Err("not a regular file".into());
    }
    let file = std::fs::File::open(&p).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("not a regular file".into());
    }
    read_handle(file, from_line)
}

fn read_handle(file: std::fs::File, from_line: usize) -> Result<String, String> {
    let mut reader = std::io::BufReader::new(file);
    let (mut out, mut line, mut number) = (String::new(), Vec::new(), 0usize);
    loop {
        line.clear();
        // One line at a time, and never more of it than an answer can hold.
        let got = (&mut reader).take(MAX_READ_BYTES as u64 + 1).read_until(b'\n', &mut line).map_err(|e| e.to_string())?;
        if got == 0 {
            break;
        }
        number += 1;
        if number < from_line.max(1) {
            continue;
        }
        let text = std::str::from_utf8(&line).map_err(|_| "not a UTF-8 text file".to_string());
        if out.len() + line.len() > MAX_READ_BYTES {
            if out.is_empty() {
                out = String::from_utf8_lossy(&line[..MAX_READ_BYTES]).into_owned();
                number += 1;
            }
            out.push_str(&format!("\n[truncated: continue with from_line {number}]"));
            break;
        }
        out.push_str(text?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("harness-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    #[test]
    fn a_project_folder_opens_but_home_disk_and_key_places_do_not() {
        let home = tmp("home");
        std::fs::create_dir_all(home.join("Projects/app")).unwrap();
        std::fs::create_dir_all(home.join(".config/x")).unwrap();
        std::fs::write(home.join("note.txt"), "n").unwrap();
        assert_eq!(open_root("~/Projects/app", &home).unwrap(), home.join("Projects/app"));
        for refused in ["~", "/", "~/.config/x", "~/note.txt", "Projects/app", "~/missing", ""] {
            assert!(open_root(refused, &home).is_err(), "{refused:?} was opened");
        }
    }

    #[test]
    fn only_plain_folders_under_home_open_and_hidden_or_key_files_stay_closed() {
        let home = tmp("hard-home");
        std::fs::create_dir_all(home.join(".aws")).unwrap();
        std::fs::create_dir_all(home.join("app/.cache")).unwrap();
        std::fs::create_dir_all(home.join("app/secrets")).unwrap();
        std::fs::write(home.join("app/secrets/plain.txt"), "K").unwrap();
        for refused in ["/etc", "/proc/self", "/usr", "~/.aws", "~/app/.cache"] {
            assert!(open_root(refused, &home).is_err(), "{refused} was opened");
        }
        let root = home.join("app");
        for name in [".netrc", ".npmrc", "auth.json", "vault.kdbx", "id_ecdsa", "tokens.json", "secrets/plain.txt"] {
            let p = root.join(name);
            if !p.exists() {
                std::fs::write(&p, "K").unwrap();
            }
            assert!(read_shown(&root, name, 1).is_err(), "{name} was read");
        }
        std::fs::write(root.join("ok.txt"), "hi").unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc", root.join("out")).unwrap();
            std::fs::write(root.join(".hidden.png"), b"png").unwrap();
            std::os::unix::fs::symlink(root.join(".hidden.png"), root.join("alias.png")).unwrap();
            std::fs::write(root.join("my-secret.txt"), "S").unwrap();
            std::os::unix::fs::symlink(root.join("my-secret.txt"), root.join("harmless.txt")).unwrap();
            assert!(std::process::Command::new("mkfifo").arg(root.join("pipe")).status().unwrap().success());
            assert!(read_shown(&root, "pipe", 1).is_err());
            assert!(read_shown_bytes(&root, "alias.png", 1024).is_err());
            assert!(read_shown(&root, "harmless.txt", 1).is_err());
            let listed = list_shown(&root, ".").unwrap();
            assert!(!listed.contains("alias.png") && !listed.contains("harmless.txt"), "{listed}");
        }
        assert_eq!(read_shown(&root, "ok.txt", 1).unwrap(), "hi");
        assert_eq!(list_shown(&root, ".").unwrap(), "ok.txt");
    }

    #[test]
    fn windows_reserved_names_and_secret_ancestors_are_detected() {
        for bad in ["CON", "con.txt", "NUL", "COM1.log", "lpt9", "file.", "file "] {
            assert!(is_windows_reserved_name(bad), "{bad}");
        }
        assert!(!is_windows_reserved_name("console.txt"));
        assert!(!is_windows_reserved_name("notes.md"));
        assert!(is_secret_path(Path::new("credentials/item.txt")));
        assert!(is_secret_path(Path::new("a\\secrets\\b.txt")));
    }

    #[cfg(windows)]
    #[test]
    fn windows_hidden_and_system_attributes_and_ads_are_blocked() {
        let home = tmp("win-attr");
        let app = home.join("app");
        let hid_dir = app.join("PlainHiddenDir");
        std::fs::create_dir_all(&hid_dir).unwrap();
        let hid_file = app.join("plain_hidden.txt");
        let sys_file = app.join("plain_system.txt");
        let inside_hid = hid_dir.join("note.txt");
        std::fs::write(&hid_file, "secret-hidden").unwrap();
        std::fs::write(&sys_file, "secret-system").unwrap();
        std::fs::write(&inside_hid, "secret-in-dir").unwrap();
        std::fs::write(app.join("ok.txt"), "visible").unwrap();

        let strip_verbatim = |p: &Path| {
            let s = p.display().to_string();
            s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
        };
        for (flag, target) in [("+h", &hid_file), ("+s", &sys_file), ("+h", &hid_dir)] {
            let out = std::process::Command::new("attrib")
                .args([flag, &strip_verbatim(target)])
                .output()
                .unwrap();
            assert!(
                out.status.success() && has_hidden_or_system_attr(target),
                "attrib {flag} failed for {}: stdout={} stderr={}",
                target.display(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr),
            );
        }

        let alias_dir = app.join("PlainAlias");
        let ps = crate::paths::system_powershell().unwrap();
        let j_out = std::process::Command::new(ps)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "New-Item -ItemType Junction -Path $env:SV_LINK -Target $env:SV_TARGET | Out-Null",
            ])
            .env("SV_LINK", strip_verbatim(&alias_dir))
            .env("SV_TARGET", strip_verbatim(&hid_dir))
            .output()
            .unwrap();
        assert!(
            j_out.status.success(),
            "junction creation failed: stderr={}",
            String::from_utf8_lossy(&j_out.stderr)
        );

        assert!(open_root(&hid_dir.display().to_string(), &home).is_err());
        assert!(open_root(&alias_dir.display().to_string(), &home).is_err());
        assert!(read_shown(&app, "plain_hidden.txt", 1).is_err());
        assert!(read_shown(&app, "plain_system.txt", 1).is_err());
        assert!(read_shown(&app, "PlainHiddenDir/note.txt", 1).is_err());
        assert!(read_shown(&app, "PlainAlias/note.txt", 1).is_err());
        assert!(read_shown_bytes(&app, "plain_hidden.txt", 1024).is_err());
        assert!(list_shown(&app, "PlainHiddenDir").is_err());
        assert!(list_shown(&app, "PlainAlias").is_err());
        let listed = list_shown(&app, ".").unwrap();
        assert_eq!(listed, "ok.txt");

        assert!(confine(&app, "ok.txt:stream", false).is_err());
        assert!(confine(&app, "C:relative.txt", false).is_err());
        assert!(confine(&app, r"..\ok.txt", false).is_err());
    }

    #[test]
    fn a_large_file_is_read_in_parts() {
        let d = tmp("parts");
        let text: String = (1..=30_000).map(|n| format!("line {n:05}\n")).collect();
        std::fs::write(d.join("big.txt"), &text).unwrap();
        let first = read_file(&d, "big.txt").unwrap();
        let next: usize = first.rsplit_once("from_line ").unwrap().1.trim_end_matches(']').parse().unwrap();
        assert!(first.starts_with("line 00001\n") && first.contains(&format!("line {:05}", next - 1)));
        assert!(read_from(&d, "big.txt", next).unwrap().starts_with(&format!("line {next:05}\n")));
    }

    #[test]
    fn reading_stays_inside_and_skips_secrets() {
        let d = tmp("read");
        std::fs::write(d.join("a.txt"), "hello").unwrap();
        std::fs::write(d.join("my-api-key.md"), "K").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc", d.join("link")).unwrap();
        assert_eq!(read_file(&d, "a.txt").unwrap(), "hello");
        assert!(list_dir(&d, ".").unwrap().contains("a.txt"));
        for refused in ["my-api-key.md", "../a.txt", "/etc/passwd", "link/passwd"] {
            assert!(read_file(&d, refused).is_err(), "{refused} was read");
        }
    }
}
