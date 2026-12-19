//! Team, terminals (`hc` / herdr-core), and connected-models context for `subq`.
//!
//! Source: `~/Desktop/Savant-Harness/EN/TEAM-AND-TERMINALS.md`.
//! Safety invariants:
//! - Only read-only (`hc ls`, `hc read --lines 40`) and explicitly confirmed
//!   message delivery (`hc send`) are invoked.
//! - NEVER invokes `hc kill`, `hc rm`, or `hc run`.
//! - Terminal addresses are never hard-coded; always read live via `hc ls`.

use std::process::{Command, Stdio};

/// Short Environment block embedded into every agent's system prompt.
pub const ENVIRONMENT_PROMPT_SECTION: &str = "\
ENVIRONMENT (Savant-Harness crew & rules):\n\
- Engine: Subquadratic OpenAI-compatible API (https://api.subq.ai/v1), main model subq-savant-1.4 (4M context, 128K max output, reasoning_effort low/high/max). Other account models include subq-savant-latest and subq-snap-1.1/1.2/1.3/latest/preview (check live with /models-live).\n\
- Savant-Harness agents: the 12 core Work models (SUB-Q6.1-6.4), the 12 Chat profiles and the persona bots Robust, Vertex, Zenith, Savant, all running on subq-savant-1.4. Only 6.4 models orchestrate. Terminal addresses change per session; read them live with `hc ls`.
\
- Workspace paths: ~/Desktop/Savant-Harness/{konsol-app,cli,EN,EKIP} and ~/Desktop/SAVANT-12-AGENTS.md.\n\
- Harness rules: read the full task and files first; never delete/move/overwrite without user approval (backup before editing); no installs/downloads without approval; never print or store API keys; no screenshots; verify files and tests before claiming done; watch terminals for blocked permission prompts.\n\
- TERMINAL SAFETY: If terminal work is needed (such as `hc` commands, builds, or edits), only suggest the exact command to the user — never run or claim to have executed terminal commands yourself.";

fn hc_bin() -> String {
    std::env::var("SUBQ_HC_BIN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "hc".to_string())
}

fn validate_terminal_id(target: &str) -> Result<&str, String> {
    let t = target.trim();
    if t.is_empty() {
        return Err("Terminal address cannot be empty (run /crew to list live terminals).".to_string());
    }
    if t.starts_with('-') || t.chars().any(|c| c.is_whitespace()) {
        return Err(format!("Invalid terminal address '{t}'."));
    }
    Ok(t)
}

fn run_hc(args: &[&str]) -> Result<String, String> {
    let bin = hc_bin();
    let out = Command::new(&bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "hc (herdr-core) is not installed or not found in PATH.".to_string()
            } else {
                format!("Failed to run hc: {e}")
            }
        })?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let stdout_err = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let detail = if !err.is_empty() { err } else { stdout_err };
        if detail.is_empty() {
            return Err(format!(
                "hc exited with status {}.",
                out.status.code().unwrap_or(-1)
            ));
        }
        return Err(format!("hc error: {detail}"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// List live terminals using `hc ls --table` (falling back to `hc ls`).
pub fn hc_ls() -> Result<Vec<String>, String> {
    let raw = match run_hc(&["ls", "--table"]) {
        Ok(s) if !s.trim().is_empty() => s,
        _ => run_hc(&["ls"])?,
    };
    let lines: Vec<String> = raw
        .lines()
        .map(|l| l.trim_end().to_string())
        .filter(|l| !l.trim().is_empty())
        .collect();
    if lines.is_empty() {
        Ok(vec!["No active terminals reported by hc ls.".to_string()])
    } else {
        Ok(lines)
    }
}

/// Read the last 40 lines of a terminal screen via `hc read --lines 40 <target>`.
pub fn hc_peek(target: &str) -> Result<Vec<String>, String> {
    let t = validate_terminal_id(target)?;
    let raw = run_hc(&["read", "--lines", "40", t])?;
    let lines: Vec<String> = raw
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect();
    if lines.is_empty() {
        Ok(vec![format!("(no screen output returned for {t})")])
    } else {
        Ok(lines)
    }
}

/// Send a message to a terminal via `hc send <target> <message>`.
/// Callers MUST obtain explicit user confirmation (`Send to <t>? [y/N]`) first!
pub fn hc_send(target: &str, message: &str) -> Result<String, String> {
    let t = validate_terminal_id(target)?;
    let msg = message.trim();
    if msg.is_empty() {
        return Err("Message cannot be empty.".to_string());
    }
    let out = run_hc(&["send", t, msg])?;
    let trimmed = out.trim();
    if trimmed.is_empty() {
        Ok(format!("Sent to {t}."))
    } else {
        Ok(format!("Sent to {t}: {trimmed}"))
    }
}

/// Parse `/ask <terminal> <message>` into `(terminal, message)`.
pub fn parse_ask_args(rest: &str) -> Option<(&str, &str)> {
    let trimmed = rest.trim();
    let (target, msg) = trimmed.split_once(char::is_whitespace)?;
    let msg = msg.trim();
    if target.is_empty() || msg.is_empty() {
        None
    } else {
        Some((target, msg))
    }
}

/// Concise English guide for `/howto terminals`.
pub fn howto_terminals_lines() -> Vec<String> {
    vec![
        "1. Live terminals & crew (herdr-core / hc)".into(),
        "   Savant-Harness agents run on subq-savant-1.4; terminals are managed with hc.".into(),
        "   Terminal IDs (e.g. t12q, t12s) change every session — never hard-code them.".into(),
        "".into(),
        "2. Built-in CLI commands (safe read & confirmed send only)".into(),
        "   • /crew                  Run `hc ls` and show live terminals (id, agent, status).".into(),
        "   • /peek <t>              Run `hc read --lines 40 <t>` to inspect a terminal screen.".into(),
        "   • /ask <t> <message>     Send via `hc send <t> <msg>` AFTER `[y/N]` confirmation.".into(),
        "   • /models-live           Query `GET /v1/models` to list models on your SubQ account.".into(),
        "".into(),
        "3. Safety rules".into(),
        "   • `subq` NEVER runs `hc kill`, `hc rm`, or `hc run`.".into(),
        "   • `/ask` always asks `Send to <t>? [y/N]` before sending; default is No.".into(),
        "   • Agents only suggest terminal commands in replies — they never execute them.".into(),
        "   • Watch quiet terminals for blocked permission prompts (`hc get <t>`).".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ask_args_splits_target_and_message() {
        assert_eq!(
            parse_ask_args("t12p check status please"),
            Some(("t12p", "check status please"))
        );
        assert_eq!(parse_ask_args("t12p"), None);
        assert_eq!(parse_ask_args("   "), None);
    }

    #[test]
    fn validate_terminal_id_rejects_flags_and_empty() {
        assert!(validate_terminal_id("t12p").is_ok());
        assert!(validate_terminal_id("").is_err());
        assert!(validate_terminal_id("--kill").is_err());
    }
}
