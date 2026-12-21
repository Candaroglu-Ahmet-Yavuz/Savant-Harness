#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod contract;
mod engine;

use contract::{AppInfo, Area, Effort, MockReply, Profile};
use harness_core::{router, runner, MockRequest};

/// Old conversations imported by the user (a local JSON file); empty when there is none.
#[tauri::command]
fn read_history() -> String {
    let home = home_dir().unwrap_or_default();
    std::fs::read_to_string(home.join(".local/share/savant-harness/history.json")).unwrap_or_default()
}

#[derive(serde::Serialize)]
struct ViewResult {
    kind: String,
    path: String,
    text: String,
}

/// Open a file (its text) or a folder (its list) for the side panel. Same rules as the
/// folder the model may read: inside the home folder, no hidden or secret-looking files.
#[tauri::command]
fn view_path(path: String) -> Result<ViewResult, String> {
    let home = home_dir().ok_or("The home folder is unknown.")?;
    let typed = path.trim();
    let full = match typed.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if typed == "~" => home.clone(),
        None => std::path::PathBuf::from(typed),
    };
    if !full.is_absolute() {
        return Err("Write the full path, for example ~/Documents/notes.md".into());
    }
    if full.is_dir() {
        let root = open_root(&full.display().to_string())?;
        let text = harness_core::files::list_shown(&root, ".")?;
        return Ok(ViewResult { kind: "dir".into(), path: root.display().to_string(), text });
    }
    let name = full.file_name().and_then(|n| n.to_str()).ok_or("That is not a file.")?.to_string();
    let parent = full.parent().ok_or("That is not a file.")?;
    let root = open_root(&parent.display().to_string())?;
    let lower = name.to_ascii_lowercase();
    let mime = [(".png", "image/png"), (".jpg", "image/jpeg"), (".jpeg", "image/jpeg"), (".gif", "image/gif"), (".webp", "image/webp")]
        .iter()
        .find(|(ext, _)| lower.ends_with(ext))
        .map(|(_, mime)| *mime);
    if let Some(mime) = mime {
        // A picture: shown in the panel as it is. Same rules as text files: no hidden or secret-looking names.
        if name.starts_with('.') {
            return Err("hidden files are not opened".into());
        }
        let resolved = harness_core::files::confine(&root, &name, true)?;
        let size = std::fs::metadata(&resolved).map_err(|e| e.to_string())?.len();
        if size > 8 * 1024 * 1024 {
            return Err("The picture is larger than 8 MB.".into());
        }
        let bytes = std::fs::read(&resolved).map_err(|e| e.to_string())?;
        return Ok(ViewResult { kind: "image".into(), path: root.join(&name).display().to_string(), text: format!("data:{mime};base64,{}", base64(&bytes)) });
    }
    let text = harness_core::files::read_shown(&root, &name, 1)?;
    Ok(ViewResult { kind: "file".into(), path: root.join(&name).display().to_string(), text })
}

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() / 3 * 4 + 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

// ------------------------------------------------------------ project files
// Files the user uploads to a project are copied into one visible folder, so the model can read them
// with the same read-only tools as any opened folder.

#[derive(serde::Serialize)]
struct ProjectFile {
    name: String,
    size: u64,
}

fn unbase64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn project_dir(project_id: &str) -> Result<std::path::PathBuf, String> {
    let id: String = project_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    if id.is_empty() || id != project_id {
        return Err("That project id is not valid.".into());
    }
    Ok(home_dir().ok_or("The home folder is unknown.")?.join("Savant-Harness-Projects").join(id))
}

fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' }).take(120).collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    if cleaned.is_empty() { "file".into() } else { cleaned }
}

/// The folder of a project's files (made if it does not exist yet).
#[tauri::command]
fn project_files_dir(project_id: String) -> Result<String, String> {
    let dir = project_dir(&project_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.display().to_string())
}

/// Copy an uploaded file (sent as base64) into the project folder; returns the name it was saved under.
#[tauri::command]
fn project_file_add(project_id: String, name: String, data: String) -> Result<String, String> {
    let dir = project_dir(&project_id)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let bytes = unbase64(&data).ok_or("The file could not be read.")?;
    if bytes.len() > 20 * 1024 * 1024 {
        return Err("A file may be up to 20 MB.".into());
    }
    let safe = clean_name(&name);
    let (stem, ext) = match safe.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (safe.clone(), String::new()),
    };
    let mut path = dir.join(&safe);
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem}-{n}{ext}"));
        n += 1;
    }
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path.file_name().and_then(|f| f.to_str()).unwrap_or("file").to_string())
}

