//! Live SubQ Savant engine shared by the subq CLI and the Savant-Harness desktop app.
//!
//! Key lookup order (the key value is never printed or logged):
//!   1. SUBQ_SAVANT_API_KEY environment variable
//!   2. ~/.config/savant-harness/api-key (raw key)
//!   3. ~/Desktop/bot-mem/Decision/SubQ/anahtar.env (SUBQ_SAVANT_API_KEY=...)
//!
//! The HTTP call runs through the system curl. The API key, headers and JSON
//! body are passed to curl on stdin (curl -K -), so the key never appears in
//! process arguments. SUBQ_FORCE_MOCK=1 disables key lookup (offline/mock mode).

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub const ENDPOINT: &str = "https://api.subq.ai/v1/chat/completions";
pub const ENGINE_MODEL: &str = "subq-savant-1.4";
pub const CONTEXT_WINDOW_TOKENS: u64 = 4_000_000;
pub const MAX_OUTPUT_TOKENS: u64 = 128_000;

#[derive(Debug, Clone, Default)]
pub struct Usage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
    pub reasoning_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ApiReply {
    pub content: String,
    pub usage: Usage,
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from)
}

fn clean_value(raw: &str) -> String {
    let mut v = raw.trim().trim_end_matches('\r').trim();
    if v.len() >= 2 {
        let b = v.as_bytes();
        if (b[0] == b'"' && b[v.len() - 1] == b'"') || (b[0] == b'\'' && b[v.len() - 1] == b'\'') {
            v = v[1..v.len() - 1].trim();
        }
    }
    v.to_string()
}

