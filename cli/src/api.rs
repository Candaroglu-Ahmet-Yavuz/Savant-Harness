//! SubQ Savant 1.4 API client & system keyring integration for `subq`.
//!
//! Security invariants:
//! - API keys are NEVER passed on the command line (argv), NEVER written to logs
//!   or plain files, and NEVER printed unmasked.
//! - HTTP calls invoke `curl` via `std::process::Command`:
//!     * Authorization header is piped via `-H @-` on STDIN.
//!     * JSON request body is written to a `0600` temp file and unlinked
//!       immediately via a `Drop` guard (`TempFileGuard`).
//! - Key lookup priority:
//!     1. `SUBQ_FORCE_MOCK=1` -> disabled (mock mode)
//!     2. `SUBQ_API_KEY` env var (never written to keyring)
//!     3. `SUBQ_SAVANT_API_KEY` env var (never written to keyring)
//!     4. OS keyring (`secret-tool` on Linux, Keychain on macOS, Credential Manager on Windows)

use serde::Serialize;
use std::io::Write;
#[cfg(unix)]
use std::os::fd::AsRawFd;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::{agent_info, Profile};

pub const DEFAULT_API_BASE: &str = "https://api.subq.ai";
pub const ENGINE_MODEL: &str = "subq-savant-1.4";
pub const DEFAULT_MAX_TOKENS: u32 = 128_000;
/// Added to a reply the engine stopped at the length limit.
pub const CUT_OFF: &str = "[Cut off: the reply reached the length limit.]";
const CURL_MAX_TIME_SECS: &str = "86400";

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeySource {
    Env(&'static str),
    Keyring,
}

impl KeySource {
    pub fn label(&self) -> &'static str {
        match self {
            KeySource::Env(name) => name,
            KeySource::Keyring => "system keyring",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LiveUsage {
    pub prompt_tokens: usize,
    pub cached_tokens: usize,
    pub completion_tokens: usize,
    pub reasoning_tokens: usize,
    pub total_tokens: usize,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    /// The agent that wrote an assistant reply; never sent to the engine.
    pub agent: Option<String>,
}

/// Rounds of reading before the model has to answer.
const MAX_READ_ROUNDS: usize = 40;

/// One chat turn with optional folder reading and optional sandboxed Python.
/// Returns the answer, file read labels and number of model requests.
pub fn chat_with_tools(
    api_key: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_text: &str,
    reasoning_effort: &str,
    root: Option<&std::path::Path>,
    python: bool,
    trace: &mut dyn FnMut(&str),
) -> Result<(ChatCompletionResult, Vec<String>, usize), String> {
    chat_tool_loop(system_prompt, history, user_text, reasoning_effort, root, python, trace,
        &mut |body| chat_raw(api_key, body))
}

const MAX_PYTHON_CALLS: usize = 4;

fn available_tools(root: Option<&std::path::Path>, python: bool) -> Vec<serde_json::Value> {
    let mut tools = if root.is_some() {
        serde_json::from_str(harness_core::files::READ_TOOLS).expect("valid read tools")
    } else { Vec::new() };
    if python && harness_core::verify::python_available() {
        tools.push(harness_core::verify::chat_python_tool());
    }
    tools
}

fn safe_log(text: &str) -> String {
    text.chars().flat_map(|c| {
        if c.is_control() && c != '\n' && c != '\t' {
            c.escape_default().collect::<Vec<_>>()
        } else { vec![c] }
    }).collect()
}

fn chat_tool_loop(
    system_prompt: &str,
    history: &[ChatMessage],
    user_text: &str,
    reasoning_effort: &str,
    root: Option<&std::path::Path>,
    python: bool,
    trace: &mut dyn FnMut(&str),
    ask: &mut dyn FnMut(&serde_json::Value) -> Result<serde_json::Value, String>,
) -> Result<(ChatCompletionResult, Vec<String>, usize), String> {
    use serde_json::{json, Value};
    let system = if python {
        format!("{system_prompt}\n\n{}", harness_core::verify::PYTHON_RULE)
    } else { system_prompt.to_string() };
    let mut messages = vec![json!({"role": "system", "content": system})];
    messages.extend(history.iter().map(|m| json!({"role": m.role, "content": m.content})));
    messages.push(json!({"role": "user", "content": user_text}));
    let mut python_left = if python { MAX_PYTHON_CALLS } else { 0 };
    let mut usage = LiveUsage { prompt_tokens: 0, cached_tokens: 0, completion_tokens: 0, reasoning_tokens: 0, total_tokens: 0 };
    let (mut answer, mut reads) = (String::new(), Vec::new());
    let mut requests = 0;
    for round in 0..=MAX_READ_ROUNDS {
        let mut body = json!({"model": ENGINE_MODEL, "messages": messages, "reasoning_effort": reasoning_effort, "max_tokens": DEFAULT_MAX_TOKENS});
        // The last round has no tools, so it must answer.
        if round < MAX_READ_ROUNDS {
            let tools = available_tools(root, python_left > 0);
            if !tools.is_empty() {
                body["tools"] = json!(tools);
            }
        }
        let v = ask(&body)?;
        requests += 1;
        let u = &v["usage"];
        let n = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        usage.prompt_tokens += n(&u["prompt_tokens"]);
        usage.completion_tokens += n(&u["completion_tokens"]);
        usage.cached_tokens += n(&u["prompt_tokens_details"]["cached_tokens"]);
        usage.reasoning_tokens += n(&u["completion_tokens_details"]["reasoning_tokens"]);
        usage.total_tokens += n(&u["total_tokens"]);
        let msg = &v["choices"][0]["message"];
        let text = msg["content"].as_str().unwrap_or("").trim();
        if !text.is_empty() {
            if !answer.is_empty() {
                answer.push_str("\n\n");
            }
            answer.push_str(text);
        }
        let calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();
        if calls.is_empty() || round == MAX_READ_ROUNDS {
            break;
        }
        messages.push(json!({"role": "assistant", "content": msg["content"], "tool_calls": calls}));
        for call in &calls {
            let args: Value = serde_json::from_str(call["function"]["arguments"].as_str().unwrap_or("{}")).unwrap_or_default();
            let name = call["function"]["name"].as_str().unwrap_or("");
            let output = if name == "run_python" {
                let code = args["code"].as_str();
                let output = if python_left == 0 {
                    "ERROR: Python is off or the per-answer call limit is reached.".into()
                } else {
                    python_left -= 1;
                    match code {
                        Some(code) => match harness_core::verify::run_chat_python(code) {
                            Ok(run) => format!("{}\n{}", if run.passed { "Exit: success" } else { "Exit: failed" }, run.output),
                            Err(e) => format!("ERROR: {e}"),
                        },
                        None => "ERROR: code must be a string.".into(),
                    }
                };
                trace(&safe_log(&format!("run_python:\n{}\nOutput:\n{output}", code.unwrap_or("(missing code)"))));
                output
            } else if let Some(root) = root {
                let (label, output) = harness_core::files::run_read_tool(root, name, args["path"].as_str().unwrap_or("."), args["from_line"].as_u64().unwrap_or(1) as usize);
                reads.push(label);
                output
            } else {
                "ERROR: No folder is open.".into()
            };
            messages.push(json!({"role": "tool", "tool_call_id": call["id"], "content": output}));
        }
    }
    if answer.is_empty() {
        // The engine can spend the whole token budget on reasoning and stop before it writes anything.
        // One more request without tools, at a lower effort, asks it to answer from what it has.
        messages.push(json!({"role": "user", "content": "Your reasoning used the whole budget before you wrote an answer. Give your best final answer now, in the format the question asks for, without further analysis."}));
        let body = json!({"model": ENGINE_MODEL, "messages": messages, "reasoning_effort": "high", "max_tokens": DEFAULT_MAX_TOKENS});
        let v = ask(&body)?;
        requests += 1;
        let u = &v["usage"];
        let n = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        usage.prompt_tokens += n(&u["prompt_tokens"]);
        usage.completion_tokens += n(&u["completion_tokens"]);
        usage.cached_tokens += n(&u["prompt_tokens_details"]["cached_tokens"]);
        usage.reasoning_tokens += n(&u["completion_tokens_details"]["reasoning_tokens"]);
        usage.total_tokens += n(&u["total_tokens"]);
        answer = v["choices"][0]["message"]["content"].as_str().unwrap_or("").trim().to_string();
    }
    if answer.is_empty() {
        return Err("The engine used tools but gave no answer. Ask again.".to_string());
    }
    Ok((ChatCompletionResult { content: answer, usage }, reads, requests))
}

/// After a switch the model tends to keep the name it reads in earlier replies,
/// so a system turn right before the new message says who answers now (at the
/// end of the system prompt it was not enough). Same wording as the desktop app.
pub fn switch_note(current: &str, history: &[ChatMessage]) -> Option<String> {
    let mut others: Vec<&str> = Vec::new();
    for agent in history.iter().filter_map(|m| m.agent.as_deref()) {
        if agent != current && !others.contains(&agent) {
            others.push(agent);
        }
    }
    if others.is_empty() {
        return None;
    }
    let others = others.join(" or ");
    Some(format!(
        "AGENT SWITCH: the user changed the agent. You are now {current}, not {others}. Earlier replies in this conversation that use the name {others} were written by another agent; they are context only. If you are asked who you are, answer {current}."
    ))
}

#[derive(Clone, Debug)]
pub struct ChatCompletionResult {
    pub content: String,
    pub usage: LiveUsage,
}

// ---------------------------------------------------------------- masking & helpers

/// Mask an API key for display: e.g. `sk-proj…abc`. Never exposes the secret.
pub fn mask_key(key: &str) -> String {
    let trimmed = key.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() >= 11 {
        let prefix: String = chars[..7].iter().collect();
        let suffix: String = chars[chars.len() - 3..].iter().collect();
        format!("{prefix}…{suffix}")
    } else if chars.len() >= 5 {
        let prefix: String = chars[..2].iter().collect();
        let suffix: String = chars[chars.len() - 2..].iter().collect();
        format!("{prefix}…{suffix}")
    } else if chars.is_empty() {
        "(empty)".to_string()
    } else {
        "***".to_string()
    }
}

fn forced_mock() -> bool {
    std::env::var("SUBQ_FORCE_MOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn api_base() -> String {
    std::env::var("SUBQ_API_BASE")
        .ok()
        .map(|s| s.trim().trim_end_matches('/').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_API_BASE.to_string())
}

fn curl_bin() -> PathBuf {
    std::env::var_os("SUBQ_CURL_BIN")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(harness_core::paths::system_curl)
}

// ---------------------------------------------------------------- OS keyring

pub fn keyring_lookup() -> Option<String> {
    harness_core::keyring::lookup()
}

pub fn keyring_store(key: &str) -> Result<(), String> {
    harness_core::keyring::store(key)
}

pub fn keyring_clear() -> Result<(), String> {
    harness_core::keyring::clear()
}

/// Resolve the active SubQ API key (env var first, then system keyring).
/// Never writes env keys to the keyring.
pub fn resolve_api_key() -> Option<(String, KeySource)> {
    if forced_mock() {
        return None;
    }
    if let Ok(val) = std::env::var("SUBQ_API_KEY") {
        let k = val.trim().to_string();
        if !k.is_empty() {
            return Some((k, KeySource::Env("SUBQ_API_KEY")));
        }
    }
    if let Ok(val) = std::env::var("SUBQ_SAVANT_API_KEY") {
        let k = val.trim().to_string();
        if !k.is_empty() {
            return Some((k, KeySource::Env("SUBQ_SAVANT_API_KEY")));
        }
    }
    keyring_lookup().map(|k| (k, KeySource::Keyring))
}

// ---------------------------------------------------------------- temp file guard (0600)

struct TempFileGuard {
    path: PathBuf,
}

impl TempFileGuard {
    fn write_json_0600(bytes: &[u8]) -> Result<Self, String> {
        let pid = std::process::id();
        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("subq-req-{pid}-{seq}.json"));
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        opts.mode(0o600);
        let mut f = opts
            .open(&path)
            .map_err(|e| format!("Failed to create temporary request file: {e}"))?;
        if let Err(e) = f.write_all(bytes) {
            let _ = std::fs::remove_file(&path);
            return Err(format!("Failed to write request body: {e}"));
        }
        Ok(Self { path })
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

// ---------------------------------------------------------------- curl HTTP transport

struct CurlResponse {
    status: u16,
    body: String,
}

fn run_curl(
    url: &str,
    api_key: &str,
    post_json: Option<&[u8]>,
) -> Result<CurlResponse, String> {
    let _tmp_guard = match post_json {
        Some(bytes) => Some(TempFileGuard::write_json_0600(bytes)?),
        None => None,
    };

    let mut cmd = Command::new(curl_bin());
    harness_core::paths::scrub_secret_env(&mut cmd);
    cmd.args([
        "-q",
        "-sS",
        "--max-time",
        CURL_MAX_TIME_SECS,
        "-w",
        "\n%{http_code}",
        "-H",
        "@-",
    ]);
    if let Some(ref tmp) = _tmp_guard {
        cmd.arg("-X").arg("POST");
        cmd.arg("--data-binary")
            .arg(format!("@{}", tmp.path.display()));
    }
    cmd.arg(url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to invoke curl: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let mut headers = format!("Authorization: Bearer {}\n", api_key.trim());
        if post_json.is_some() {
            headers.push_str("Content-Type: application/json\n");
        }
        let _ = stdin.write_all(headers.as_bytes());
    }

    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl failed: {e}"))?;

    if !out.status.success() {
        let code = out.status.code().unwrap_or(-1);
        let msg = match code {
            6 => "Network error: could not resolve host (check internet connection).".to_string(),
            7 => "Network error: failed to connect to api.subq.ai.".to_string(),
            28 => "Request timed out after 600 seconds.".to_string(),
            _ => format!("Network error (curl exit {code})."),
        };
        return Err(msg);
    }

    let raw = String::from_utf8_lossy(&out.stdout).into_owned();
    let trimmed = raw.trim_end_matches(&['\r', '\n'][..]);
    let (body, status_str) = match trimmed.rsplit_once('\n') {
        Some((b, s)) => (b.to_string(), s.trim()),
        None => (String::new(), trimmed.trim()),
    };
    let status = status_str
        .parse::<u16>()
        .map_err(|_| "Unexpected response from SubQ API (missing HTTP status).".to_string())?;

    Ok(CurlResponse { status, body })
}

fn extract_api_error_detail(body: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(body).ok()?;
    let msg = v
        .get("error")
        .and_then(|e| e.get("message").and_then(|m| m.as_str()).or_else(|| e.as_str()))
        .or_else(|| v.get("message").and_then(|m| m.as_str()))?;
    let clean = msg.trim();
    if clean.is_empty() {
        None
    } else {
        let short: String = clean.chars().take(160).collect();
        Some(short)
    }
}

fn map_http_error(status: u16, body: &str) -> String {
    let detail = extract_api_error_detail(body);
    match status {
        401 => "Invalid API key (HTTP 401).".to_string(),
        403 => "Access forbidden (HTTP 403).".to_string(),
        429 => match detail {
            Some(d) => format!("Rate limit exceeded (HTTP 429): {d}"),
            None => "Rate limit exceeded (HTTP 429).".to_string(),
        },
        _ => match detail {
            Some(d) => format!("SubQ API error (HTTP {status}): {d}"),
            None => format!("SubQ API error (HTTP {status})."),
        },
    }
}

// ---------------------------------------------------------------- public API calls

/// Verify an API key against `GET /v1/models`. Returns model IDs on HTTP 200.
pub fn verify_key(api_key: &str) -> Result<Vec<String>, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    let url = format!("{}/v1/models", api_base());
    let resp = run_curl(&url, key, None)?;
    if resp.status != 200 {
        return Err(map_http_error(resp.status, &resp.body));
    }
    let mut models = Vec::new();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&resp.body) {
        if let Some(arr) = v.get("data").and_then(|d| d.as_array()) {
            for item in arr {
                if let Some(id) = item.get("id").and_then(|s| s.as_str()) {
                    models.push(id.to_string());
                }
            }
        }
    }
    if models.is_empty() {
        models.push(ENGINE_MODEL.to_string());
    }
    Ok(models)
}

#[derive(Serialize)]
struct WireMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    reasoning_effort: &'a str,
    max_tokens: u32,
}

/// Send a single live chat completion request to `POST /v1/chat/completions` with default max_tokens.
pub fn chat_completion(
    api_key: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_text: &str,
    reasoning_effort: &str,
) -> Result<ChatCompletionResult, String> {
    chat_completion_with_max_tokens(
        api_key,
        system_prompt,
        history,
        user_text,
        reasoning_effort,
        DEFAULT_MAX_TOKENS,
    )
}

/// Send a single live chat completion request with an explicit `max_tokens` cap.
pub fn chat_completion_with_max_tokens(
    api_key: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_text: &str,
    reasoning_effort: &str,
    max_tokens: u32,
) -> Result<ChatCompletionResult, String> {
    let mut messages = Vec::with_capacity(history.len() + 2);
    if !system_prompt.trim().is_empty() {
        messages.push(WireMessage {
            role: "system",
            content: system_prompt,
        });
    }
    for msg in history {
        messages.push(WireMessage {
            role: &msg.role,
            content: &msg.content,
        });
    }
    messages.push(WireMessage {
        role: "user",
        content: user_text,
    });

    let req = ChatRequest {
        model: ENGINE_MODEL,
        messages,
        reasoning_effort,
        max_tokens,
    };
    let body_bytes =
        serde_json::to_vec(&req).map_err(|e| format!("Failed to encode request JSON: {e}"))?;

    let url = format!("{}/v1/chat/completions", api_base());
    let resp = run_curl(&url, api_key, Some(&body_bytes))?;
    if resp.status != 200 {
        return Err(map_http_error(resp.status, &resp.body));
    }

    let v: serde_json::Value = serde_json::from_str(&resp.body)
        .map_err(|_| "Invalid JSON response from SubQ API.".to_string())?;

    let content = v
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .ok_or_else(|| {
            if v["choices"][0]["finish_reason"] == "length" {
                "The reply reached the length limit before any answer; use a lower effort or a narrower task.".to_string()
            } else {
                "SubQ API response missing choices[0].message.content.".to_string()
            }
        })?
        .to_string();
    let content = if v["choices"][0]["finish_reason"] == "length" { format!("{content}\n\n{CUT_OFF}") } else { content };

    let usage_obj = v.get("usage");
    let prompt_tokens = usage_obj
        .and_then(|u| u.get("prompt_tokens"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as usize;
    let completion_tokens = usage_obj
        .and_then(|u| u.get("completion_tokens"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as usize;
    let cached_tokens = usage_obj
        .and_then(|u| u.get("prompt_tokens_details"))
        .and_then(|d| d.get("cached_tokens"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as usize;
    let reasoning_tokens = usage_obj
        .and_then(|u| u.get("completion_tokens_details"))
        .and_then(|d| d.get("reasoning_tokens"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as usize;
    let total_tokens = usage_obj
        .and_then(|u| u.get("total_tokens"))
        .and_then(|x| x.as_u64())
        .map(|x| x as usize)
        .unwrap_or_else(|| prompt_tokens + completion_tokens);

    Ok(ChatCompletionResult {
        content,
        usage: LiveUsage {
            prompt_tokens,
            cached_tokens,
            completion_tokens,
            reasoning_tokens,
            total_tokens,
        },
    })
}

/// What a streamed reply carried: the text, the usage block, and whatever was
/// not an event (an error body) plus the HTTP status.
#[derive(Default)]
struct Streamed {
    content: String,
    usage: serde_json::Value,
    other: String,
    status: u16,
}

/// Reads server-sent events as curl prints them, handing on each piece of text.
fn read_events(reader: impl std::io::BufRead, on_delta: &mut dyn FnMut(&str)) -> Streamed {
    let mut out = Streamed::default();
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if let Some(status) = line.strip_prefix("__HTTP__") {
            out.status = status.trim().parse().unwrap_or(0);
        } else if let Some(data) = line.strip_prefix("data:") {
            let Ok(event) = serde_json::from_str::<serde_json::Value>(data.trim()) else { continue };
            if event.get("usage").is_some_and(serde_json::Value::is_object) {
                out.usage = event["usage"].clone();
            }
            if let Some(piece) = event["choices"][0]["delta"]["content"].as_str() {
                if !piece.is_empty() {
                    out.content.push_str(piece);
                    on_delta(piece);
                }
            }
        } else if !line.is_empty() && out.other.len() < 4096 {
            out.other.push_str(&line);
        }
    }
    out
}

const NO_TEXT: &str = "SubQ API response had no text.";

/// A chat completion whose answer arrives piece by piece through `on_delta`.
/// The engine can spend the whole token budget on reasoning and write nothing;
/// then one more request at a low effort asks it to answer from what it has.
pub fn chat_completion_stream(
    api_key: &str,
    system_prompt: &str,
    history: &[ChatMessage],
    user_text: &str,
    reasoning_effort: &str,
    on_delta: &mut dyn FnMut(&str),
) -> Result<ChatCompletionResult, String> {
    let mut messages = vec![serde_json::json!({"role": "system", "content": system_prompt})];
    messages.extend(history.iter().map(|m| serde_json::json!({"role": m.role, "content": m.content})));
    messages.push(serde_json::json!({"role": "user", "content": user_text}));
    match stream_request(api_key, &messages, reasoning_effort, on_delta) {
        Err(e) if e == NO_TEXT => {
            messages.push(serde_json::json!({"role": "user", "content": "Your reasoning used the whole budget before you wrote an answer. Give your best final answer now, in the format the question asks for, without further analysis."}));
            stream_request(api_key, &messages, "low", on_delta)
        }
        other => other,
    }
}

fn stream_request(
    api_key: &str,
    messages: &[serde_json::Value],
    reasoning_effort: &str,
    on_delta: &mut dyn FnMut(&str),
) -> Result<ChatCompletionResult, String> {
    let body = serde_json::json!({
        "model": ENGINE_MODEL,
        "messages": messages,
        "reasoning_effort": reasoning_effort,
        "max_tokens": DEFAULT_MAX_TOKENS,
        "stream": true,
        "stream_options": {"include_usage": true},
    });
    let bytes = serde_json::to_vec(&body).map_err(|e| format!("Failed to encode request JSON: {e}"))?;
    let tmp = TempFileGuard::write_json_0600(&bytes)?;

    let mut cmd = Command::new(curl_bin());
    harness_core::paths::scrub_secret_env(&mut cmd);
    let mut child = cmd
        .args(["-q", "-sS", "-N", "--max-time", "86400", "-w", "\n__HTTP__%{http_code}", "-H", "@-", "-X", "POST", "--data-binary"])
        .arg(format!("@{}", tmp.path.display()))
        .arg(format!("{}/v1/chat/completions", api_base()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to invoke curl: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let headers = format!("Authorization: Bearer {}\nContent-Type: application/json\n", api_key.trim());
        let _ = stdin.write_all(headers.as_bytes());
    }
    let stdout = child.stdout.take().ok_or_else(|| "curl gave no output.".to_string())?;
    let reply = read_events(std::io::BufReader::new(stdout), on_delta);
    let status = child.wait().map_err(|e| format!("curl failed: {e}"))?;

    if reply.status != 0 && reply.status != 200 {
        return Err(map_http_error(reply.status, &reply.other));
    }
    if !status.success() || reply.status != 200 {
        return Err("Network error: the reply was cut off.".to_string());
    }
    if reply.content.is_empty() {
        return Err(NO_TEXT.to_string());
    }
    let count = |v: &serde_json::Value| v.as_u64().unwrap_or(0) as usize;
    let u = &reply.usage;
    let prompt_tokens = count(&u["prompt_tokens"]);
    let completion_tokens = count(&u["completion_tokens"]);
    Ok(ChatCompletionResult {
        content: reply.content,
        usage: LiveUsage {
            prompt_tokens,
            cached_tokens: count(&u["prompt_tokens_details"]["cached_tokens"]),
            completion_tokens,
            reasoning_tokens: count(&u["completion_tokens_details"]["reasoning_tokens"]),
            total_tokens: u["total_tokens"].as_u64().map_or(prompt_tokens + completion_tokens, |t| t as usize),
        },
    })
}

#[cfg(test)]
mod stream_tests {
    use super::*;

    #[test]
    fn reads_pieces_usage_and_status() {
        let feed = "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\"}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"content\":\"Mer\"}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"content\":\"haba\"}}]}\n\n\
data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7}}\n\ndata: [DONE]\n\n__HTTP__200";
        let mut seen = Vec::new();
        let out = read_events(feed.as_bytes(), &mut |p| seen.push(p.to_string()));
        assert_eq!(seen, ["Mer", "haba"]);
        assert_eq!((out.content.as_str(), out.status, out.usage["prompt_tokens"].as_u64()), ("Merhaba", 200, Some(7)));
    }

    #[test]
    fn keeps_an_error_body() {
        let out = read_events("{\"detail\":\"no credit\"}\n__HTTP__402".as_bytes(), &mut |_| panic!("no text"));
        assert_eq!((out.status, out.content.as_str()), (402, ""));
        assert!(out.other.contains("no credit"));
    }
}

/// Send a raw chat-completions body (used by the agent loop for tool calling).
/// The reply is streamed, so a long one is not lost on a silent connection, and
/// is returned in the shape of a whole reply; the key never leaves this module.
pub fn chat_raw(api_key: &str, body: &serde_json::Value) -> Result<serde_json::Value, String> {
    let mut body = body.clone();
    body["stream"] = serde_json::json!(true);
    body["stream_options"] = serde_json::json!({"include_usage": true});
    let bytes = serde_json::to_vec(&body).map_err(|e| format!("Failed to encode request JSON: {e}"))?;
    let tmp = TempFileGuard::write_json_0600(&bytes)?;
    let mut cmd = Command::new(curl_bin());
    harness_core::paths::scrub_secret_env(&mut cmd);
    let mut child = cmd
        .args(["-q", "-sS", "-N", "--max-time", "86400", "-w", "\n__HTTP__%{http_code}", "-H", "@-", "-X", "POST", "--data-binary"])
        .arg(format!("@{}", tmp.path.display()))
        .arg(format!("{}/v1/chat/completions", api_base()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to invoke curl: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let headers = format!("Authorization: Bearer {}\nContent-Type: application/json\n", api_key.trim());
        let _ = stdin.write_all(headers.as_bytes());
    }
    let stdout = child.stdout.take().ok_or_else(|| "curl gave no output.".to_string())?;
    let (reply, status) = whole_reply(std::io::BufReader::new(stdout));
    let exit = child.wait().map_err(|e| format!("curl failed: {e}"))?;
    match reply {
        Ok(reply) if status == 200 && exit.success() => Ok(reply),
        Err(other) if status != 0 && status != 200 => Err(map_http_error(status, &other)),
        Err(other) if status == 200 && exit.success() => {
            serde_json::from_str(&other).map_err(|_| "Invalid JSON response from SubQ API.".to_string())
        }
        _ => Err("Network error: the reply was cut off.".to_string()),
    }
}

/// Put streamed pieces (text and tool calls) back into one reply. `Err` holds
/// what was not an event: an error body, or a reply that did not stream.
fn whole_reply(reader: impl std::io::BufRead) -> (Result<serde_json::Value, String>, u16) {
    use serde_json::{json, Value};
    let (mut content, mut calls, mut finish) = (String::new(), Vec::<Value>::new(), Value::Null);
    let (mut usage, mut other, mut status, mut events) = (Value::Null, String::new(), 0, false);
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if let Some(code) = line.strip_prefix("__HTTP__") {
            status = code.trim().parse().unwrap_or(0);
            continue;
        }
        let Some(data) = line.strip_prefix("data:") else {
            other.push_str(&line);
            continue;
        };
        let Ok(event) = serde_json::from_str::<Value>(data.trim()) else { continue };
        events = true;
        if event["usage"].is_object() {
            usage = event["usage"].clone();
        }
        let choice = &event["choices"][0];
        if !choice["finish_reason"].is_null() {
            finish = choice["finish_reason"].clone();
        }
        content.push_str(choice["delta"]["content"].as_str().unwrap_or(""));
        for (n, piece) in choice["delta"]["tool_calls"].as_array().into_iter().flatten().enumerate() {
            let at = piece["index"].as_u64().map_or(n, |i| i as usize).min(63);
            while calls.len() <= at {
                calls.push(json!({"id": "", "type": "function", "function": {"name": "", "arguments": ""}}));
            }
            if let Some(id) = piece["id"].as_str().filter(|id| !id.is_empty()) {
                calls[at]["id"] = json!(id);
            }
            if let Some(name) = piece["function"]["name"].as_str().filter(|name| !name.is_empty()) {
                calls[at]["function"]["name"] = json!(name);
            }
            if let Some(more) = piece["function"]["arguments"].as_str() {
                let so_far = calls[at]["function"]["arguments"].as_str().unwrap_or("").to_string();
                calls[at]["function"]["arguments"] = json!(so_far + more);
            }
        }
    }
    if !events {
        return (Err(other), status);
    }
    let mut message = json!({"role": "assistant", "content": content});
    if !calls.is_empty() {
        message["tool_calls"] = Value::Array(calls);
    }
    (Ok(json!({"choices": [{"message": message, "finish_reason": finish}], "usage": usage})), status)
}

/// One Decisions API (Snap) call. SubQ is asked not to store the request.
pub fn decide(api_key: &str, model: &str, request: &serde_json::Value) -> Result<serde_json::Value, String> {
    let body = serde_json::json!({
        "model": model,
        "store": false,
        "state": request.get("state"),
        "questions": request.get("questions"),
    });
    let body_bytes =
        serde_json::to_vec(&body).map_err(|e| format!("Failed to encode request JSON: {e}"))?;
    let url = format!("{}/v1/systemone", api_base());
    let resp = run_curl(&url, api_key, Some(&body_bytes))?;
    if resp.status != 200 {
        return Err(map_http_error(resp.status, &resp.body));
    }
    serde_json::from_str(&resp.body).map_err(|_| "Invalid JSON response from SubQ API.".to_string())
}

/// System prompt for the active Savant-Harness profile.
/// A Work agent's identity from the file the desktop app also reads.
fn identity_prompt(id: &str) -> Option<&'static str> {
    static FILE: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        serde_json::from_str(include_str!("../../konsol-app/shared/identities.json"))
            .expect("identities.json is valid")
    })["agents"][id]["prompt"]
        .as_str()
}

/// How every agent names and fixes a problem. The desktop app sends the same file.
pub const WORK_DISCIPLINE: &str = include_str!("../../konsol-app/shared/work-discipline.md");

pub fn profile_system_prompt(p: &Profile) -> String {
    // The 12 Work agents: the same text the desktop app sends.
    if let Some(identity) = identity_prompt(&p.id) {
        return format!("{identity}\n\n{WORK_DISCIPLINE}\n{}", crate::crew::ENVIRONMENT_PROMPT_SECTION);
    }
    let info = agent_info(p);
    let style = crate::models::working_style_en(&p.id);
    let role_line = format!("Role: {}.", p.subtitle);
    format!(
        "IDENTITY (always follow): Your name is {id}. You are one of the 12 core AI agents of Savant-Harness, a harness built on Subquadratic's SubQ Savant 1.4 engine ({eng}). Generation and discipline: {grp}. {role} Thinking faculty: {th}. Task expertise: {ex}. Context window: {ctx}.\n\
When the user asks who you are, which model or agent they are talking to, or what you do, answer in the user's language and start with: \"I am {id}, a Savant-Harness agent running on SubQ Savant 1.4.\" Then explain your thinking faculty, your expertise and your role in one or two sentences. Never introduce yourself only as 'SubQ' and never claim to be a different model.\n\
WORKING STYLE: {style}\n\
WORKING RULES: think with your own discipline ({th}); stay inside your role; do not invent facts, say what evidence is missing; keep research, decision and synthesis separate; answer clearly and concisely.\n\
{env}",
        id = p.id, eng = ENGINE_MODEL, grp = p.group, role = role_line, th = info.thinking, ex = info.expertise, ctx = p.context, style = style, env = crate::crew::ENVIRONMENT_PROMPT_SECTION
    )
}

// ---------------------------------------------------------------- no-echo secret input (TTY)

#[cfg(unix)]
struct NoEchoGuard {
    fd: libc::c_int,
    orig: libc::termios,
}

#[cfg(unix)]
impl NoEchoGuard {
    fn enter(fd: libc::c_int) -> std::io::Result<Self> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut hidden = orig;
        hidden.c_lflag &= !libc::ECHO;
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &hidden) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self { fd, orig })
    }
}

#[cfg(unix)]
impl Drop for NoEchoGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.orig);
        }
    }
}

