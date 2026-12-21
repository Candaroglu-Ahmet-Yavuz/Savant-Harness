//! Live SubQ Savant engine for the desktop app.
//!
//! Security rules (do not weaken):
//! - The API key lives only in the OS keyring (secret-tool). It is never
//!   written to a file, localStorage, a log, or stdout/stderr.
//! - The key is never placed in process arguments: curl receives the
//!   Authorization header on stdin (`-H @-`); the JSON body travels in a
//!   0600 temp file that is deleted immediately after the call.
//! - On screen the key appears only masked: `sk-proj…` + last 3 chars.

use serde::{Deserialize, Serialize};
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Instant;

const MODELS_URL: &str = "https://api.subq.ai/v1/models";
const CHAT_URL: &str = "https://api.subq.ai/v1/chat/completions";
const ENGINE_MODEL: &str = "subq-savant-1.4";
const MAX_TOKENS: u64 = 128_000;
const DECIDE_URL: &str = "https://api.subq.ai/v1/systemone";
/// The decision models the Zenith profiles may call.
const SNAP_MODELS: [&str; 3] = ["subq-snap-1.1", "subq-snap-1.2", "subq-snap-1.3"];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub connected: bool,
    pub masked: Option<String>,
}

#[derive(Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChatUsage {
    pub prompt: u64,
    pub completion: u64,
    pub cached: u64,
    pub reasoning: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatReply {
    pub text: String,
    pub usage: ChatUsage,
    pub ms: u64,
    /// What the model read from the open folder for this answer.
    pub files: Vec<String>,
    /// Each Python program it ran in the sandbox, with its output.
    pub runs: Vec<String>,
}

/// A tool request, assembled from the streamed pieces.
#[derive(Default, Debug)]
struct ToolCall {
    id: String,
    name: String,
    args: String,
}

/// Rounds of reading before the model has to answer.
const MAX_TOOL_ROUNDS: usize = 8;
/// Python programs one answer may run.
const MAX_PYTHON_CALLS: usize = 4;

/// The user's answer when the model asks to run a program.
pub enum Approval {
    Allow,
    /// Not allowed; the text is what the user wants the model to do instead (may be empty).
    Deny(String),
}

/// Run one `run_python` call: what the model gets back and what the user sees.
fn run_python_tool(call: &ToolCall, left: &mut usize) -> (String, String) {
    let args: serde_json::Value = serde_json::from_str(&call.args).unwrap_or_default();
    let code = args["code"].as_str();
    let output = match code {
        _ if *left == 0 => "ERROR: Python is off or the per-answer call limit is reached.".to_string(),
        None => "ERROR: code must be a string.".to_string(),
        Some(code) => {
            *left -= 1;
            match harness_core::verify::run_chat_python(code) {
                Ok(run) => format!("{}\n{}", if run.passed { "Exit: success" } else { "Exit: failed" }, run.output),
                Err(e) => format!("ERROR: {e}"),
            }
        }
    };
    let shown = format!("{}\n\n--- output ---\n{output}", code.unwrap_or("(missing code)"));
    (output, shown)
}

fn run_read_tool(root: &std::path::Path, call: &ToolCall) -> (String, String) {
    let args: serde_json::Value = serde_json::from_str(&call.args).unwrap_or_default();
    let path = args["path"].as_str().unwrap_or(".");
    harness_core::files::run_read_tool(root, &call.name, path, args["from_line"].as_u64().unwrap_or(1) as usize)
}

pub fn masked_key(key: &str) -> String {
    let tail: String = key.chars().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect();
    format!("sk-proj…{tail}")
}

// ------------------------------------------------------------ keyring

fn dbus_env(cmd: &mut Command) {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        let uid = std::env::var("UID").unwrap_or_else(|_| {
            Command::new("id")
                .arg("-u")
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_else(|_| "1000".into())
        });
        cmd.env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path=/run/user/{uid}/bus"));
    }
}

fn run_secret_tool(args: &[&str], stdin_data: Option<&str>) -> Result<std::process::Output, String> {
    let mut cmd = Command::new("secret-tool");
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    dbus_env(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|_| "Keyring tool (secret-tool) is unavailable.".to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        if let Some(data) = stdin_data {
            let _ = stdin.write_all(data.as_bytes());
        }
    }
    child
        .wait_with_output()
        .map_err(|_| "Keyring operation failed.".to_string())
}

