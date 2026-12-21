//! Read-only file access shared by `subq` and the desktop app: everything stays
//! inside one folder the user chose, and secret-looking files are refused.

use std::io::{BufRead, Read};
use std::path::{Component, Path, PathBuf};

pub const MAX_READ_BYTES: usize = 200_000;

/// The two tools a model may be given for reading, as OpenAI-style JSON.
pub const READ_TOOLS: &str = r#"[
 {"type":"function","function":{"name":"list_dir","description":"List files in a folder of the open folder.",
  "parameters":{"type":"object","properties":{"path":{"type":"string","description":"Relative path; . is the open folder."}},"required":["path"]}}},
 {"type":"function","function":{"name":"read_file","description":"Read a text file of the open folder, up to ~200 KB at a time. A cut answer says which line to continue from.",
  "parameters":{"type":"object","properties":{"path":{"type":"string","description":"Relative path."},"from_line":{"type":"integer","description":"First line to read; 1 or omitted starts at the top."}},"required":["path"]}}}
]"#;

/// Check a folder the user typed. The whole disk, the home folder and the places
/// that hold keys are refused: reading sends file contents to the engine.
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
    // Only folders under the home folder or on a mounted drive; hidden folders
    // hold keys and settings.
    #[cfg_attr(not(any(target_os = "linux", target_os = "macos")), allow(unused_mut))]
    let mut allowed = vec![home.clone()];
    #[cfg(target_os = "linux")]
    allowed.extend(["/mnt".into(), "/media".into(), "/run/media".into()]);
    #[cfg(target_os = "macos")]
    allowed.push("/Volumes".into());
    let inside = allowed
        .iter()
        .find_map(|base| root.strip_prefix(base).ok().map(Path::to_path_buf));
    match inside {
        Some(rest) if !rest.as_os_str().is_empty() && !is_hidden(&rest) => {}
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

fn is_hidden(path: &Path) -> bool {
    path.components().any(|c| matches!(c, Component::Normal(n) if n.to_string_lossy().starts_with('.')))
}

/// `read_file` for the desktop app, which asks for no approval: hidden files and
/// folders stay closed too.
pub fn read_shown(root: &Path, rel: &str, from_line: usize) -> Result<String, String> {
    let resolved = confine(root, rel, true)?;
    let real_root = root.canonicalize().map_err(|e| format!("project folder: {e}"))?;
    if is_hidden(Path::new(rel)) || resolved.strip_prefix(&real_root).map_or(true, is_hidden) {
        return Err("hidden files are not opened".into());
    }
    read_from(root, rel, from_line)
}

/// `list_dir` without hidden names, for the desktop app.
pub fn list_shown(root: &Path, rel: &str) -> Result<String, String> {
    if is_hidden(Path::new(rel)) {
        return Err("hidden folders are not opened".into());
    }
    let names = list_dir(root, rel)?;
    Ok(names.lines().filter(|n| !n.starts_with('.')).collect::<Vec<_>>().join("\n"))
}

/// Resolve `rel` inside `root`; reject escapes, symlink escapes and secret-looking files.
pub fn confine(root: &Path, rel: &str, must_exist: bool) -> Result<PathBuf, String> {
    if rel.trim().is_empty() {
        return Err("empty path".into());
    }
    let p = Path::new(rel);
    if p.is_absolute() || p.has_root() {
        return Err("absolute paths are not allowed; use a path relative to the project".into());
    }
    if p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("'..' is not allowed".into());
    }
    let root_c = root.canonicalize().map_err(|e| format!("project folder: {e}"))?;
    let joined = root_c.join(p);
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
    let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    let full = p.to_string_lossy().to_ascii_lowercase().replace('\\', "/");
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
        || full.contains("/.ssh/")
        || full.ends_with("/.ssh")
        || full.contains("/.git/config")
}

pub fn list_dir(root: &Path, rel: &str) -> Result<String, String> {
    let dir = if rel == "." || rel.is_empty() {
        root.canonicalize().map_err(|e| e.to_string())?
    } else {
        confine(root, rel, true)?
    };
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        // No secret names, pipes or sockets, and no links that lead outside.
        .filter(|e| {
            let Ok(real) = e.path().canonicalize() else { return false };
            (real.is_dir() || real.is_file())
                && !is_secret_path(&e.path())
                && root.canonicalize().is_ok_and(|r| real.starts_with(r))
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

pub fn read_file(root: &Path, rel: &str) -> Result<String, String> {
    read_from(root, rel, 1)
}

/// `read_file` starting at a given line, for files larger than one answer.
pub fn read_from(root: &Path, rel: &str, from_line: usize) -> Result<String, String> {
    let p = confine(root, rel, true)?;
    // A pipe or device would block or never end.
    if !p.is_file() {
        return Err("not a regular file".into());
    }
    let mut reader = std::io::BufReader::new(std::fs::File::open(&p).map_err(|e| e.to_string())?);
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
        for refused in ["/etc", "/proc/self", "/usr", "~/.aws", "~/app/.cache"] {
            assert!(open_root(refused, &home).is_err(), "{refused} was opened");
        }
        let root = home.join("app");
        for name in [".netrc", ".npmrc", "auth.json", "vault.kdbx", "id_ecdsa", "tokens.json"] {
            std::fs::write(root.join(name), "K").unwrap();
            assert!(read_shown(&root, name, 1).is_err(), "{name} was read");
        }
        std::fs::write(root.join("ok.txt"), "hi").unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/etc", root.join("out")).unwrap();
            assert!(std::process::Command::new("mkfifo").arg(root.join("pipe")).status().unwrap().success());
            assert!(read_shown(&root, "pipe", 1).is_err());
        }
        assert_eq!(read_shown(&root, "ok.txt", 1).unwrap(), "hi");
        assert_eq!(list_shown(&root, ".").unwrap(), "ok.txt");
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