fn parse_env_file(content: &str) -> Option<String> {
    for line in content.lines() {
        let s = line.trim();
        let s = s.strip_prefix("export ").map(str::trim_start).unwrap_or(s);
        if let Some(rest) = s.strip_prefix("SUBQ_SAVANT_API_KEY") {
            if let Some(val) = rest.trim_start().strip_prefix('=') {
                let v = clean_value(val);
                if !v.is_empty() {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn forced_mock() -> bool {
    std::env::var("SUBQ_FORCE_MOCK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

/// Where the key came from (never the key itself).
pub fn key_source() -> Option<&'static str> {
    if forced_mock() {
        return None;
    }
    if let Ok(v) = std::env::var("SUBQ_SAVANT_API_KEY") {
        if !clean_value(&v).is_empty() {
            return Some("env SUBQ_SAVANT_API_KEY");
        }
    }
    if let Some(h) = home() {
        if let Ok(c) = std::fs::read_to_string(h.join(".config/savant-harness/api-key")) {
            if !clean_value(&c).is_empty() {
                return Some("~/.config/savant-harness/api-key");
            }
        }
        if let Ok(c) = std::fs::read_to_string(h.join("Desktop/bot-mem/Decision/SubQ/anahtar.env")) {
            if parse_env_file(&c).is_some() {
                return Some("~/Desktop/bot-mem/Decision/SubQ/anahtar.env");
            }
        }
    }
    None
}

pub fn load_api_key() -> Option<String> {
    key_source()?;
    if let Ok(v) = std::env::var("SUBQ_SAVANT_API_KEY") {
        let v = clean_value(&v);
        if !v.is_empty() {
            return Some(v);
        }
    }
    let h = home()?;
    if let Ok(c) = std::fs::read_to_string(h.join(".config/savant-harness/api-key")) {
        let v = clean_value(&c);
        if !v.is_empty() {
            return Some(v);
        }
    }
    if let Ok(c) = std::fs::read_to_string(h.join("Desktop/bot-mem/Decision/SubQ/anahtar.env")) {
        return parse_env_file(&c);
    }
    None
}

pub fn is_configured() -> bool {
    key_source().is_some()
}

/// Map harness effort labels to the API reasoning_effort value.
pub fn reasoning_effort(effort: &str) -> &'static str {
    match effort.trim().to_ascii_lowercase().as_str() {
        "low" | "light" => "low",
        "max" => "max",
        _ => "high",
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Escape a value for a quoted curl config string.
fn curl_config_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn build_body(profile: &str, effort: &str, text: &str) -> String {
    // No max_tokens is sent: the model may use its full 128K output limit.
    format!(
        "{{\"model\":\"{}\",\"reasoning_effort\":\"{}\",\"messages\":[{{\"role\":\"system\",\"content\":\"You are running inside Savant-Harness as profile {}.\"}},{{\"role\":\"user\",\"content\":\"{}\"}}]}}",
        ENGINE_MODEL,
        reasoning_effort(effort),
        json_escape(profile),
        json_escape(text)
    )
}

// ------------------------------------------------------------- JSON reader

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool,
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(kv) => kv.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn idx(&self, n: usize) -> Option<&Json> {
        match self {
            Json::Arr(a) => a.get(n),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Num(n) if *n >= 0.0 => Some(*n as u64),
            _ => None,
        }
    }
}

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        let c = *self.b.get(self.i).ok_or("unexpected end of JSON")?;
        match c {
            b'{' => {
                self.i += 1;
                let mut kv = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Obj(kv));
                }
                loop {
                    self.ws();
                    let k = self.string()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b':') {
                        return Err("expected ':' in JSON object".into());
                    }
                    self.i += 1;
                    let v = self.value()?;
                    kv.push((k, v));
                    self.ws();
                    match self.b.get(self.i) {
                        Some(&b',') => self.i += 1,
                        Some(&b'}') => {
                            self.i += 1;
                            return Ok(Json::Obj(kv));
                        }
                        _ => return Err("expected ',' or '}' in JSON object".into()),
                    }
                }
            }
            b'[' => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Arr(a));
                }
                loop {
                    a.push(self.value()?);
                    self.ws();
                    match self.b.get(self.i) {
                        Some(&b',') => self.i += 1,
                        Some(&b']') => {
                            self.i += 1;
                            return Ok(Json::Arr(a));
                        }
                        _ => return Err("expected ',' or ']' in JSON array".into()),
                    }
                }
            }
            b'"' => Ok(Json::Str(self.string()?)),
            b't' => self.lit("true", Json::Bool),
            b'f' => self.lit("false", Json::Bool),
            b'n' => self.lit("null", Json::Null),
            _ => {
                let start = self.i;
                while self.i < self.b.len()
                    && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                {
                    self.i += 1;
                }
                if start == self.i {
                    return Err("invalid JSON value".into());
                }
                let n: f64 = std::str::from_utf8(&self.b[start..self.i])
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .ok_or("invalid JSON number")?;
                Ok(Json::Num(n))
            }
        }
    }
    fn lit(&mut self, word: &str, v: Json) -> Result<Json, String> {
        if self.b[self.i..].starts_with(word.as_bytes()) {
            self.i += word.len();
            Ok(v)
        } else {
            Err("invalid JSON literal".into())
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.i + 4 > self.b.len() {
            return Err("bad \\u escape".into());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "bad \\u escape")?;
        let v = u32::from_str_radix(s, 16).map_err(|_| "bad \\u escape")?;
        self.i += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        if self.b.get(self.i) != Some(&b'"') {
            return Err("expected JSON string".into());
        }
        self.i += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let c = *self.b.get(self.i).ok_or("unterminated JSON string")?;
            self.i += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.b.get(self.i).ok_or("unterminated JSON escape")?;
                    self.i += 1;
                    match e {
                        b'"' => out.push(b'"'),
                        b'\\' => out.push(b'\\'),
                        b'/' => out.push(b'/'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'u' => {
                            let mut cp = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cp) && self.b[self.i..].starts_with(b"\\u") {
                                let save = self.i;
                                self.i += 2;
                                let lo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&lo) {
                                    cp = 0x10000 + ((cp - 0xD800) << 10) + (lo - 0xDC00);
                                } else {
                                    self.i = save;
                                }
                            }
                            let ch = char::from_u32(cp).unwrap_or('\u{FFFD}');
                            let mut buf = [0u8; 4];
                            out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        }
                        _ => return Err("invalid JSON escape".into()),
                    }
                }
                _ => out.push(c),
            }
        }
        String::from_utf8(out).map_err(|_| "JSON string is not UTF-8".into())
    }
}

fn parse_json(s: &str) -> Result<Json, String> {
    let mut p = Parser { b: s.as_bytes(), i: 0 };
    p.value()
}

fn api_error_message(v: &Json) -> Option<String> {
    let e = v.get("error")?;
    if let Some(s) = e.as_str() {
        return Some(s.to_string());
    }
    e.get("message")
        .and_then(|m| m.as_str())
        .map(str::to_string)
        .or(Some("unknown API error".into()))
}