pub fn lookup_key() -> Option<String> {
    let out = run_secret_tool(
        &["lookup", "service", "savant-harness", "account", "subq"],
        None,
    )
    .ok()?;
    if !out.status.success() {
        return None;
    }
    let key = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if key.is_empty() {
        None
    } else {
        Some(key)
    }
}

fn store_key(key: &str) -> Result<(), String> {
    let out = run_secret_tool(
        &[
            "store",
            "--label=Savant-Harness SubQ API key",
            "service",
            "savant-harness",
            "account",
            "subq",
        ],
        Some(key),
    )?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Could not save the key to the system keyring.".into())
    }
}

fn clear_key() -> Result<(), String> {
    let out = run_secret_tool(
        &["clear", "service", "savant-harness", "account", "subq"],
        None,
    )?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Could not remove the key from the system keyring.".into())
    }
}

pub fn status() -> EngineStatus {
    match lookup_key() {
        Some(key) => EngineStatus { connected: true, masked: Some(masked_key(&key)) },
        None => EngineStatus { connected: false, masked: None },
    }
}

// ------------------------------------------------------------ curl call

fn http_error_message(status: u16, _body: &str) -> String {
    match status {
        401 => "Invalid API key (401). Check the key and try again.".into(),
        429 => "Rate limit reached (429). Please wait and try again.".into(),
        402 => "Insufficient SubQ credits (402).".into(),
        403 => "This API key cannot use that model (403).".into(),
        0 => "Network error: cannot reach SubQ API. Check your connection.".into(),
        _ => format!("SubQ API error (HTTP {status})."),
    }
}

/// One HTTP call. The Authorization header goes to curl on stdin; the body
/// goes in a 0600 temp file. Temp files are deleted right after the call.
fn curl_call(key: &str, url: &str, body: Option<&str>) -> Result<(u16, String), String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir();
    let resp_path = dir.join(format!("savant-subq-resp-{}-{stamp}.json", std::process::id()));
    let body_path = dir.join(format!("savant-subq-body-{}-{stamp}.json", std::process::id()));

    let result = (|| {
        let mut args: Vec<String> = vec![
            "-sS".into(),
            "--max-time".into(),
            (if body.is_some() { "86400" } else { "120" }).into(),
            "-H".into(),
            "@-".into(),
            "-o".into(),
            resp_path.to_string_lossy().into_owned(),
            "-w".into(),
            "%{http_code}".into(),
        ];
        if let Some(text) = body {
            {
                let mut opts = std::fs::OpenOptions::new();
                opts.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    opts.mode(0o600);
                }
                let mut f = opts
                    .open(&body_path)
                    .map_err(|_| "Could not create a temp file for the request.".to_string())?;
                f.write_all(text.as_bytes())
                    .map_err(|_| "Could not write the request temp file.".to_string())?;
            }
            args.push("--data-binary".into());
            args.push(format!("@{}", body_path.display()));
            args.push("-X".into());
            args.push("POST".into());
        }
        args.push(url.into());

        let curl_bin = std::env::var("SUBQ_CURL_BIN").unwrap_or_else(|_| "curl".into());
        let mut child = Command::new(&curl_bin)
            .args(&args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| "Network error: cannot start curl.".to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            let header = format!(
                "Authorization: Bearer {key}\nContent-Type: application/json\nAccept: application/json\n"
            );
            stdin
                .write_all(header.as_bytes())
                .map_err(|_| "Network error: cannot write request headers.".to_string())?;
        }
        let out = child
            .wait_with_output()
            .map_err(|_| "Network error: request failed.".to_string())?;
        if !out.status.success() {
            return Err(http_error_message(0, ""));
        }
        let code: u16 = String::from_utf8_lossy(&out.stdout).trim().parse().unwrap_or(0);
        let resp = std::fs::read_to_string(&resp_path).unwrap_or_default();
        Ok((code, resp))
    })();

    let _ = std::fs::remove_file(&resp_path);
    if body.is_some() {
        let _ = std::fs::remove_file(&body_path);
    }
    let (code, resp) = result?;
    if (200..300).contains(&code) {
        Ok((code, resp))
    } else {
        Err(http_error_message(code, &resp))
    }
}

