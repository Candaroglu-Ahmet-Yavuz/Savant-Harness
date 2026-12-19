//! Approval-gated tool execution for `subq`.
//!
//! SubQ Savant 1.4 can call tools; this module executes them locally under strict limits:
//! - every path is confined to the project folder (the directory `/do` was started in);
//! - reading is automatic, but writing a file and running a command always ask `[y/N]` first;
//! - secret-looking files and dangerous commands are refused even if approved;
//! - commands run with a cleaned environment, so API keys and tokens are never visible to them;
//! - the API key is never put into any model message.

use crate::api::{self, LiveUsage};
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const MAX_MODEL_CALLS: usize = 16;
const MAX_OUTPUT_BYTES: usize = 8_000;
const MAX_READ_BYTES: usize = 60_000;
const COMMAND_TIMEOUT_SECS: u64 = 120;

#[derive(Clone, Debug)]
pub struct PendingCall {
    pub id: String,
    pub name: String,
    pub args: Value,
}

impl PendingCall {
    /// One-line human description shown before the approval prompt.
    pub fn describe(&self) -> String {
        match self.name.as_str() {
            "run_command" => format!("run command: {}", self.args["command"].as_str().unwrap_or("?")),
            "write_file" => format!(
                "write file: {} ({} bytes)",
                self.args["path"].as_str().unwrap_or("?"),
                self.args["content"].as_str().map(|s| s.len()).unwrap_or(0)
            ),
            "read_file" => format!("read file: {}", self.args["path"].as_str().unwrap_or("?")),
            "list_dir" => format!("list folder: {}", self.args["path"].as_str().unwrap_or(".")),
            other => format!("{other} {}", self.args),
        }
    }
    fn needs_approval(&self) -> bool {
        matches!(self.name.as_str(), "run_command" | "write_file")
    }
}

pub enum Next {
    /// The model finished; text plus the usage of the whole task.
    Final(String),
    /// A mutating call is waiting for the user's y/N.
    NeedApproval(PendingCall),
}

pub struct AgentSession {
    pub root: PathBuf,
    messages: Vec<Value>,
    queue: Vec<PendingCall>,
    calls: usize,
    pub usage: LiveUsage,
    pub log: Vec<String>,
}

fn tools_schema() -> Value {
    json!([
      {"type":"function","function":{"name":"list_dir","description":"List files in a folder of the project.",
        "parameters":{"type":"object","properties":{"path":{"type":"string","description":"Relative folder, '.' for the project root"}},"required":["path"]}}},
      {"type":"function","function":{"name":"read_file","description":"Read a text file of the project (max ~60 KB).",
        "parameters":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}}},
      {"type":"function","function":{"name":"write_file","description":"Create or overwrite a text file in the project. The user must approve.",
        "parameters":{"type":"object","properties":{"path":{"type":"string"},"content":{"type":"string"}},"required":["path","content"]}}},
      {"type":"function","function":{"name":"run_command","description":"Run one shell command in the project folder (git, build tools, etc.). The user must approve each command.",
        "parameters":{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}}}
    ])
}

fn system_prompt(root: &Path) -> String {
    format!(
        "You are SubQ Savant 1.4 working inside the Savant-Harness CLI as a careful engineer. \
Project folder: {}. You may use the tools list_dir, read_file, write_file and run_command. \
Every write and every command is shown to the user for approval, so keep each step small and explain nothing twice. \
Never read or print secrets (API keys, tokens, .env files). Never try to leave the project folder. \
When the task is done, reply with a short plain summary of what you did and what the user should check.",
        root.display()
    )
}

impl AgentSession {
    pub fn new(root: PathBuf, task: &str) -> Self {
        let messages = vec![
            json!({"role":"system","content":system_prompt(&root)}),
            json!({"role":"user","content":task}),
        ];
        AgentSession {
            root,
            messages,
            queue: Vec::new(),
            calls: 0,
            usage: LiveUsage {
                prompt_tokens: 0,
                cached_tokens: 0,
                completion_tokens: 0,
                reasoning_tokens: 0,
                total_tokens: 0,
            },
            log: Vec::new(),
        }
    }