pub fn parse_reply(status: u16, body: &str) -> Result<ApiReply, String> {
    let parsed = parse_json(body.trim());
    if !(200..300).contains(&status) {
        let detail = parsed.as_ref().ok().and_then(api_error_message).unwrap_or_else(|| {
            body.trim().chars().take(200).collect()
        });
        return Err(format!("SubQ API HTTP {status}: {detail}"));
    }
    let v = parsed.map_err(|e| format!("SubQ API returned invalid JSON: {e}"))?;
    if let Some(msg) = api_error_message(&v) {
        return Err(format!("SubQ API error: {msg}"));
    }
    let message = v.get("choices").and_then(|c| c.idx(0)).and_then(|c| c.get("message"));
    let content = match message.and_then(|m| m.get("content")) {
        Some(Json::Str(c)) if !c.trim().is_empty() => c.clone(),
        Some(Json::Arr(a)) => {
            let joined: String = a
                .iter()
                .filter_map(|p| p.get("text").and_then(|t| t.as_str()))
                .collect();
            if joined.trim().is_empty() {
                return Err("SubQ API reply has no choices[0].message.content".into());
            }
            joined
        }
        _ => return Err("SubQ API reply has no choices[0].message.content".into()),
    };
    let u = v.get("usage");
    let usage = Usage {
        prompt_tokens: u.and_then(|u| u.get("prompt_tokens")).and_then(|x| x.as_u64()),
        completion_tokens: u.and_then(|u| u.get("completion_tokens")).and_then(|x| x.as_u64()),
        total_tokens: u.and_then(|u| u.get("total_tokens")).and_then(|x| x.as_u64()),
        reasoning_tokens: u
            .and_then(|u| u.get("completion_tokens_details"))
            .and_then(|d| d.get("reasoning_tokens"))
            .and_then(|x| x.as_u64()),
        cached_tokens: u
            .and_then(|u| u.get("prompt_tokens_details"))
            .and_then(|d| d.get("cached_tokens"))
            .and_then(|x| x.as_u64()),
    };
    Ok(ApiReply { content, usage })
}

/// Call subq-savant-1.4 with the configured key. Errors are returned, never panics.
pub fn chat(profile: &str, effort: &str, text: &str) -> Result<ApiReply, String> {
    let key = load_api_key().ok_or("SubQ API key is not configured")?;
    if key.contains(|c: char| c.is_control()) {
        return Err("SubQ API key contains invalid characters".into());
    }
    let body = build_body(profile, effort, text);
    let config = format!(
        "url = \"{}\"\nrequest = \"POST\"\nheader = \"Authorization: Bearer {}\"\nheader = \"Content-Type: application/json\"\nheader = \"Accept: application/json\"\ndata-binary = \"{}\"\nwrite-out = \"\\n%{{http_code}}\"\n",
        ENDPOINT,
        curl_config_escape(&key),
        curl_config_escape(&body)
    );
    drop(key);
    let mut child = Command::new("curl")
        .args(["-sS", "--max-time", "120", "-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start curl: {e}"))?;
    {
        let mut stdin = child.stdin.take().ok_or("cannot open curl stdin")?;
        stdin
            .write_all(config.as_bytes())
            .map_err(|e| format!("cannot write curl config: {e}"))?;
    }
    let out = child.wait_with_output().map_err(|e| format!("curl failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!(
            "SubQ API request failed (curl exit {}): {}",
            out.status.code().unwrap_or(-1),
            err
        ));
    }
    let (resp_body, code) = match stdout.rfind('\n') {
        Some(pos) => (&stdout[..pos], stdout[pos + 1..].trim()),
        None => ("", stdout.trim()),
    };
    let status: u16 = code.parse().unwrap_or(0);
    parse_reply(status, resp_body)
}

/// Outcome of a harness request.
pub enum Outcome {
    /// No key configured: caller should use the local mock path.
    Mock,
    Live(ApiReply),
}

/// Live call when a key is configured, otherwise Mock.
pub fn run_live(profile: &str, effort: &str, text: &str) -> Result<Outcome, String> {
    if text.trim().is_empty() {
        return Err("Message cannot be empty.".into());
    }
    if !is_configured() {
        return Ok(Outcome::Mock);
    }
    chat(profile, effort, text).map(Outcome::Live)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_and_body() {
        let b = build_body("SUB-Q6.4-Stark", "Light", "a \"q\" \\ \nş 😀");
        assert!(b.contains("\\\"q\\\""));
        assert!(b.contains("\\\\ \\n"));
        assert!(b.contains("ş 😀"));
        assert!(b.contains("\"reasoning_effort\":\"low\""));
        assert!(!b.contains("max_tokens"));
        assert_eq!(reasoning_effort("Medium"), "high");
        assert_eq!(reasoning_effort("Max"), "max");
    }

    #[test]
    fn parses_reply_and_errors() {
        let r = parse_reply(200, "{\"choices\":[{\"message\":{\"content\":\"OK \\\"x\\\"\\n\\u015f\\ud83d\\ude00\"}}],\"usage\":{\"prompt_tokens\":5,\"completion_tokens\":2,\"total_tokens\":7}}").unwrap();
        assert_eq!(r.content, "OK \"x\"\nş😀");
        assert_eq!(r.usage.total_tokens, Some(7));
        let e = parse_reply(401, "{\"error\":{\"message\":\"bad key\"}}").unwrap_err();
        assert!(e.contains("401") && e.contains("bad key"));
    }

    #[test]
    fn env_file_parsing() {
        assert_eq!(
            parse_env_file("# c\nexport SUBQ_API_KEY=zzz\nexport SUBQ_SAVANT_API_KEY=\"abc\"\r\n"),
            Some("abc".into())
        );
    }
}