// ------------------------------------------------------------ JSON helpers

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Parse a JSON string starting at the opening quote; returns the value.
fn parse_json_string(bytes: &[u8], start: usize) -> Option<String> {
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut out: Vec<u8> = Vec::new();
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'"' => return String::from_utf8(out).ok(),
            b'\\' => {
                i += 1;
                match *bytes.get(i)? {
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    b'/' => out.push(b'/'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(bytes.get(i + 1..i + 5)?).ok()?;
                        let mut cp = u32::from_str_radix(hex, 16).ok()?;
                        i += 4;
                        if (0xD800..0xDC00).contains(&cp)
                            && bytes.get(i + 1) == Some(&b'\\')
                            && bytes.get(i + 2) == Some(&b'u')
                        {
                            let hex2 = std::str::from_utf8(bytes.get(i + 3..i + 7)?).ok()?;
                            if let Ok(lo) = u32::from_str_radix(hex2, 16) {
                                if (0xDC00..0xE000).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                    i += 6;
                                }
                            }
                        }
                        let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    }
                    _ => return None,
                }
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    None
}

fn extract_content(body: &str) -> Option<String> {
    let bytes = body.as_bytes();
    let msg_pos = body.find("\"message\"")?;
    let content_rel = body[msg_pos..].find("\"content\"")?;
    let colon = msg_pos + content_rel + "\"content\"".len();
    let rest = &body[colon..];
    let quote_rel = rest.find('"')?;
    parse_json_string(bytes, colon + quote_rel)
}

fn extract_number(body: &str, key: &str) -> u64 {
    let needle = format!("\"{key}\"");
    if let Some(pos) = body.find(&needle) {
        let rest = &body[pos + needle.len()..];
        if let Some(colon) = rest.find(':') {
            let digits: String = rest[colon + 1..]
                .chars()
                .skip_while(|c| c.is_whitespace())
                .take_while(|c| c.is_ascii_digit())
                .collect();
            return digits.parse().unwrap_or(0);
        }
    }
    0
}

// ------------------------------------------------------------ commands

pub fn engine_status() -> EngineStatus {
    status()
}

pub fn connect_key(key: String) -> Result<EngineStatus, String> {
    let key = key.trim().to_string();
    if key.is_empty() {
        return Err("Enter an API key first.".into());
    }
    if key.chars().any(|c| c.is_control()) {
        return Err("The key contains invalid characters.".into());
    }
    // Validate against /v1/models before saving anything.
    curl_call(&key, MODELS_URL, None)?;
    store_key(&key)?;
    Ok(EngineStatus { connected: true, masked: Some(masked_key(&key)) })
}

pub fn disconnect_key() -> Result<EngineStatus, String> {
    clear_key()?;
    Ok(EngineStatus { connected: false, masked: None })
}

/// One Decisions API call. `payload` is the JSON object `{"state":..,"questions":..}`
/// built by the app; the model is checked here and nothing is stored by SubQ.
pub fn decide(model: &str, payload: &str) -> Result<String, String> {
    if !SNAP_MODELS.contains(&model) {
        return Err(format!("Unknown decision model: {model}"));
    }
    let rest = payload
        .trim()
        .strip_prefix('{')
        .ok_or_else(|| "The decision request is not a JSON object.".to_string())?;
    let key = lookup_key().ok_or_else(|| "Engine not connected. Add your API key first.".to_string())?;
    let body = format!("{{\"model\":\"{model}\",\"store\":false,{rest}");
    let (_, resp) = curl_call(&key, DECIDE_URL, Some(&body))?;
    Ok(resp)
}