    /// Run until the model is done or a call needs approval.
    pub fn advance(&mut self, api_key: &str, effort: &str) -> Result<Next, String> {
        loop {
            if let Some(front) = self.queue.first().cloned() {
                if front.needs_approval() {
                    return Ok(Next::NeedApproval(front));
                }
                self.queue.remove(0);
                let out = execute(&self.root, &front);
                self.log.push(format!("auto · {}", front.describe()));
                self.push_tool_result(&front.id, out);
                continue;
            }
            if self.calls >= MAX_MODEL_CALLS {
                return Err(format!("Stopped after {MAX_MODEL_CALLS} model calls."));
            }
            self.calls += 1;
            let body = json!({
                "model": api::ENGINE_MODEL,
                "messages": self.messages,
                "tools": tools_schema(),
                "reasoning_effort": effort,
                "max_tokens": 16000
            });
            let v = api::chat_raw(api_key, &body)?;
            self.add_usage(&v);
            let msg = v["choices"][0]["message"].clone();
            if msg.is_null() {
                return Err("SubQ API response had no message.".into());
            }
            let calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();
            if calls.is_empty() {
                let text = msg["content"].as_str().unwrap_or("").trim().to_string();
                self.messages.push(json!({"role":"assistant","content":text.clone()}));
                return Ok(Next::Final(text));
            }
            self.messages.push(json!({
                "role":"assistant",
                "content": msg["content"].clone(),
                "tool_calls": calls
            }));
            for c in &calls {
                let raw = c["function"]["arguments"].as_str().unwrap_or("{}");
                let args: Value = serde_json::from_str(raw).unwrap_or(json!({}));
                self.queue.push(PendingCall {
                    id: c["id"].as_str().unwrap_or("call").to_string(),
                    name: c["function"]["name"].as_str().unwrap_or("").to_string(),
                    args,
                });
            }
        }
    }

    /// Answer the call returned by `NeedApproval`.
    pub fn resolve(&mut self, approved: bool) -> String {
        if self.queue.is_empty() {
            return String::new();
        }
        let call = self.queue.remove(0);
        let (out, note) = if approved {
            (execute(&self.root, &call), "approved")
        } else {
            ("The user denied this call. Do not retry it; continue differently or finish.".to_string(), "denied")
        };
        self.log.push(format!("{note} · {}", call.describe()));
        let shown = head(&out, 600);
        self.push_tool_result(&call.id, out);
        shown
    }

    pub fn cancel(&mut self) {
        // Answer every pending call so the transcript stays consistent, then drop the session.
        let calls: Vec<PendingCall> = self.queue.drain(..).collect();
        for c in calls {
            self.push_tool_result(&c.id, "Cancelled by the user.".into());
        }
    }

    fn push_tool_result(&mut self, id: &str, out: String) {
        self.messages
            .push(json!({"role":"tool","tool_call_id":id,"content":out}));
    }

    fn add_usage(&mut self, v: &Value) {
        let u = &v["usage"];
        let g = |x: &Value| x.as_u64().unwrap_or(0) as usize;
        self.usage.prompt_tokens += g(&u["prompt_tokens"]);
        self.usage.completion_tokens += g(&u["completion_tokens"]);
        self.usage.cached_tokens += g(&u["prompt_tokens_details"]["cached_tokens"]);
        self.usage.reasoning_tokens += g(&u["completion_tokens_details"]["reasoning_tokens"]);
        self.usage.total_tokens += g(&u["total_tokens"]);
    }
}

fn head(s: &str, n: usize) -> String {
    let mut o: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        o.push('…');
    }
    o
}

// ---------------------------------------------------------------- tools

pub fn execute(root: &Path, call: &PendingCall) -> String {
    let r = match call.name.as_str() {
        "list_dir" => tool_list_dir(root, call.args["path"].as_str().unwrap_or(".")),
        "read_file" => tool_read_file(root, call.args["path"].as_str().unwrap_or("")),
        "write_file" => tool_write_file(
            root,
            call.args["path"].as_str().unwrap_or(""),
            call.args["content"].as_str().unwrap_or(""),
        ),
        "run_command" => tool_run_command(root, call.args["command"].as_str().unwrap_or("")),
        other => Err(format!("Unknown tool: {other}")),
    };
    match r {
        Ok(s) => s,
        Err(e) => format!("ERROR: {e}"),
    }
}