#[tauri::command]
fn project_files_list(project_id: String) -> Result<Vec<ProjectFile>, String> {
    let dir = project_dir(&project_id)?;
    let Ok(read) = std::fs::read_dir(&dir) else { return Ok(Vec::new()) };
    let mut list: Vec<ProjectFile> = read
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| ProjectFile { name: e.file_name().to_string_lossy().to_string(), size: e.metadata().map(|m| m.len()).unwrap_or(0) })
        .collect();
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(list)
}

/// Remove one file the user uploaded to a project (the original on the disk is not touched).
#[tauri::command]
fn project_file_delete(project_id: String, name: String) -> Result<(), String> {
    let dir = project_dir(&project_id)?;
    if name != clean_name(&name) {
        return Err("That is not a file of this project.".into());
    }
    let path = dir.join(&name);
    if !path.is_file() {
        return Err("That file was not found.".into());
    }
    std::fs::remove_file(path).map_err(|e| e.to_string())
}

/// Open a web address in the system browser (http and https only).
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    let url = url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) || url.contains(char::is_whitespace) {
        return Err("Only http and https addresses can be opened.".into());
    }
    // The same on Linux, macOS and Windows: ask the system to open the address.
    #[cfg(target_os = "linux")]
    let mut cmd = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut cmd = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    };
    cmd.arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

// ------------------------------------------------------------ embedded browser
// A second web view, placed inside the side panel. It has no access to the app's commands.

const BROWSER: &str = "browser";
static BROWSER_URL: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Show the page at `url` in the rectangle (x, y, w, h) of the main window; create the view the first time.
#[tauri::command]
fn browser_show(app: tauri::AppHandle, url: String, x: f64, y: f64, w: f64, h: f64) -> Result<(), String> {
    use tauri::Manager;
    let parsed: tauri::Url = url.trim().parse().map_err(|_| "That is not a web address.".to_string())?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return Err("Only http and https pages can be opened.".into());
    }
    let position = tauri::LogicalPosition::new(x.max(0.0), y.max(0.0));
    let size = tauri::LogicalSize::new(w.max(1.0), h.max(1.0));
    if let Some(view) = app.get_webview(BROWSER) {
        view.set_position(position).map_err(|e| e.to_string())?;
        view.set_size(size).map_err(|e| e.to_string())?;
        view.show().map_err(|e| e.to_string())?;
        let mut last = BROWSER_URL.lock().unwrap();
        if *last != parsed.as_str() {
            *last = parsed.to_string();
            view.navigate(parsed).map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let window = app.get_window("main").ok_or("The main window was not found.")?;
    *BROWSER_URL.lock().unwrap() = parsed.to_string();
    let handle = app.clone();
    let builder = tauri::webview::WebviewBuilder::new(BROWSER, tauri::WebviewUrl::External(parsed)).on_navigation(move |next| {
        use tauri::Emitter;
        if next.scheme() == "about" {
            return true;
        }
        if next.scheme() == "https" || next.scheme() == "http" {
            *BROWSER_URL.lock().unwrap() = next.to_string();
            let _ = handle.emit("browser-url", next.to_string());
            true
        } else {
            false
        }
    });
    window.add_child(builder, position, size).map_err(|e| e.to_string())?;
    Ok(())
}

/// Park the view: hidden, tiny and far off-screen. Closing a child view does not free it on
/// Linux (every new page then used another 100 to 700 MB), so the one view is reused.
fn park(view: &tauri::Webview) {
    let _ = view.set_position(tauri::LogicalPosition::new(-20000.0, -20000.0));
    let _ = view.set_size(tauri::LogicalSize::new(1.0, 1.0));
    let _ = view.hide();
}

/// Hide the page (the side panel is closed or another tab is open).
#[tauri::command]
fn browser_hide(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(view) = app.get_webview(BROWSER) {
        park(&view);
    }
}

/// Empty the page (the side panel is closed): it goes back to a blank page so its memory is
/// given back, and the view is parked for the next time.
#[tauri::command]
fn browser_close(app: tauri::AppHandle) {
    use tauri::Manager;
    if let Some(view) = app.get_webview(BROWSER) {
        // Stop whatever is playing and go to a blank page, by two routes in case one is ignored.
        let _ = view.eval("try { window.stop(); document.querySelectorAll('video,audio').forEach(function (m) { m.pause(); }); } catch (e) {} window.location.replace('about:blank');");
        if let Ok(blank) = "about:blank".parse::<tauri::Url>() {
            let _ = view.navigate(blank);
        }
        park(&view);
    }
    BROWSER_URL.lock().unwrap().clear();
}

/// Back, forward or reload for the embedded page.
#[tauri::command]
fn browser_nav(app: tauri::AppHandle, action: String) {
    use tauri::Manager;
    if let Some(view) = app.get_webview(BROWSER) {
        let script = match action.as_str() {
            "back" => "history.back()",
            "forward" => "history.forward()",
            _ => "location.reload()",
        };
        let _ = view.eval(script);
    }
}

/// The user's home folder on Linux, macOS and Windows.
fn home_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(std::path::PathBuf::from)
}