/// Reads the server-sent events of a streamed reply. Returns the text, the last
/// usage block, any other output (an error body) and the HTTP status.
fn read_events(
    reader: impl std::io::BufRead,
    on_delta: &mut dyn FnMut(&str),
    calls: &mut Vec<ToolCall>,
) -> (String, ChatUsage, String, u16) {
    let (mut text, mut other, mut status) = (String::new(), String::new(), 0);
    let mut usage = ChatUsage { prompt: 0, completion: 0, cached: 0, reasoning: 0 };
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if let Some(code) = line.strip_prefix("__HTTP__") {
            status = code.trim().parse().unwrap_or(0);
        } else if let Some(data) = line.strip_prefix("data:") {
            let Ok(event) = serde_json::from_str::<serde_json::Value>(data.trim()) else { continue };
            let u = &event["usage"];
            if u.is_object() {
                let n = |v: &serde_json::Value| v.as_u64().unwrap_or(0);
                usage = ChatUsage {
                    prompt: n(&u["prompt_tokens"]),
                    completion: n(&u["completion_tokens"]),
                    cached: n(&u["prompt_tokens_details"]["cached_tokens"]),
                    reasoning: n(&u["completion_tokens_details"]["reasoning_tokens"]),
                };
            }
            for part in event["choices"][0]["delta"]["tool_calls"].as_array().into_iter().flatten() {
                let index = part["index"].as_u64().unwrap_or(0) as usize;
                if index >= 16 {
                    continue;
                }
                if calls.len() <= index {
                    calls.resize_with(index + 1, ToolCall::default);
                }
                let add = |to: &mut String, v: &serde_json::Value| to.push_str(v.as_str().unwrap_or(""));
                add(&mut calls[index].id, &part["id"]);
                add(&mut calls[index].name, &part["function"]["name"]);
                add(&mut calls[index].args, &part["function"]["arguments"]);
            }
            if event["choices"][0]["finish_reason"] == "length" {
                let note = "\n\n[Cut off: the reply reached the length limit.]";
                text.push_str(note);
                on_delta(note);
            }
            if let Some(piece) = event["choices"][0]["delta"]["content"].as_str() {
                if !piece.is_empty() {
                    text.push_str(piece);
                    on_delta(piece);
                }
            }
        } else if !line.is_empty() && other.len() < 4096 {
            other.push_str(&line);
        }
    }
    (text, usage, other, status)
}

/// One streamed request. The body goes through a private temp file and the key
/// through stdin.
fn stream_once(
    key: &str,
    body: &str,
    on_delta: &mut dyn FnMut(&str),
) -> Result<(String, ChatUsage, Vec<ToolCall>), String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("savant-subq-stream-{}-{stamp}.json", std::process::id()));
    {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        opts.open(&path)
            .and_then(|mut f| f.write_all(body.as_bytes()))
            .map_err(|_| "Could not write the request temp file.".to_string())?;
    }

    let mut calls = Vec::new();
    let result = (|| {
        let curl_bin = std::env::var("SUBQ_CURL_BIN").unwrap_or_else(|_| "curl".into());
        let mut child = Command::new(&curl_bin)
            .args(["-sS", "-N", "--max-time", "86400", "-w", "\n__HTTP__%{http_code}", "-H", "@-", "-X", "POST", "--data-binary"])
            .arg(format!("@{}", path.display()))
            .arg(CHAT_URL)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Network error: cannot start curl.".to_string())?;
        if let Some(mut stdin) = child.stdin.take() {
            let header = format!("Authorization: Bearer {key}\nContent-Type: application/json\n");
            stdin
                .write_all(header.as_bytes())
                .map_err(|_| "Network error: cannot write request headers.".to_string())?;
        }
        let stdout = child.stdout.take().ok_or_else(|| "curl gave no output.".to_string())?;
        let reply = read_events(std::io::BufReader::new(stdout), on_delta, &mut calls);
        let done = child.wait().map_err(|_| "Network error: request failed.".to_string())?;
        Ok::<_, String>((reply, done.success()))
    })();
    let _ = std::fs::remove_file(&path);

    let ((text, usage, other, status), ok) = result?;
    if status != 0 && status != 200 {
        return Err(http_error_message(status, &other));
    }
    if !ok || status != 200 || (text.is_empty() && calls.is_empty()) {
        return Err("Network error: the reply was cut off.".to_string());
    }
    Ok((text, usage, calls))
}