/// Read a secret from stdin without echoing when attached to a TTY.
#[cfg(unix)]
pub fn read_secret_line(prompt: &str) -> Result<String, String> {
    use std::io::IsTerminal;
    let stdin = std::io::stdin();
    let is_tty = stdin.is_terminal();
    if is_tty {
        eprint!("{prompt}");
        let _ = std::io::stderr().flush();
    }
    let _guard = if is_tty {
        Some(
            NoEchoGuard::enter(stdin.as_raw_fd())
                .map_err(|e| format!("Failed to disable terminal echo: {e}"))?,
        )
    } else {
        None
    };

    let mut line = String::new();
    let n = stdin
        .read_line(&mut line)
        .map_err(|e| format!("Failed to read API key: {e}"))?;
    if is_tty {
        eprintln!();
    }
    if n == 0 {
        return Err("No API key provided.".to_string());
    }
    let key = line.trim().to_string();
    if key.is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    Ok(key)
}

/// Read a secret without echoing on Windows via PowerShell `Read-Host -AsSecureString`.
#[cfg(windows)]
pub fn read_secret_line(prompt: &str) -> Result<String, String> {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal() {
        let mut line = String::new();
        let n = std::io::stdin()
            .read_line(&mut line)
            .map_err(|e| format!("Failed to read API key: {e}"))?;
        if n == 0 {
            return Err("No API key provided.".to_string());
        }
        let key = line.trim().to_string();
        if key.is_empty() {
            return Err("API key cannot be empty.".to_string());
        }
        return Ok(key);
    }
    let ps = harness_core::paths::system_powershell()
        .map_err(|_| "Hidden input failed; pipe the key via `subq connect --stdin`.".to_string())?;
    eprint!("{prompt}");
    let _ = std::io::stderr().flush();
    let script = "[Console]::OutputEncoding=[System.Text.UTF8Encoding]::new($false); \
                  $s=Read-Host -AsSecureString; \
                  $b=[Runtime.InteropServices.Marshal]::SecureStringToBSTR($s); \
                  try { [Console]::Out.Write([Runtime.InteropServices.Marshal]::PtrToStringBSTR($b)) } \
                  finally { [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($b) }";
    let mut cmd = Command::new(ps);
    harness_core::paths::scrub_secret_env(&mut cmd);
    let out = cmd
        .args(["-NoProfile", "-Command", script])
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|_| "Hidden input failed; pipe the key via `subq connect --stdin`.".to_string())?;
    if !out.status.success() {
        return Err("Hidden input failed; pipe the key via `subq connect --stdin`.".to_string());
    }
    let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if key.is_empty() {
        return Err("API key cannot be empty.".to_string());
    }
    Ok(key)
}

