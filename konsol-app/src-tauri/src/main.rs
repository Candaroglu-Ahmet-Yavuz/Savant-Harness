#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod contract;
mod engine;

use contract::{AppInfo, Area, Effort, MockReply, Profile};
use harness_core::{router, runner, MockRequest};

/// Old conversations imported by the user (a local JSON file); empty when there is none.
#[tauri::command]
fn read_history() -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    std::fs::read_to_string(home.join(".local/share/savant-harness/history.json")).unwrap_or_default()
}

/// Write a text file into a folder the user chose (inside the home folder) under a safe,
/// unused name and return its path.
#[tauri::command]
fn save_download(dir: String, name: String, content: String) -> Result<String, String> {
    let safe: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_').collect();
    let safe = if safe.is_empty() || safe.starts_with('.') { "download.txt".to_string() } else { safe };
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).ok_or("No home folder")?;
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
        engine::send_chat_stream(effort_api, &system, &messages, max_tokens, folder.as_deref(), python, &mut |piece| {
            let _ = on_delta.send(piece.to_string());
        })
    })
    .await
    .map_err(|_| "The engine request was interrupted.".to_string())?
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