/// Like `send_chat`, but each piece of the answer is handed to `on_delta` as it
/// arrives. With an open folder the model may list and read it before answering.
pub fn send_chat_stream(
    effort_api: &str,
    system: &str,
    messages: &[ChatMessage],
    max_tokens: u64,
    folder: Option<&std::path::Path>,
    python: bool,
    approve: &mut dyn FnMut(&str) -> Approval,
    on_delta: &mut dyn FnMut(&str),
) -> Result<ChatReply, String> {
    let max_tokens = if max_tokens == 0 { MAX_TOKENS } else { max_tokens.min(MAX_TOKENS) };
    let key = lookup_key().ok_or_else(|| "Engine not connected. Add your API key first.".to_string())?;
    let reasoning = match effort_api {
        "low" | "high" | "max" => effort_api,
        _ => "high",
    };
    let mut turns = Vec::new();
    let rule = if python { harness_core::verify::PYTHON_RULE } else { "" };
    let system = [system.trim(), rule].iter().filter(|part| !part.is_empty()).copied().collect::<Vec<_>>().join("\n\n");
    if !system.is_empty() {
        turns.push(serde_json::json!({"role": "system", "content": system}));
    }
    turns.extend(messages.iter().map(|m| {
        let role = wire_role(&m.role);
        serde_json::json!({"role": role, "content": m.content})
    }));
    let mut read_tools: Vec<serde_json::Value> = Vec::new();
    if folder.is_some() {
        read_tools = serde_json::from_str(harness_core::files::READ_TOOLS).map_err(|_| "Could not prepare the file tools.".to_string())?;
    }
    let mut python_left = if python { MAX_PYTHON_CALLS } else { 0 };
    let mut runs = Vec::new();

    let started = Instant::now();
    let mut total = ChatUsage::default();
    let (mut answer, mut files) = (String::new(), Vec::new());
    for round in 0..=MAX_TOOL_ROUNDS {
        let mut body = serde_json::json!({
            "model": ENGINE_MODEL, "reasoning_effort": reasoning, "max_tokens": max_tokens,
            "messages": turns, "stream": true, "stream_options": {"include_usage": true},
        });
        // The last round has no tools, so it must answer.
        let mut tools = read_tools.clone();
        if python_left > 0 {
            tools.push(harness_core::verify::chat_python_tool());
        }
        if round < MAX_TOOL_ROUNDS && !tools.is_empty() {
            body["tools"] = serde_json::Value::Array(tools);
        }
        // What was said before reading and after it stays in separate paragraphs.
        let mut gap = !answer.is_empty();
        let (text, usage, calls) = stream_once(&key, &body.to_string(), &mut |piece| {
            if std::mem::take(&mut gap) {
                on_delta("\n\n");
            }
            on_delta(piece);
        })?;
        total.prompt += usage.prompt;
        total.completion += usage.completion;
        total.cached += usage.cached;
        total.reasoning += usage.reasoning;
        if !answer.is_empty() && !text.is_empty() {
            answer.push_str("\n\n");
        }
        answer.push_str(&text);
        if calls.is_empty() || round == MAX_TOOL_ROUNDS || (folder.is_none() && !python) {
            break;
        }
        turns.push(serde_json::json!({
            "role": "assistant",
            "content": text,
            "tool_calls": calls.iter().map(|c| serde_json::json!({
                "id": c.id, "type": "function", "function": {"name": c.name, "arguments": c.args},
            })).collect::<Vec<_>>(),
        }));
        for call in &calls {
            let output = if call.name == "run_python" {
                let code = serde_json::from_str::<serde_json::Value>(&call.args).ok().and_then(|a| a["code"].as_str().map(String::from));
                match code.as_deref().filter(|_| python_left > 0).map(|c| approve(c)) {
                    Some(Approval::Deny(note)) => {
                        let note = note.trim();
                        let output = if note.is_empty() {
                            "The user did not allow this program to run. Do not run it; continue without it or ask what they prefer.".to_string()
                        } else {
                            format!("The user did not allow this program to run. Their instruction instead: {note}")
                        };
                        runs.push(format!("{}\n\n--- not run: the user said no ---\n{note}", code.unwrap_or_default()));
                        output
                    }
                    _ => {
                        let (output, shown) = run_python_tool(call, &mut python_left);
                        runs.push(shown);
                        output
                    }
                }
            } else if let Some(root) = folder {
                let (label, output) = run_read_tool(root, call);
                files.push(label);
                output
            } else {
                "ERROR: No folder is open.".to_string()
            };
            turns.push(serde_json::json!({"role": "tool", "tool_call_id": call.id, "content": output}));
        }
    }
    if answer.is_empty() {
        return Err("The engine used tools but gave no answer. Ask again.".to_string());
    }
    Ok(ChatReply { text: answer, usage: total, ms: started.elapsed().as_millis() as u64, files, runs })
}