#[cfg(not(any(unix, windows)))]
pub fn read_secret_line(_prompt: &str) -> Result<String, String> {
    Err("Hidden input is unavailable on this OS; use `subq connect --stdin`.".to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_profile_carries_the_work_discipline() {
        for p in crate::profiles("chat").into_iter().chain(crate::profiles("work")) {
            let prompt = super::profile_system_prompt(&p);
            for label in ["CODA", "SYNT", "DATA", "TERM", "BROW", "PLUG", "PARS", "TRIP", "FLAW", "SLIP", "REGR", "GROQ", "BALK", "DRAG", "MASK", "FUZZ"] {
                assert!(prompt.contains(&format!("- {label}:")), "{} misses {label}", p.id);
            }
        }
    }
    #[test]
    fn every_profile_has_a_fixed_way_to_say_who_it_is() {
        for p in crate::profiles("chat").into_iter().chain(crate::profiles("work")) {
            let (gen, name) = p.id.trim_start_matches("SUB-Q").split_once('-').unwrap();
            let prompt = super::profile_system_prompt(&p);
            assert!(prompt.contains(&format!("\"I am {name} {gen} by SubQ")), "{}", p.id);
            assert!(prompt.contains(&format!("\"Ben {name} {gen}, SubQ")), "{}", p.id);
            assert!(prompt.contains("which model or AI you are or use"), "{}", p.id);
        }
    }
    #[test]
    fn every_work_profile_knows_its_two_siblings() {
        for p in crate::profiles("work") {
            let prompt = super::profile_system_prompt(&p);
            let tier = &p.id["SUB-Q".len().."SUB-Q".len() + 3];
            let family = prompt.split("Your family (").nth(1).unwrap_or_else(|| panic!("{} has no family", p.id));
            assert!(family.matches(&format!("- SUB-Q{tier}-")).count() >= 3, "{}", p.id);
            assert!(prompt.contains(&format!("- {} (you):", p.id)), "{}", p.id);
            assert!(prompt.contains("Judge the need in every message."), "{}", p.id);
        }
    }
    #[test]
    fn every_chat_profile_is_a_router_that_knows_the_roster() {
        let team = |tier: &str| match tier {
            "6.4" => ["Robust", "Zenith", "Savant"],
            "6.3" => ["Vertex", "Zenith", "Savant"],
            "6.2" => ["Zenith", "Robust", "Vertex"],
            _ => ["Savant", "Robust", "Vertex"],
        };
        let chat = crate::profiles("chat");
        assert_eq!(chat.len(), 12);
        for p in &chat {
            let prompt = super::profile_system_prompt(p);
            let tier = &p.id["SUB-Q".len().."SUB-Q".len() + 3];
            for (gen, names) in ["6.4", "6.3", "6.2", "6.1"].iter().map(|g| (g, team(g))) {
                for name in names {
                    assert!(prompt.contains(&format!("SUB-Q{gen}-{name}")), "{} misses {gen}-{name}", p.id);
                }
            }
            for name in team(tier) {
                assert!(prompt.contains(&format!("SUB-Q{tier}-{name}")), "{} misses its own {name}", p.id);
            }
            assert!(prompt.contains("not a separate language model but a router"), "{}", p.id);
            assert!(prompt.contains("NOT in the Chat model list"), "{}", p.id);
            assert!(prompt.contains("When the topic changes"), "{}", p.id);
            assert!(prompt.starts_with(&format!("You are {}", p.id)), "{}: {prompt}", p.id);
            assert!(prompt.contains("You cannot switch or call a profile yourself"), "{}", p.id);
        }
    }
    #[test]
    fn switching_agents_restates_who_answers_now() {
        let reply = |agent: &str| super::ChatMessage { role: "assistant".into(), content: "hi".into(), agent: Some(agent.into()) };
        let history = [reply("SUB-Q6.4-Robust"), reply("SUB-Q6.4-Robust"), reply("SUB-Q6.4-Savant")];
        let note = super::switch_note("SUB-Q6.4-Savant", &history).expect("another agent spoke");
        assert!(note.contains("You are now SUB-Q6.4-Savant"), "{note}");
        assert!(note.contains("use the name SUB-Q6.4-Robust were written by another agent"), "{note}");
        assert_eq!(super::switch_note("SUB-Q6.4-Savant", &history[2..]), None);
        assert_eq!(super::switch_note("SUB-Q6.4-Savant", &[]), None);
    }
    use super::*;

    #[test]
    fn mask_key_preserves_prefix_and_last_three_only() {
        assert_eq!(mask_key("sk-proj-1234567890abcdef"), "sk-proj…def");
        assert_eq!(mask_key("sk-subq-secret999"), "sk-subq…999");
        assert_eq!(mask_key("short"), "sh…rt");
        assert_eq!(mask_key("abc"), "***");
        assert_eq!(mask_key(""), "(empty)");
    }

    #[test]
    fn map_http_error_formats_concise_messages() {
        assert_eq!(map_http_error(401, "{}"), "Invalid API key (HTTP 401).");
        assert!(map_http_error(429, r#"{"error":{"message":"slow down"}}"#).contains("Rate limit exceeded (HTTP 429): slow down"));
        assert!(map_http_error(500, r#"{"error":"boom"}"#).contains("HTTP 500"));
    }
}

#[cfg(test)]
mod whole_reply_tests {
    #[test]
    fn joins_text_and_tool_calls() {
        let feed = concat!(
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\"}}]}}]}\n",
            "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\":\\\"a\\\"}\"}}]},\"finish_reason\":\"tool_calls\"}]}\n",
            "data: {\"choices\":[],\"usage\":{\"total_tokens\":9}}\n",
            "data: [DONE]\n__HTTP__200"
        );
        let (reply, status) = super::whole_reply(feed.as_bytes());
        let reply = reply.unwrap();
        assert_eq!(status, 200);
        assert_eq!(reply["choices"][0]["message"]["tool_calls"][0]["function"]["arguments"], "{\"path\":\"a\"}");
        assert_eq!(reply["usage"]["total_tokens"], 9);
        let (plain, status) = super::whole_reply("{\"detail\":\"no\"}\n__HTTP__402".as_bytes());
        assert_eq!((plain.unwrap_err().as_str(), status), ("{\"detail\":\"no\"}", 402));
    }
}

#[cfg(test)]
mod python_tool_tests {
    use super::*;
    use serde_json::json;

    fn call(code: &str) -> serde_json::Value {
        json!({"id":"p1","type":"function","function":{"name":"run_python","arguments":json!({"code":code}).to_string()}})
    }

    #[test]
    fn off_omits_python_even_with_folder_and_refuses_unsolicited_call() {
        assert!(available_tools(None, false).is_empty());
        let tools = available_tools(Some(std::path::Path::new(".")), false);
        assert_eq!(tools.len(), 2);
        assert!(tools.iter().all(|t| t["function"]["name"] != "run_python"));
        let mut round = 0;
        let mut traces = Vec::new();
        let (reply, _, _) = chat_tool_loop("system", &[], "question", "max", None, false,
            &mut |s| traces.push(s.to_string()), &mut |body| {
                assert!(body.get("tools").is_none());
                round += 1;
                Ok(if round == 1 {
                    json!({"choices":[{"message":{"tool_calls":[call("print(42)")]}}]})
                } else {
                    assert!(body["messages"][3]["content"].as_str().unwrap().contains("Python is off"));
                    json!({"choices":[{"message":{"content":"answer"}}]})
                })
            }).unwrap();
        assert_eq!(reply.content, "answer");
        assert!(traces[0].contains("Python is off"));
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn non_linux_omits_python_tool_and_refuses_calls() {
        assert!(available_tools(None, true).is_empty());
        let mut round = 0;
        let mut traces = Vec::new();
        let (reply, _, _) = chat_tool_loop("system", &[], "question", "max", None, true,
            &mut |s| traces.push(s.to_string()), &mut |body| {
                assert!(body.get("tools").is_none());
                round += 1;
                Ok(if round == 1 {
                    json!({"choices":[{"message":{"tool_calls":[call("print(6*7)")]}}]})
                } else {
                    assert!(body["messages"][3]["content"].as_str().unwrap().contains("Linux only"));
                    json!({"choices":[{"message":{"content":"answer"}}]})
                })
            }).unwrap();
        assert_eq!(reply.content, "answer");
        assert!(traces[0].contains("Linux only"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn on_runs_and_returns_output_in_both_folder_modes() {
        for root in [None, Some(std::path::Path::new("."))] {
            let mut round = 0;
            let mut traces = Vec::new();
            let (reply, _, _) = chat_tool_loop("system", &[], "question", "max", root, true,
                &mut |s| traces.push(s.to_string()), &mut |body| {
                    assert!(body["tools"].as_array().unwrap().iter().any(|t| t["function"]["name"] == "run_python"));
                    round += 1;
                    Ok(if round == 1 {
                        json!({"choices":[{"message":{"tool_calls":[call("print(6*7)")]}}]})
                    } else {
                        assert!(body["messages"][3]["content"].as_str().unwrap().contains("Exit: success\n42"));
                        json!({"choices":[{"message":{"content":"42"}}]})
                    })
                }).unwrap();
            assert_eq!(reply.content, "42");
            assert!(traces[0].contains("print(6*7)") && traces[0].contains("42"));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn python_cap_counts_each_call_in_one_batch() {
        let mut round = 0;
        let mut traces = Vec::new();
        // Invalid arguments consume budget without running any programs.
        let bad = json!({"id":"p","function":{"name":"run_python","arguments":"{}"}});
        chat_tool_loop("system", &[], "question", "max", None, true,
            &mut |s| traces.push(s.to_string()), &mut |body| {
                round += 1;
                Ok(if round == 1 {
                    json!({"choices":[{"message":{"tool_calls":vec![bad.clone(); MAX_PYTHON_CALLS + 1]}}]})
                } else {
                    assert!(body.get("tools").is_none());
                    assert!(body["messages"][3 + MAX_PYTHON_CALLS]["content"].as_str().unwrap().contains("call limit"));
                    json!({"choices":[{"message":{"content":"answer"}}]})
                })
            }).unwrap();
        assert_eq!(traces.len(), MAX_PYTHON_CALLS + 1);
    }
}