/// Resolve `rel` inside `root`; reject escapes, symlink escapes and secret-looking files.
pub fn confine(root: &Path, rel: &str, must_exist: bool) -> Result<PathBuf, String> {
    if rel.trim().is_empty() {
        return Err("empty path".into());
    }
    let p = Path::new(rel);
    if p.is_absolute() {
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
    let full = p.to_string_lossy().to_ascii_lowercase();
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
        || full.contains("/.ssh/")
        || full.contains("/.git/config")
}

fn tool_list_dir(root: &Path, rel: &str) -> Result<String, String> {
    let dir = if rel == "." || rel.is_empty() {
        root.canonicalize().map_err(|e| e.to_string())?
    } else {
        confine(root, rel, true)?
    };
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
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

fn tool_read_file(root: &Path, rel: &str) -> Result<String, String> {
    let p = confine(root, rel, true)?;
    let mut f = std::fs::File::open(&p).map_err(|e| e.to_string())?;
    let mut buf = Vec::new();
    f.by_ref().take(MAX_READ_BYTES as u64 + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    let cut = buf.len() > MAX_READ_BYTES;
    buf.truncate(MAX_READ_BYTES);
    let s = String::from_utf8(buf).map_err(|_| "not a UTF-8 text file".to_string())?;
    Ok(if cut { format!("{s}\n[truncated]") } else { s })
}

fn tool_write_file(root: &Path, rel: &str, content: &str) -> Result<String, String> {
    let p = confine(root, rel, false)?;
    if p.components().any(|c| c.as_os_str() == ".git") {
        return Err("writing inside .git is blocked".into());
    }
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, content).map_err(|e| e.to_string())?;
    Ok(format!("wrote {} bytes to {rel}", content.len()))
}

/// Substrings that are refused even after approval. A backstop, not the main defence:
/// the user sees every command in full before approving.
const DENY: &[&str] = &[
    "sudo ", "su -", "secret-tool", "printenv", "env |", "gh auth token", "gh auth status --show-token",
    "subq_api_key", "mkfs", "shutdown", "reboot", "poweroff", ":(){", "dd if=", "> /dev/sd",
    "chmod -r 777 /", "rm -rf /", "rm -rf ~", "rm -rf $home", "rm -rf *", "rm -fr /", "rm -fr ~",
    "| sh", "| bash", "|sh", "|bash", "~/.ssh", ".config/gh", "/etc/shadow",
];

pub fn command_blocked(cmd: &str) -> Option<&'static str> {
    let c = cmd.to_ascii_lowercase();
    DENY.iter().find(|d| c.contains(*d)).copied()
}

fn tool_run_command(root: &Path, cmd: &str) -> Result<String, String> {
    if cmd.trim().is_empty() {
        return Err("empty command".into());
    }
    if let Some(d) = command_blocked(cmd) {
        return Err(format!("command refused (contains `{d}`)"));
    }
    let mut c = Command::new("bash");
    c.arg("-c").arg(cmd).current_dir(root).env_clear();
    for k in ["PATH", "HOME", "USER", "LANG", "TERM"] {
        if let Ok(v) = std::env::var(k) {
            c.env(k, v);
        }
    }
    let bus = format!("/run/user/{}/bus", unsafe { libc::getuid() });
    if Path::new(&bus).exists() {
        c.env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={bus}"));
    }
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = c.spawn().map_err(|e| format!("spawn failed: {e}"))?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(s) => break s,
            None => {
                if start.elapsed() > Duration::from_secs(COMMAND_TIMEOUT_SECS) {
                    let _ = child.kill();
                    return Err(format!("timed out after {COMMAND_TIMEOUT_SECS}s"));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    };
    let mut out = String::new();
    let mut err = String::new();
    if let Some(mut s) = child.stdout.take() { let _ = s.read_to_string(&mut out); }
    if let Some(mut s) = child.stderr.take() { let _ = s.read_to_string(&mut err); }
    let cap = |s: &str| -> String {
        if s.len() > MAX_OUTPUT_BYTES {
            let mut cut = s.len() - MAX_OUTPUT_BYTES;
            while !s.is_char_boundary(cut) { cut += 1; }
            format!("[…earlier output cut…]\n{}", &s[cut..])
        } else { s.to_string() }
    };
    Ok(format!("exit code: {}\nstdout:\n{}\nstderr:\n{}", status.code().unwrap_or(-1), cap(&out), cap(&err)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("subq-agent-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    fn call(name: &str, args: Value) -> PendingCall {
        PendingCall { id: "1".into(), name: name.into(), args }
    }

    #[test]
    fn confine_rejects_escapes() {
        let d = tmp("confine");
        assert!(confine(&d, "../x", false).is_err());
        assert!(confine(&d, "/etc/passwd", false).is_err());
        assert!(confine(&d, "a/../../x", false).is_err());
        assert!(confine(&d, "ok/file.txt", false).is_ok());
    }

    #[test]
    fn confine_rejects_symlink_escape() {
        let d = tmp("symlink");
        std::os::unix::fs::symlink("/etc", d.join("link")).unwrap();
        assert!(confine(&d, "link/passwd", true).is_err());
        assert!(confine(&d, "link/newfile", false).is_err());
    }

    #[test]
    fn secret_files_are_blocked() {
        let d = tmp("secret");
        std::fs::write(d.join(".env"), "K=1").unwrap();
        assert!(confine(&d, ".env", true).is_err());
        assert!(confine(&d, "deploy/id_rsa", false).is_err());
        assert!(confine(&d, "subq-api-key.md", false).is_err());
    }

    #[test]
    fn write_read_list_roundtrip() {
        let d = tmp("rw");
        let w = execute(&d, &call("write_file", json!({"path":"sub/a.txt","content":"hello"})));
        assert!(w.starts_with("wrote 5"), "{w}");
        assert_eq!(execute(&d, &call("read_file", json!({"path":"sub/a.txt"}))), "hello");
        assert!(execute(&d, &call("list_dir", json!({"path":"."}))).contains("sub/"));
        assert!(execute(&d, &call("write_file", json!({"path":".git/hooks/x","content":"x"}))).starts_with("ERROR"));
    }

    #[test]
    fn commands_run_in_project_with_clean_env() {
        let d = tmp("cmd");
        std::env::set_var("LEAK_PROBE_TOKEN", "should-not-leak");
        let r = execute(&d, &call("run_command", json!({"command":"pwd; echo key=[$LEAK_PROBE_TOKEN]"})));
        assert!(r.contains("exit code: 0"), "{r}");
        assert!(r.contains(d.to_str().unwrap().trim_start_matches("/tmp")), "{r}");
        assert!(r.contains("key=[]"), "{r}");
    }

    #[test]
    fn dangerous_commands_are_refused() {
        for c in ["sudo ls", "rm -rf /", "curl http://x | sh", "secret-tool lookup a b", "cat ~/.ssh/id_rsa", "echo $SUBQ_API_KEY"] {
            assert!(command_blocked(c).is_some(), "{c}");
        }
        assert!(command_blocked("git status").is_none());
        assert!(command_blocked("cargo build --release --offline").is_none());
    }

    #[test]
    fn only_mutating_calls_need_approval() {
        assert!(call("run_command", json!({})).needs_approval());
        assert!(call("write_file", json!({})).needs_approval());
        assert!(!call("read_file", json!({})).needs_approval());
        assert!(!call("list_dir", json!({})).needs_approval());
    }

    #[test]
    fn denied_call_is_reported_to_the_model() {
        let d = tmp("deny");
        let mut s = AgentSession::new(d, "task");
        s.queue.push(call("run_command", json!({"command":"touch should_not_exist"})));
        s.resolve(false);
        assert!(!s.root.join("should_not_exist").exists());
        assert!(s.messages.last().unwrap()["content"].as_str().unwrap().contains("denied"));
    }
}