pub fn send_chat(
    effort_api: &str,
    system: &str,
    messages: &[ChatMessage],
    max_tokens: u64,
) -> Result<ChatReply, String> {
    let max_tokens = if max_tokens == 0 { MAX_TOKENS } else { max_tokens.min(MAX_TOKENS) };
    let key = lookup_key().ok_or_else(|| "Engine not connected. Add your API key first.".to_string())?;
    let reasoning = match effort_api {
        "low" | "high" | "max" => effort_api,
        _ => "high",
    };
    let mut parts: Vec<String> = Vec::new();
    if !system.trim().is_empty() {
        parts.push(format!(
            "{{\"role\":\"system\",\"content\":\"{}\"}}",
            json_escape(system)
        ));
    }
    for m in messages {
        let role = wire_role(&m.role);
        parts.push(format!(
            "{{\"role\":\"{role}\",\"content\":\"{}\"}}",
            json_escape(&m.content)
        ));
    }
    let body = format!(
        "{{\"model\":\"{ENGINE_MODEL}\",\"reasoning_effort\":\"{reasoning}\",\"max_tokens\":{max_tokens},\"messages\":[{}]}}",
        parts.join(",")
    );
    let started = Instant::now();
    let (_, resp) = curl_call(&key, CHAT_URL, Some(&body))?;
    let ms = started.elapsed().as_millis() as u64;
    let text = extract_content(&resp)
        .ok_or_else(|| "The engine reply could not be read.".to_string())?;
    Ok(ChatReply {
        text,
        usage: ChatUsage {
            prompt: extract_number(&resp, "prompt_tokens"),
            completion: extract_number(&resp, "completion_tokens"),
            cached: extract_number(&resp, "cached_tokens"),
            reasoning: extract_number(&resp, "reasoning_tokens"),
        },
        ms,
        files: Vec::new(),
        runs: Vec::new(),
    })
}

/// Write code for `task`, run it in the sandbox and fix it until the checks
/// pass (Python). The text says whether it was verified.
pub fn verify(effort_api: &str, system: &str, task: &str) -> Result<ChatReply, String> {
    let started = Instant::now();
    let mut total = ChatUsage::default();
    let outcome = harness_core::verify::solve(task, 3, &mut |turns| {
        let messages: Vec<ChatMessage> = turns.iter().map(|(role, content)| ChatMessage { role: (*role).to_string(), content: content.clone() }).collect();
        let reply = send_chat_stream(effort_api, system, &messages, 0, None, false, &mut |_| Approval::Allow, &mut |_| {})?;
        total.prompt += reply.usage.prompt;
        total.completion += reply.usage.completion;
        total.cached += reply.usage.cached;
        total.reasoning += reply.usage.reasoning;
        Ok(reply.text)
    })?;
    Ok(ChatReply { text: harness_core::verify::describe(&outcome), usage: total, ms: started.elapsed().as_millis() as u64, files: Vec::new(), runs: Vec::new() })
}

