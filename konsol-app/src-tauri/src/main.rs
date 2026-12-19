#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod contract;
mod engine;

use contract::{AppInfo, Area, Effort, MockReply, Profile};
use harness_core::{orchestrator, router, MockRequest};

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
        Ok(harness_core::subq::Outcome::Mock) => orchestrator::run_mock(request).map_err(str::to_owned)?,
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

#[tauri::command]
fn send_chat(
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
    engine::send_chat(effort_api, &system, &messages, max_tokens)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_profiles,
            send_mock,
            engine_status,
            connect_key,
            disconnect_key,
            send_chat
        ])
        .run(tauri::generate_context!())
        .expect("Failed to launch Savant-Harness");
}