/// Write a text file into a folder the user chose (inside the home folder) under a safe,
/// unused name and return its path.
#[tauri::command]
fn save_download(dir: String, name: String, content: String) -> Result<String, String> {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_').collect();
    let safe = if safe.is_empty() || safe.starts_with('.') { "download.txt".to_string() } else { safe };
    let home = home_dir().ok_or("No home folder")?;
    let wanted = match dir.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None if dir == "~" => home.clone(),
        None => std::path::PathBuf::from(&dir),
    };
    let dir = std::fs::canonicalize(&wanted).map_err(|_| "That folder does not exist".to_string())?;
    let home_real = std::fs::canonicalize(&home).map_err(|e| e.to_string())?;
    if !dir.is_dir() || !dir.starts_with(&home_real) {
        return Err("Choose an existing folder inside your home folder".into());
    }
    let (stem, ext) = match safe.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (safe.clone(), String::new()),
    };
    let mut path = dir.join(&safe);
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem}-{n}{ext}"));
        n += 1;
    }
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Savant-Harness",
        version: env!("CARGO_PKG_VERSION"),
        engine: "subq-savant-1.4",
        status: if harness_core::subq::is_configured() { "connected" } else { "not connected" },
    }
}

#[tauri::command]
fn list_profiles(area: Area) -> Vec<Profile> {
    catalog::profiles(area)
}

#[tauri::command]
fn send_mock(area: Area, model: String, effort: Effort, text: String) -> Result<MockReply, String> {
    let profile_allowed = catalog::profiles(area).iter().any(|profile| profile.id == model);
    let request = router::route_mock(
        MockRequest { model: &model, effort: effort.label(), text: &text },
        profile_allowed,
    ).map_err(str::to_owned)?;
    let response = match harness_core::subq::run_live(&model, effort.label(), &text) {
        Ok(harness_core::subq::Outcome::Live(reply)) => reply.content,
        Ok(harness_core::subq::Outcome::Mock) => runner::run_mock(request).map_err(str::to_owned)?,
        Err(e) => return Err(e),
    };
    Ok(MockReply {
        area,
        text: response,
        model,
        effort,
    })
}

#[tauri::command]
fn engine_status() -> engine::EngineStatus {
    engine::engine_status()
}

#[tauri::command]
fn connect_key(key: String) -> Result<engine::EngineStatus, String> {
    engine::connect_key(key)
}

#[tauri::command]
fn disconnect_key() -> Result<engine::EngineStatus, String> {
    engine::disconnect_key()
}

// Async, so split panes can wait on the engine side by side without freezing
// the window; the blocking curl call runs on a worker thread.
#[tauri::command]
async fn send_chat(
    area: Area,
    model: String,
    effort: Effort,
    system: String,
    messages: Vec<engine::ChatMessage>,
    max_tokens: u64,
) -> Result<engine::ChatReply, String> {
    if !catalog::profiles(area).iter().any(|profile| profile.id == model) {
        return Err(format!("Unknown model for this area: {model}"));
    }
    let effort_api = match effort {
        Effort::Light => "low",
        Effort::Medium => "high",
        Effort::High => "max",
    };
    let system = with_field_notes(area, &model, system, &messages);
    tauri::async_runtime::spawn_blocking(move || {
        engine::send_chat(effort_api, &system, &messages, max_tokens)
    })
    .await
    .map_err(|_| "The engine request was interrupted.".to_string())?
}

/// `send_chat`, with the answer sent to the window piece by piece.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
async fn send_chat_stream(
    area: Area,
    model: String,
    effort: Effort,
    system: String,
    messages: Vec<engine::ChatMessage>,
    max_tokens: u64,
    folder: Option<String>,
    python: Option<bool>,
    on_delta: tauri::ipc::Channel<String>,
    app: tauri::AppHandle,
) -> Result<engine::ChatReply, String> {
    if !catalog::profiles(area).iter().any(|profile| profile.id == model) {
        return Err(format!("Unknown model for this area: {model}"));
    }
    let effort_api = match effort {
        Effort::Light => "low",
        Effort::Medium => "high",
        Effort::High => "max",
    };
    // Files can be read in Chat and Work, only inside a folder the user opened that passes the check.
    let folder = match folder {
        Some(path) => Some(open_root(&path)?),
        None => None,
    };
    let system = with_field_notes(area, &model, system, &messages);
    // Python runs for Work only, and only when the user switched it on.
    let python = python.unwrap_or(false) && area == Area::Work;
    tauri::async_runtime::spawn_blocking(move || {
        engine::send_chat_stream(effort_api, &system, &messages, max_tokens, folder.as_deref(), python, &mut |code| ask_permission(&app, code), &mut |piece| {
            let _ = on_delta.send(piece.to_string());
        })
    })
    .await
    .map_err(|_| "The engine request was interrupted.".to_string())?
}