/// Unknown roles are sent as the user's; a system turn must stay one.
fn wire_role(role: &str) -> &'static str {
    match role {
        "assistant" => "assistant",
        "system" => "system",
        _ => "user",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_system_turn_stays_a_system_turn() {
        assert_eq!(super::wire_role("system"), "system");
        assert_eq!(super::wire_role("assistant"), "assistant");
        assert_eq!(super::wire_role("tool"), "user");
    }

    use super::*;

    #[test]
    fn masks_key() {
        assert_eq!(masked_key("sk-proj-abcdefXYZ"), "sk-proj…XYZ");
        assert_eq!(masked_key("ab"), "sk-proj…ab");
    }

    #[test]
    fn extracts_content_and_usage() {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"Hi \"there\"\nline ş"}}],"usage":{"prompt_tokens":12,"completion_tokens":5,"prompt_tokens_details":{"cached_tokens":3},"completion_tokens_details":{"reasoning_tokens":2}}}"#;
        assert_eq!(extract_content(body).as_deref(), Some("Hi \"there\"\nline ş"));
        assert_eq!(extract_number(body, "prompt_tokens"), 12);
        assert_eq!(extract_number(body, "cached_tokens"), 3);
        assert_eq!(extract_number(body, "reasoning_tokens"), 2);
    }

    #[test]
    fn reads_streamed_pieces() {
        let feed = "data: {\"choices\":[{\"delta\":{\"content\":\"Mer\"}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"content\":\"haba\"}}]}\n\n\
data: {\"choices\":[],\"usage\":{\"prompt_tokens\":7}}\n\ndata: [DONE]\n\n__HTTP__200";
        let mut seen = Vec::new();
        let (text, usage, _, status) = read_events(feed.as_bytes(), &mut |p| seen.push(p.to_string()), &mut Vec::new());
        assert_eq!(seen, ["Mer", "haba"]);
        assert_eq!((text.as_str(), usage.prompt, status), ("Merhaba", 7, 200));
    }

    #[test]
    fn joins_a_tool_request_sent_in_pieces() {
        let feed = "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\"function\":{\"name\":\"read_file\",\"arguments\":\"{\\\"path\\\":\"}}]}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"a.txt\\\"}\"}}]}}]}\n\ndata: [DONE]\n\n__HTTP__200";
        let mut calls = Vec::new();
        read_events(feed.as_bytes(), &mut |_| {}, &mut calls);
        assert_eq!(calls.len(), 1);
        assert_eq!((calls[0].id.as_str(), calls[0].name.as_str()), ("c1", "read_file"));
        assert_eq!(calls[0].args, "{\"path\":\"a.txt\"}");

        let dir = std::env::temp_dir().join(format!("savant-tool-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "hello").unwrap();
        assert_eq!(super::run_read_tool(&dir, &calls[0]), ("read a.txt".into(), "hello".into()));
        calls[0].name = "write_file".into();
        assert!(super::run_read_tool(&dir, &calls[0]).1.starts_with("ERROR"));
    }

    /// Real engine, real key: `cargo test --offline live_ -- --ignored`.
    #[test]
    #[ignore]
    fn live_reads_the_open_folder() {
        let dir = std::env::temp_dir().join(format!("savant-live-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("notes")).unwrap();
        std::fs::write(dir.join("notes/plan.txt"), "The code word is KEHRIBAR-42.").unwrap();
        let ask = [super::ChatMessage { role: "user".into(), content: "Look through the folder and tell me the code word written in it.".into() }];
        let reply = super::send_chat_stream("low", "You can read the open folder with list_dir and read_file.", &ask, 0, Some(&dir), false, &mut |_| super::Approval::Allow, &mut |_| {}).unwrap();
        println!("files: {:?}\nanswer: {}", reply.files, reply.text);
        assert!(reply.files.iter().any(|f| f.contains("plan.txt")), "{:?}", reply.files);
        assert!(reply.text.contains("KEHRIBAR-42"), "{}", reply.text);
    }

    /// The Check button's path against the real engine.
    #[test]
    #[ignore]
    fn live_check_runs_the_code() {
        let task = "Write slug(text): lowercase it, turn every run of characters other than a-z and 0-9 into one '-', and strip '-' from both ends.";
        let reply = super::verify("low", "You write Python.", task).unwrap();
        println!("{}", reply.text);
        assert!(reply.text.contains("def slug") && reply.text.contains("Checked:"), "{}", reply.text);
    }

    #[test]
    fn maps_http_errors() {
        assert!(http_error_message(401, "").contains("Invalid API key"));
        assert!(http_error_message(429, "").contains("Rate limit"));
        assert!(http_error_message(0, "").contains("Network error"));
    }

    #[test]
    fn escapes_json() {
        assert_eq!(json_escape("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    }
}

#[cfg(test)]
mod python_tool {
    use super::*;

    #[test]
    fn runs_the_program_shows_it_and_stops_at_the_limit() {
        let call = ToolCall { id: "p".into(), name: "run_python".into(), args: r#"{"code":"print(6*7)"}"#.into() };
        let mut left = 1;
        let (output, shown) = run_python_tool(&call, &mut left);
        assert!(output.starts_with("Exit: success") && output.contains("42"), "{output}");
        assert!(shown.contains("print(6*7)") && shown.contains("42"));
        assert!(run_python_tool(&call, &mut left).0.contains("limit"));
    }
}