/// Programs waiting for the user's yes or no: request number -> where the answer goes.
static PENDING: std::sync::Mutex<Option<std::collections::HashMap<u64, std::sync::mpsc::Sender<engine::Approval>>>> = std::sync::Mutex::new(None);
static NEXT_REQUEST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Show the program to the user and wait for the answer (no time limit beyond a day).
fn ask_permission(app: &tauri::AppHandle, code: &str) -> engine::Approval {
    use tauri::Emitter;
    let id = NEXT_REQUEST.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = std::sync::mpsc::channel();
    PENDING.lock().unwrap().get_or_insert_with(Default::default).insert(id, tx);
    if app.emit("permission-request", serde_json::json!({ "id": id, "code": code })).is_err() {
        PENDING.lock().unwrap().get_or_insert_with(Default::default).remove(&id);
        return engine::Approval::Deny("The program could not be shown to the user.".into());
    }
    let answer = rx.recv_timeout(std::time::Duration::from_secs(86_400));
    PENDING.lock().unwrap().get_or_insert_with(Default::default).remove(&id);
    answer.unwrap_or_else(|_| engine::Approval::Deny("The user did not answer.".into()))
}

/// The user's answer to a permission request.
#[tauri::command]
fn answer_permission(id: u64, allow: bool, note: String) -> bool {
    let sender = PENDING.lock().unwrap().get_or_insert_with(Default::default).get(&id).cloned();
    match sender {
        Some(tx) => tx.send(if allow { engine::Approval::Allow } else { engine::Approval::Deny(note) }).is_ok(),
        None => false,
    }
}

/// A Work agent gets the notes of the system map that fit the latest message.
fn with_field_notes(area: Area, model: &str, system: String, messages: &[engine::ChatMessage]) -> String {
    let asked = messages.iter().rev().find(|m| m.role == "user");
    match asked.and_then(|m| harness_core::playbook::notes_for(model, &m.content)).filter(|_| area == Area::Work) {
        Some(notes) => format!("{system}\n\n{notes}"),
        None => system,
    }
}

fn open_root(input: &str) -> Result<std::path::PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "The home folder is unknown.".to_string())?;
    harness_core::files::open_root(input, std::path::Path::new(&home))
}

/// Check a typed folder and give back its full path.
#[tauri::command]
fn open_folder(path: String) -> Result<String, String> {
    Ok(open_root(&path)?.display().to_string())
}

/// Work only: answer a coding task through the run-and-check loop.
#[tauri::command]
async fn verify_task(model: String, effort: Effort, system: String, task: String) -> Result<engine::ChatReply, String> {
    if !catalog::profiles(Area::Work).iter().any(|profile| profile.id == model) {
        return Err(format!("Unknown Work agent: {model}"));
    }
    let effort_api = match effort {
        Effort::Light => "low",
        Effort::Medium => "high",
        Effort::High => "max",
    };
    tauri::async_runtime::spawn_blocking(move || engine::verify(effort_api, &system, &task))
        .await
        .map_err(|_| "The check was interrupted.".to_string())?
}

/// The method files of SUB-Q6.4-Robust: built in, plus the user's own.
#[tauri::command]
fn list_methods() -> Vec<harness_core::playbook::Method> {
    harness_core::playbook::methods(harness_core::playbook::user_dir().as_deref())
}

#[tauri::command]
fn save_method(name: String, text: String) -> Result<(), String> {
    let dir = harness_core::playbook::user_dir().ok_or("The home folder is unknown.")?;
    harness_core::playbook::save(&dir, &name, &text)
}

#[tauri::command]
fn reset_method(name: String) -> Result<(), String> {
    let dir = harness_core::playbook::user_dir().ok_or("The home folder is unknown.")?;
    harness_core::playbook::reset(&dir, &name)
}

#[tauri::command]
async fn snap_decide(model: String, payload: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || engine::decide(&model, &payload))
        .await
        .map_err(|_| "The decision request was interrupted.".to_string())?
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            read_history,
            view_path,
            browser_show,
            browser_hide,
            browser_close,
            browser_nav,
            open_url,
            project_files_dir,
            project_file_add,
            project_files_list,
            project_file_delete,
            answer_permission,
            save_download,
            list_profiles,
            send_mock,
            engine_status,
            connect_key,
            disconnect_key,
            send_chat,
            send_chat_stream,
            open_folder,
            verify_task,
            list_methods,
            save_method,
            reset_method,
            snap_decide
        ])
        .run(tauri::generate_context!())
        .expect("Failed to launch Savant-Harness");
}
