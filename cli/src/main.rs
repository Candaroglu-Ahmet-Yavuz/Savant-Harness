//! subq — Savant-Harness command line interface.
//!
//! Connects to SubQ Savant 1.4 (`subq connect` / `SUBQ_API_KEY`) or falls back
//! to harness-core's local mock path when no API key is configured.
//!
//! Exit codes:
//!   0  success
//!   1  runtime error (empty input, API/network failure, I/O failure)
//!   2  usage error (invalid arguments; reported by clap)
//!   3  unknown model, agent, or tier selection

use clap::{Parser, Subcommand};
use serde::Serialize;
use std::io::{BufRead, IsTerminal, Read, Write};
use std::os::fd::AsRawFd;
use std::process::ExitCode;

mod agent;
mod api;
mod crew;
mod team;
mod tui;

include!(concat!(env!("OUT_DIR"), "/catalog_data.rs"));

// ---------------------------------------------------------------- catalog

#[derive(Clone, Debug, Serialize)]
pub struct Profile {
    pub id: String,
    pub area: &'static str,
    pub discipline: &'static str,
    pub group: String,
    pub context: &'static str,
    pub subtitle: &'static str,
    pub admiral: bool,
}

fn profiles(area: &str) -> Vec<Profile> {
    let mut out = Vec::with_capacity(12);
    for d in DISCIPLINES.iter() {
        for index in 0..3 {
            let (member, subtitle, admiral) = if area == "chat" {
                (CHARACTERS[index].0, CHARACTERS[index].1, false)
            } else {
                let role = if index == 0 || d.code == "6.4" {
                    d.flagship_role
                } else {
                    "Supporting Specialist"
                };
                (d.members[index], role, index == 0)
            };
            out.push(Profile {
                id: format!("SUB-Q{}-{}", d.code, member),
                area: if area == "chat" { "chat" } else { "work" },
                discipline: d.code,
                group: format!("{} {}", d.code, d.name),
                context: d.budget,
                subtitle,
                admiral,
            });
        }
    }
    out
}

fn find_profile(area: &str, model: &str) -> Option<Profile> {
    profiles(area).into_iter().find(|p| p.id.eq_ignore_ascii_case(model))
}

pub fn effort_label(e: &str) -> Option<(&'static str, &'static str)> {
    match e.to_ascii_lowercase().as_str() {
        "low" | "light" => Some(("Low", "low")),
        "high" | "medium" => Some(("High", "high")),
        "max" => Some(("Max", "max")),
        _ => None,
    }
}

// ---------------------------------------------------------------- pricing & metrics

#[derive(Clone, Copy, Debug)]
pub struct Pricing {
    pub input_per_m: f64,
    pub cache_per_m: f64,
    pub output_per_m: f64,
    pub reasoning_per_m: f64,
    pub configured: bool,
}

/// SubQ Savant 1.4 list price, USD per 1M tokens: input $0.10, cached $0.01, output $0.50.
/// Reasoning tokens are billed at the output price.
impl Default for Pricing {
    fn default() -> Self {
        Pricing { input_per_m: 0.10, cache_per_m: 0.01, output_per_m: 0.50, reasoning_per_m: 0.50, configured: true }
    }
}

impl Pricing {
    pub fn cost_usd(&self, m: &ReplyMetrics) -> f64 {
        if !self.configured {
            return 0.0;
        }
        let sum = (m.tok_in as f64) * self.input_per_m
            + (m.tok_cache as f64) * self.cache_per_m
            + (m.tok_out as f64) * self.output_per_m
            + (m.tok_reason as f64) * self.reasoning_per_m;
        sum / 1_000_000.0
    }
}

pub fn pricing_path() -> std::path::PathBuf {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    home.join(".config/savant-harness/pricing.toml")
}

pub fn parse_pricing_toml(content: &str) -> Pricing {
    let mut p = Pricing::default();
    let mut any = false;
    let mut has_reasoning = false;
    for raw_line in content.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = match v.trim().trim_matches('"').parse::<f64>() {
            Ok(n) if n.is_finite() && n >= 0.0 => n,
            _ => continue,
        };
        match key.as_str() {
            "input" => {
                p.input_per_m = val;
                any = true;
            }
            "cache" | "cache_read" => {
                p.cache_per_m = val;
                any = true;
            }
            "output" => {
                p.output_per_m = val;
                any = true;
            }
            "reasoning" => {
                p.reasoning_per_m = val;
                has_reasoning = true;
                any = true;
            }
            _ => {}
        }
    }
    if any {
        if !has_reasoning {
            p.reasoning_per_m = p.output_per_m;
        }
        p.configured = true;
    }
    p
}

pub fn load_pricing() -> Pricing {
    let path = pricing_path();
    match std::fs::read_to_string(&path) {
        Ok(content) => parse_pricing_toml(&content),
        Err(_) => Pricing::default(),
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct ReplyMetrics {
    pub tok_in: usize,
    pub tok_cache: usize,
    pub tok_out: usize,
    pub tok_reason: usize,
    pub total_tokens: usize,
    pub duration_ms: u64,
    pub cost_usd: f64,
    pub price_configured: bool,
    pub is_estimated: bool,
}

impl ReplyMetrics {
    pub fn measure(
        prompt: &str,
        reply: &str,
        prev_context_tokens: usize,
        elapsed: std::time::Duration,
        pricing: &Pricing,
    ) -> Self {
        let tok_in = tui::approx_tokens(prompt);
        let tok_cache = prev_context_tokens;
        let tok_out = tui::approx_tokens(reply);
        let tok_reason = 0;
        let total_tokens = tok_in + tok_cache + tok_out + tok_reason;
        let duration_ms = elapsed.as_millis() as u64;
        let mut m = Self {
            tok_in,
            tok_cache,
            tok_out,
            tok_reason,
            total_tokens,
            duration_ms,
            cost_usd: 0.0,
            price_configured: pricing.configured,
            is_estimated: true,
        };
        m.cost_usd = pricing.cost_usd(&m);
        m
    }

    pub fn from_live(
        usage: &api::LiveUsage,
        elapsed: std::time::Duration,
        pricing: &Pricing,
    ) -> Self {
        let tok_cache = usage.cached_tokens;
        let tok_in = usage.prompt_tokens.saturating_sub(tok_cache);
        let tok_reason = usage.reasoning_tokens;
        let tok_out = usage.completion_tokens.saturating_sub(tok_reason);
        let total_tokens = (tok_in + tok_cache + tok_out + tok_reason).max(usage.total_tokens);
        let duration_ms = elapsed.as_millis() as u64;
        let mut m = Self {
            tok_in,
            tok_cache,
            tok_out,
            tok_reason,
            total_tokens,
            duration_ms,
            cost_usd: 0.0,
            price_configured: pricing.configured,
            is_estimated: false,
        };
        m.cost_usd = pricing.cost_usd(&m);
        m
    }

    pub fn format_line(&self) -> String {
        let secs = (self.duration_ms as f64) / 1000.0;
        let cost = format_cost(self.cost_usd, self.price_configured);
        format!(
            "in {} · cache {} · out {} · reasoning {} · total {} tok · {:.2} s · {}",
            self.tok_in,
            self.tok_cache,
            self.tok_out,
            self.tok_reason,
            self.total_tokens,
            secs,
            cost
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct SessionTotals {
    pub requests: usize,
    pub tok_in: usize,
    pub tok_cache: usize,
    pub tok_out: usize,
    pub tok_reason: usize,
    pub total_tokens: usize,
    pub duration_ms: u64,
    pub cost_usd: f64,
    pub price_configured: bool,
    pub context_tokens: usize,
    pub any_live: bool,
    pub any_mock: bool,
}

impl SessionTotals {
    pub fn new(pricing: &Pricing) -> Self {
        Self {
            price_configured: pricing.configured,
            ..Default::default()
        }
    }

    pub fn record(&mut self, m: &ReplyMetrics) {
        self.requests += 1;
        self.tok_in += m.tok_in;
        self.tok_cache += m.tok_cache;
        self.tok_out += m.tok_out;
        self.tok_reason += m.tok_reason;
        self.total_tokens += m.total_tokens;
        self.duration_ms += m.duration_ms;
        self.cost_usd += m.cost_usd;
        self.price_configured = m.price_configured;
        self.context_tokens += m.tok_in + m.tok_out;
        if m.is_estimated {
            self.any_mock = true;
        } else {
            self.any_live = true;
        }
    }

    pub fn duration_summary(&self) -> String {
        let secs = (self.duration_ms as f64) / 1000.0;
        let mins = secs / 60.0;
        format!("{secs:.2} s ({mins:.2} min)")
    }
}

pub fn format_cost(usd: f64, configured: bool) -> String {
    let s = if usd > 0.0 && usd < 0.0001 { format!("${usd:.6}") } else { format!("${usd:.4}") };
    if configured { s } else { format!("{s} (price not set)") }
}

// ---------------------------------------------------------------- agents

struct AgentInfo {
    thinking: &'static str,
    expertise: &'static str,
    team: &'static [&'static str],
}

fn agent_info(p: &Profile) -> AgentInfo {
    let member = p.id.rsplit('-').next().unwrap_or("");
    let team: &'static [&'static str] = match p.id.as_str() {
        "SUB-Q6.4-Robust" => &["SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"],
        "SUB-Q6.4-Zenith" => &["SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex"],
        "SUB-Q6.4-Savant" => &["SUB-Q6.2-Zenith", "SUB-Q6.2-Robust", "SUB-Q6.2-Vertex"],
        _ => &[],
    };
    let (thinking, expertise) = match (p.discipline, member) {
        ("6.4", "Robust") => ("Reflectical, Meta-Reasoning & Chaotic Systems Reasoning", "Chaotic systems management"),
        ("6.4", "Zenith") => ("Pragmatic & Crisis Reasoning", "Crisis management"),
        ("6.4", "Savant") => ("Interdisciplinary & Evidence-Based Reasoning", "Resource, risk and evidence management"),
        ("6.3", "Vertex") => ("Complex Systems & Synthetical Reasoning", "Synthesis of system relations and fit"),
        ("6.3", "Zenith") => ("Integrative & Decision Reasoning", "Integration decisions from synthesis"),
        ("6.3", "Savant") => ("First-Principles & Alternative Solution Reasoning", "Alternative paths and missing evidence"),
        ("6.2", "Zenith") => ("Dialectical & Decision Reasoning", "Reasoned decisions between opposing options"),
        ("6.2", "Robust") => ("Socratic & Prospective Reasoning", "Post-decision risks and sustainability"),
        ("6.2", "Vertex") => ("Comparative & Causal Reasoning", "Cost, price, competition, causal effects"),
        ("6.1", "Savant") => ("Analytical & Exploratory Reasoning", "Deep research: causes, hypotheses, evidence"),
        ("6.1", "Robust") => ("Semantic, Hypothetical & Empirical Reasoning", "Hidden assumptions and unexpected possibilities"),
        _ => ("Reverse Engineering & Systemic Exploration", "Technical structures, dependencies, failure points"),
    };
    AgentInfo { thinking, expertise, team }
}

struct Bot {
    name: &'static str,
    tagline: &'static str,
    discipline: &'static str,
    context: &'static str,
    team: &'static [&'static str],
}

const BOTS: [Bot; 4] = [
    Bot { name: "Robust", tagline: "Chaotic Systems Orchestrator & Resilient Skeptic", discipline: "6.4", context: "4M", team: &["SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"] },
    Bot { name: "Vertex", tagline: "Complex Systems Synthesizer & Structural Architect", discipline: "6.3", context: "3M", team: &["SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"] },
    Bot { name: "Zenith", tagline: "Dialectical Decision Architect & Crisis Commander", discipline: "6.2", context: "2M", team: &["SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex"] },
    Bot { name: "Savant", tagline: "Evidence-Based Researcher & Resource/Risk Orchestrator", discipline: "6.1", context: "1M", team: &["SUB-Q6.2-Zenith", "SUB-Q6.2-Robust", "SUB-Q6.2-Vertex"] },
];

// ---------------------------------------------------------------- usage log

fn usage_path() -> std::path::PathBuf {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    home.join(".local/share/savant-harness/cli-usage.jsonl")
}

pub fn log_usage(cmd: &str, model: &str, effort: &str, m: &ReplyMetrics) {
    let path = usage_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = serde_json::json!({
        "ts": ts,
        "cmd": cmd,
        "model": model,
        "effort": effort,
        "tokIn": m.tok_in,
        "tokCache": m.tok_cache,
        "tokOut": m.tok_out,
        "tokReason": m.tok_reason,
        "totalTokens": m.total_tokens,
        "durationMs": m.duration_ms,
        "costUsd": m.cost_usd,
        "priceConfigured": m.price_configured
    });
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{line}");
    }
}

// ---------------------------------------------------------------- CLI shape

#[derive(Parser)]
#[command(name = "subq", version, about = "Savant-Harness CLI — SubQ Savant 1.4 harness (connect with 'subq connect', mock fallback)")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Connect to SubQ Savant 1.4 by storing an API key in the system keyring.
    Connect {
        /// Read the API key from stdin instead of an interactive prompt.
        #[arg(long)]
        stdin: bool,
    },
    /// Disconnect and remove the SubQ API key from the system keyring.
    Disconnect,
    /// Show SubQ connection status, masked key, and available models.
    Status {
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// List the 12 AI models (Work agents). Use --area chat for the Chat profiles.
    Models {
        /// Limit to one area.
        #[arg(long, value_parser = ["chat", "work"])]
        area: Option<String>,
        /// Also show discipline/group and context budget.
        #[arg(long)]
        details: bool,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    #[command(hide = true)]
    /// List the 12 Work agents and the 4 flagship bots, or show one of them.
    Agents {
        /// Limit agents to one discipline tier.
        #[arg(long, value_parser = ["6.4", "6.3", "6.2", "6.1"])]
        tier: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
        #[command(subcommand)]
        action: Option<AgentsAction>,
    },
    /// List the orchestrators (6.4 only), or show one with its sub-agents.
    #[command(visible_alias = "orchestrators")]
    Orchestrator {
        /// Orchestrator name, e.g. SUB-Q6.4-Savant.
        name: Option<String>,
        /// Ask for a specific tier; non-6.4 tiers cannot orchestrate.
        #[arg(long, value_parser = ["6.4", "6.3", "6.2", "6.1"])]
        tier: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    /// List the sub-agents (6.3 / 6.2 / 6.1) grouped by orchestrator, or show one.
    Subagents {
        /// Sub-agent name, e.g. SUB-Q6.2-Zenith.
        name: Option<String>,
        /// Only the team of one orchestrator, e.g. SUB-Q6.4-Robust.
        #[arg(long)]
        orchestrator: Option<String>,
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    #[command(hide = true)]
    /// Chat through the harness-core mock chain. Without PROMPT, starts a REPL.
    Chat {
        /// Chat profile name, e.g. SUB-Q6.4-Stark.
        #[arg(short = 'm', long, default_value = "SUB-Q6.4-Stark")]
        model: String,
        /// Effort: low | high | max (also accepts legacy light | medium).
        #[arg(short = 'e', long, default_value = "max")]
        effort: String,
        /// Prompt text. Omit for the interactive REPL (/model, /effort, /exit).
        prompt: Option<String>,
    },
    #[command(hide = true)]
    /// Plan a Work task through the mock chain. Nothing is ever executed.
    Work {
        /// Work profile name, e.g. SUB-Q6.4-Robust.
        #[arg(short = 'm', long, default_value = "SUB-Q6.4-Robust")]
        model: String,
        /// Effort: low | high | max (also accepts legacy light | medium).
        #[arg(short = 'e', long, default_value = "max")]
        effort: String,
        /// Task text.
        task: Option<String>,
    },
    #[command(hide = true)]
    /// Summarize this CLI's own local usage log.
    Usage {
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
    #[command(hide = true)]
    /// Show engine, key, catalog, and version status.
    Doctor {
        /// Machine-readable output.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand)]
enum AgentsAction {
    /// Show one Work agent (SUB-Q6.x-Name) or one bot (Robust, Vertex, Zenith, Savant).
    Show { name: String },
}

// ---------------------------------------------------------------- helpers

const EXIT_OK: u8 = 0;
const EXIT_RUNTIME: u8 = 1;
const EXIT_UNKNOWN: u8 = 3;

fn print_json<T: Serialize>(value: &T) {
    println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
}

/// True when a SubQ API key is available via env var or system keyring.
pub fn engine_live() -> bool {
    api::resolve_api_key().is_some()
}

pub fn engine_status_text() -> &'static str {
    if engine_live() {
        "Engine connected · subq-savant-1.4"
    } else {
        "Engine not connected (mock) · subq-savant-1.4 · no network"
    }
}

/// Execute a live SubQ Savant 1.4 call if connected, otherwise fall back to harness-core mock.
/// Returns `(reply_text, metrics, is_live)`.
pub fn send_chat_or_mock(
    area: &str,
    profile: &Profile,
    effort_label: &str,
    effort_api: &str,
    history: &[api::ChatMessage],
    text: &str,
    prev_context_tokens: usize,
    pricing: &Pricing,
) -> Result<(String, ReplyMetrics, bool), String> {
    let request = harness_core::MockRequest {
        model: &profile.id,
        effort: effort_label,
        text,
    };
    let allowed = find_profile(area, &profile.id).is_some();
    harness_core::router::route_mock(request, allowed).map_err(str::to_owned)?;

    let t0 = std::time::Instant::now();
    if let Some((api_key, _source)) = api::resolve_api_key() {
        let sys = api::profile_system_prompt(profile);
        let res = api::chat_completion(&api_key, &sys, history, text, effort_api)?;
        let metrics = ReplyMetrics::from_live(&res.usage, t0.elapsed(), pricing);
        return Ok((res.content, metrics, true));
    }

    let request = harness_core::MockRequest {
        model: &profile.id,
        effort: effort_label,
        text,
    };
    let reply = harness_core::orchestrator::run_mock(request).map_err(str::to_owned)?;
    let metrics = ReplyMetrics::measure(text, &reply, prev_context_tokens, t0.elapsed(), pricing);
    Ok((reply, metrics, false))
}

/// `/do <task>` in line mode: SubQ works with tools in the current folder; writes and commands need y/N.
fn run_do_line(task: &str, effort: &str) {
    let Some((key, _)) = api::resolve_api_key() else {
        println!("Not connected. Run /connect first (tools need the live engine).");
        return;
    };
    let Ok(root) = std::env::current_dir() else {
        println!("error: cannot read the current folder.");
        return;
    };
    println!("Project folder: {}", root.display());
    let mut s = agent::AgentSession::new(root, task);
    loop {
        match s.advance(&key, effort) {
            Ok(agent::Next::Final(text)) => {
                println!("\n{text}\n");
                let u = &s.usage;
                println!("task usage: in {} · cache {} · out {} · reasoning {} · total {} tok", u.prompt_tokens, u.cached_tokens, u.completion_tokens, u.reasoning_tokens, u.total_tokens);
                return;
            }
            Ok(agent::Next::NeedApproval(call)) => {
                println!("SubQ wants to {}", call.describe());
                if call.name == "write_file" {
                    let c = call.args["content"].as_str().unwrap_or("");
                    let shown: String = c.chars().take(600).collect();
                    println!("---\n{shown}{}\n---", if c.chars().count() > 600 { "\n[…]" } else { "" });
                }
                print!("Allow? [y/N] ");
                let _ = std::io::stdout().flush();
                let mut ans = String::new();
                let yes = match std::io::stdin().read_line(&mut ans) {
                    Ok(n) if n > 0 => matches!(ans.trim().to_ascii_lowercase().as_str(), "y" | "yes"),
                    _ => false,
                };
                let shown = s.resolve(yes);
                println!("{}", if yes { format!("done: {}", shown.lines().next().unwrap_or("")) } else { "denied".to_string() });
            }
            Err(e) => {
                println!("error: {e}");
                s.cancel();
                return;
            }
        }
    }
}

fn resolve_model(area: &str, model: &str) -> Result<Profile, u8> {
    if let Some(p) = find_profile(area, model) {
        return Ok(p);
    }
    let other = if area == "chat" { "work" } else { "chat" };
    if find_profile(other, model).is_some() {
        eprintln!("error: {model} is a {other} profile, not a {area} profile.");
    } else {
        eprintln!("error: unknown model '{model}'. Run `subq models` for the 24 profiles.");
    }
    Err(EXIT_UNKNOWN)
}

fn resolve_effort(effort: &str) -> Result<(&'static str, &'static str), u8> {
    effort_label(effort).ok_or_else(|| {
        eprintln!("error: unknown effort '{effort}' (expected low|high|max).");
        EXIT_UNKNOWN
    })
}

// ---------------------------------------------------------------- commands

fn cmd_connect(from_stdin: bool) -> u8 {
    let key = if from_stdin || !std::io::stdin().is_terminal() {
        let mut s = String::new();
        match std::io::stdin().read_line(&mut s) {
            Ok(0) | Err(_) => {
                eprintln!("error: no API key provided on stdin.");
                return EXIT_RUNTIME;
            }
            Ok(_) => s.trim().to_string(),
        }
    } else {
        match api::read_secret_line("SubQ API key: ") {
            Ok(k) => k,
            Err(e) => {
                eprintln!("error: {e}");
                return EXIT_RUNTIME;
            }
        }
    };

    if key.is_empty() {
        eprintln!("error: API key cannot be empty.");
        return EXIT_RUNTIME;
    }

    match api::verify_key(&key) {
        Ok(_models) => {
            if let Err(e) = api::keyring_store(&key) {
                eprintln!("error: {e}");
                return EXIT_RUNTIME;
            }
            println!("Connected · {} ({})", api::ENGINE_MODEL, api::mask_key(&key));
            EXIT_OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_RUNTIME
        }
    }
}

fn cmd_disconnect() -> u8 {
    if let Err(e) = api::keyring_clear() {
        eprintln!("error: {e}");
        return EXIT_RUNTIME;
    }
    println!("Disconnected — API key removed from system keyring.");
    if std::env::var("SUBQ_API_KEY").map(|v| !v.trim().is_empty()).unwrap_or(false) {
        println!("Note: SUBQ_API_KEY environment variable is still set in this shell.");
    }
    EXIT_OK
}

fn cmd_status(json: bool) -> u8 {
    match api::resolve_api_key() {
        Some((key, source)) => {
            let masked = api::mask_key(&key);
            let (models, verify_err) = match api::verify_key(&key) {
                Ok(m) => (m, None),
                Err(e) => (Vec::new(), Some(e)),
            };
            if json {
                print_json(&serde_json::json!({
                    "connected": true,
                    "engine": api::ENGINE_MODEL,
                    "source": source.label(),
                    "maskedKey": masked,
                    "models": models,
                    "verifyError": verify_err
                }));
                return EXIT_OK;
            }
            println!("Status : Engine connected · {}", api::ENGINE_MODEL);
            println!("Key    : {} ({})", masked, source.label());
            if let Some(err) = verify_err {
                println!("Check  : {err}");
            } else {
                println!("Models : {}", models.join(", "));
            }
            EXIT_OK
        }
        None => {
            if json {
                print_json(&serde_json::json!({
                    "connected": false,
                    "engine": api::ENGINE_MODEL,
                    "source": serde_json::Value::Null,
                    "maskedKey": serde_json::Value::Null,
                    "models": Vec::<String>::new()
                }));
                return EXIT_OK;
            }
            println!("Status : Engine not connected (mock)");
            println!("Key    : none");
            println!("Hint   : Run `subq connect` or set SUBQ_API_KEY to connect.");
            EXIT_OK
        }
    }
}

fn cmd_models(area: Option<String>, details: bool, json: bool) -> u8 {
    let mut list = Vec::new();
    for a in ["chat", "work"] {
        if area.as_deref() == Some(a) || area.is_none() {
            list.extend(profiles(a));
        }
    }
    if json {
        print_json(&list);
        return EXIT_OK;
    }
    let mut current_area = "";
    for p in &list {
        if p.area != current_area {
            current_area = p.area;
            println!("{} profiles:", if p.area == "chat" { "Chat" } else { "Work" });
        }
        if details {
            println!("  {}  ·  {}  ·  {}", p.id, p.group, p.context);
        } else {
            println!("  {}", p.id);
        }
    }
    EXIT_OK
}

fn cmd_agents(tier: Option<String>, json: bool, action: Option<AgentsAction>) -> u8 {
    if let Some(AgentsAction::Show { name }) = action {
        return cmd_agents_show(&name, json);
    }
    let agents: Vec<Profile> = profiles("work")
        .into_iter()
        .filter(|p| tier.as_deref().map(|t| t == p.discipline).unwrap_or(true))
        .collect();
    if json {
        #[derive(Serialize)]
        struct Out<'a> {
            agents: &'a [Profile],
            bots: &'a [BotOut],
        }
        #[derive(Serialize)]
        struct BotOut {
            name: &'static str,
            tagline: &'static str,
            discipline: &'static str,
            context: &'static str,
        }
        let bots: Vec<BotOut> = BOTS.iter().map(|b| BotOut { name: b.name, tagline: b.tagline, discipline: b.discipline, context: b.context }).collect();
        print_json(&Out { agents: &agents, bots: &bots });
        return EXIT_OK;
    }
    println!("Work agents (12 core agents on subq-savant-1.4):");
    for p in &agents {
        let star = if p.admiral { "*" } else { "" };
        println!("  {}{}  ·  {}  ·  {}", p.id, star, p.context, p.subtitle);
    }
    println!("Flagship bots (4):");
    for b in BOTS {
        println!("  {}  ·  {}  ·  SUB-Q{} flagship  ·  {}", b.name, b.tagline, b.discipline, b.context);
    }
    EXIT_OK
}

fn cmd_agents_show(name: &str, json: bool) -> u8 {
    if let Some(p) = profiles("work").into_iter().find(|p| p.id.eq_ignore_ascii_case(name)) {
        let info = agent_info(&p);
        if json {
            print_json(&serde_json::json!({
                "id": p.id, "area": "work", "tier": p.discipline, "group": p.group,
                "context": p.context, "role": p.subtitle, "admiral": p.admiral,
                "thinking": info.thinking, "expertise": info.expertise,
                "defaultTeam": info.team, "engine": "subq-savant-1.4",
                "orchestrator": p.discipline == "6.4"
            }));
            return EXIT_OK;
        }
        println!("{}", p.id);
        println!("  Tier / group : {} ({})", p.discipline, p.group);
        println!("  Context      : {} (working budget; real window 4M)", p.context);
        println!("  Role         : {}{}", p.subtitle, if p.admiral { " (admiral)" } else { "" });
        println!("  Thinking     : {}", info.thinking);
        println!("  Expertise    : {}", info.expertise);
        println!("  Engine       : subq-savant-1.4 (single real engine; this is a harness profile)");
        if p.discipline == "6.4" {
            println!("  Orchestrator : yes — default team: {}", info.team.join(", "));
        } else {
            println!("  Orchestrator : no — only 6.4 models can orchestrate");
        }
        return EXIT_OK;
    }
    if let Some(b) = BOTS.iter().find(|b| b.name.eq_ignore_ascii_case(name)) {
        if json {
            print_json(&serde_json::json!({
                "bot": b.name, "tagline": b.tagline, "primaryDiscipline": b.discipline,
                "context": b.context, "defaultTeam": b.team, "engine": "subq-savant-1.4",
                "training": "not_started (Not measured)"
            }));
            return EXIT_OK;
        }
        println!("{} (flagship bot)", b.name);
        println!("  Tagline      : {}", b.tagline);
        println!("  Primary tier : SUB-Q{} flagship  ·  context {}", b.discipline, b.context);
        println!("  Default team : {}", b.team.join(", "));
        println!("  Engine       : subq-savant-1.4 (single real engine)");
        println!("  Training     : not_started — Not measured (no fabricated scores)");
        return EXIT_OK;
    }
    eprintln!("error: unknown agent or bot '{name}'. Run `subq agents` for the list.");
    EXIT_UNKNOWN
}

fn cmd_orchestrators(tier: Option<String>, json: bool) -> u8 {
    if let Some(t) = &tier {
        if t != "6.4" {
            println!("Only 6.4 models can orchestrate.");
            return EXIT_OK;
        }
    }
    let list: Vec<Profile> = profiles("work").into_iter().filter(|p| p.discipline == "6.4").collect();
    if json {
        print_json(&list);
        return EXIT_OK;
    }
    println!("Orchestrators (6.4 only):");
    for p in &list {
        let info = agent_info(p);
        println!("  {}  ·  {}  ·  default team: {}", p.id, p.subtitle, info.team.join(", "));
    }
    println!("Note: 6.3 / 6.2 / 6.1 profiles cannot orchestrate. Only 6.4 models can orchestrate.");
    EXIT_OK
}

fn cmd_chat(model: String, effort: String, prompt: Option<String>) -> u8 {
    let profile = match resolve_model("chat", &model) { Ok(p) => p, Err(c) => return c };
    let (label, reasoning) = match resolve_effort(&effort) { Ok(v) => v, Err(c) => return c };
    match prompt {
        Some(text) => {
            if text.trim().is_empty() {
                eprintln!("error: prompt cannot be empty.");
                return EXIT_RUNTIME;
            }
            let pricing = load_pricing();
            match send_chat_or_mock("chat", &profile, label, reasoning, &[], &text, 0, &pricing) {
                Ok((reply, metrics, is_live)) => {
                    log_usage("chat", &profile.id, label, &metrics);
                    println!("{reply}");
                    println!("{}", metrics.format_line());
                    if is_live {
                        println!("(Effort {label} -> reasoning_effort {reasoning}; subq-savant-1.4 live)");
                    } else {
                        println!("(Effort {label} -> reasoning_effort {reasoning}; engine not connected)");
                    }
                    EXIT_OK
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    EXIT_RUNTIME
                }
            }
        }
        None => repl(&profile, label, reasoning),
    }
}

fn repl(initial: &Profile, effort_label: &'static str, reasoning: &'static str) -> u8 {
    let mut profile = initial.clone();
    let (mut label, mut reasoning) = (effort_label, reasoning);
    let pricing = load_pricing();
    let mut totals = SessionTotals::new(&pricing);
    let mut chat_history: Vec<api::ChatMessage> = Vec::new();
    if engine_live() {
        println!("subq chat (live subq-savant-1.4) — model {} · Effort {label} (reasoning_effort {reasoning})", profile.id);
        println!("Commands: /model <name>, /effort <low|high|max>, /usage, /exit. Engine connected.");
    } else {
        println!("subq chat (mock) — model {} · Effort {label} (reasoning_effort {reasoning})", profile.id);
        println!("Commands: /model <name>, /effort <low|high|max>, /usage, /exit. Engine not connected (mock).");
    }
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        print!("> ");
        let _ = std::io::stdout().flush();
        let line = match lines.next() {
            Some(Ok(l)) => l,
            _ => break,
        };
        let text = line.trim();
        if text.is_empty() { continue; }
        if text == "/exit" { break; }
        if text == "/usage" {
            print_session_usage(&totals);
            continue;
        }
        if let Some(rest) = text.strip_prefix("/model ") {
            match resolve_model("chat", rest.trim()) {
                Ok(p) => { profile = p; println!("model -> {}", profile.id); }
                Err(_) => println!("unknown chat model '{}' (kept {})", rest.trim(), profile.id),
            }
            continue;
        }
        if let Some(rest) = text.strip_prefix("/effort ") {
            match resolve_effort(rest.trim()) {
                Ok((l, r)) => { label = l; reasoning = r; println!("effort -> {label} (reasoning_effort {reasoning})"); }
                Err(_) => println!("unknown effort '{}' (expected low|high|max)", rest.trim()),
            }
            continue;
        }
        if text.starts_with('/') {
            println!("unknown command '{text}' — use /model, /effort, /usage, /exit");
            continue;
        }
        match send_chat_or_mock("chat", &profile, label, reasoning, &chat_history, text, totals.context_tokens, &pricing) {
            Ok((reply, metrics, is_live)) => {
                if is_live {
                    chat_history.push(api::ChatMessage { role: "user".into(), content: text.to_string() });
                    chat_history.push(api::ChatMessage { role: "assistant".into(), content: reply.clone() });
                }
                totals.record(&metrics);
                log_usage("chat", &profile.id, label, &metrics);
                println!("{reply}");
                println!("{}", metrics.format_line());
            }
            Err(e) => println!("error: {e}"),
        }
    }
    EXIT_OK
}

fn cmd_work(model: String, effort: String, task: Option<String>) -> u8 {
    let profile = match resolve_model("work", &model) { Ok(p) => p, Err(c) => return c };
    let (label, reasoning) = match resolve_effort(&effort) { Ok(v) => v, Err(c) => return c };
    let text = match task {
        Some(t) if !t.trim().is_empty() => t,
        _ => {
            eprintln!("error: a task text is required, e.g. subq work \"add a test\"");
            return EXIT_RUNTIME;
        }
    };
    let pricing = load_pricing();
    match send_chat_or_mock("work", &profile, label, reasoning, &[], &text, 0, &pricing) {
        Ok((reply, metrics, is_live)) => {
            log_usage("work", &profile.id, label, &metrics);
            println!("{reply}");
            println!("{}", metrics.format_line());
            println!("Task: {text}");
            if !is_live {
                println!("Would run (mock plan — nothing is executed, no files are touched):");
                println!("  1. Route task to {} (Effort {} -> reasoning_effort {})", profile.id, label, reasoning);
                println!("  2. Orchestrate sub-steps; every file change or command would enter the approval queue");
                println!("  3. [would execute] approved steps only, inside the project folder via Terminal Executor — DISABLED in mock");
                println!("  4. [would verify] results against real terminal output via Verification Engine — skipped in mock");
            }
            EXIT_OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_RUNTIME
        }
    }
}

fn print_session_usage(totals: &SessionTotals) {
    let hdr = if totals.any_live && !totals.any_mock {
        "Session usage (live SubQ API usage):"
    } else if totals.any_live && totals.any_mock {
        "Session usage (mixed live + mock):"
    } else {
        "Session usage (approx ~4 chars = 1 token; engine not connected):"
    };
    println!("{hdr}");
    println!("  Requests   : {}", totals.requests);
    println!("  Input      : {} tok", totals.tok_in);
    println!("  Cache      : {} tok", totals.tok_cache);
    println!("  Output     : {} tok", totals.tok_out);
    println!("  Reasoning  : {} tok", totals.tok_reason);
    println!("  Total      : {} tok", totals.total_tokens);
    println!("  Duration   : {}", totals.duration_summary());
    println!("  Cost       : {}", format_cost(totals.cost_usd, totals.price_configured));
}

fn cmd_usage(json: bool) -> u8 {
    let path = usage_path();
    let pricing = load_pricing();
    let mut total = 0usize;
    let mut tok_in = 0usize;
    let mut tok_cache = 0usize;
    let mut tok_out = 0usize;
    let mut tok_reason = 0usize;
    let mut total_tokens = 0usize;
    let mut duration_ms = 0u64;
    let mut total_cost_usd = 0.0f64;
    let mut by_cmd: std::collections::BTreeMap<String, usize> = Default::default();
    let mut by_model: std::collections::BTreeMap<String, usize> = Default::default();
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(line) {
                total += 1;
                if let Some(c) = v.get("cmd").and_then(|x| x.as_str()) {
                    *by_cmd.entry(c.to_string()).or_default() += 1;
                }
                if let Some(m) = v.get("model").and_then(|x| x.as_str()) {
                    *by_model.entry(m.to_string()).or_default() += 1;
                }
                tok_in += v.get("tokIn").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                tok_cache += v.get("tokCache").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                tok_out += v.get("tokOut").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                tok_reason += v.get("tokReason").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                total_tokens += v.get("totalTokens").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                duration_ms += v.get("durationMs").and_then(|x| x.as_u64()).unwrap_or(0);
                total_cost_usd += v.get("costUsd").and_then(|x| x.as_f64()).unwrap_or(0.0);
            }
        }
    }
    let duration_sec = (duration_ms as f64) / 1000.0;
    let duration_min = duration_sec / 60.0;
    if json {
        print_json(&serde_json::json!({
            "file": path.display().to_string(),
            "total": total,
            "requests": total,
            "inputTokens": tok_in,
            "cacheTokens": tok_cache,
            "outputTokens": tok_out,
            "reasoningTokens": tok_reason,
            "totalTokens": total_tokens,
            "totalDurationMs": duration_ms,
            "totalDurationSec": (duration_sec * 100.0).round() / 100.0,
            "totalDurationMin": (duration_min * 100.0).round() / 100.0,
            "totalCostUsd": total_cost_usd,
            "priceConfigured": pricing.configured,
            "byCommand": by_cmd,
            "byModel": by_model
        }));
        return EXIT_OK;
    }
    println!("Usage log: {}", path.display());
    if total == 0 {
        println!("No recorded usage yet (the file is created by interactive shell, `subq chat`, or `subq work`).");
        return EXIT_OK;
    }
    println!("Total recorded requests: {total}");
    println!("Tokens     : in {tok_in} · cache {tok_cache} · out {tok_out} · reasoning {tok_reason} · total {total_tokens} tok");
    println!("Duration   : {duration_sec:.2} s ({duration_min:.2} min)");
    println!("Cost       : {}", format_cost(total_cost_usd, pricing.configured));
    for (k, v) in &by_cmd { println!("  {k}: {v}"); }
    println!("By model:");
    for (k, v) in &by_model { println!("  {k}: {v}"); }
    println!("Note: local CLI log only (~4 chars = 1 token); the console app's storage is not read or modified.");
    EXIT_OK
}

fn cmd_doctor(json: bool) -> u8 {
    let chat = profiles("chat");
    let work = profiles("work");
    let key_info = api::resolve_api_key();
    let live = key_info.is_some();
    let key_desc = match &key_info {
        Some((k, src)) => format!("{} ({})", api::mask_key(k), src.label()),
        None => "none (mock mode)".to_string(),
    };
    let info = serde_json::json!({
        "subq": env!("CARGO_PKG_VERSION"),
        "engine": api::ENGINE_MODEL,
        "engineConnected": live,
        "status": if live { "Engine connected" } else { "Engine not connected (mock)" },
        "apiKey": key_desc,
        "network": if live { "enabled — https://api.subq.ai/v1/chat/completions" } else { "disabled — no outbound calls" },
        "limits": {"contextWindow": harness_core::subq::CONTEXT_WINDOW_TOKENS, "maxOutput": harness_core::subq::MAX_OUTPUT_TOKENS},
        "harnessCore": "0.1.0 (path dependency: konsol-app/harness-core)",
        "catalogSource": "konsol-app/src-tauri/src/catalog.rs (read at build time; single source of truth)",
        "profiles": {"chat": chat.len(), "work": work.len(), "total": chat.len() + work.len()},
        "usageFile": usage_path().display().to_string()
    });
    if json {
        print_json(&info);
        return EXIT_OK;
    }
    println!("subq {}", env!("CARGO_PKG_VERSION"));
    if live {
        println!("Engine          : {} — Engine connected", api::ENGINE_MODEL);
    } else {
        println!("Engine          : {} — Engine not connected (mock)", api::ENGINE_MODEL);
    }
    println!("API key         : {key_desc}");
    if live {
        println!("Network         : enabled — https://api.subq.ai/v1/chat/completions");
    } else {
        println!("Network         : disabled — no outbound calls");
    }
    println!("Limits          : context 4,000,000 tokens · max output 128,000 tokens");
    println!("Harness core    : 0.1.0 (path dependency: konsol-app/harness-core)");
    println!("Catalog source  : konsol-app/src-tauri/src/catalog.rs (build-time, single source of truth)");
    println!("Profiles        : {} chat + {} work = {}", chat.len(), work.len(), chat.len() + work.len());
    println!("Usage file      : {}", usage_path().display());
    EXIT_OK
}

fn cmd_subagents(orchestrator: Option<String>, json: bool) -> u8 {
    let work = profiles("work");
    let orchs: Vec<&Profile> = work.iter().filter(|p| p.discipline == "6.4").collect();
    let chosen: Vec<&Profile> = match &orchestrator {
        Some(o) => match orchs.iter().find(|p| p.id.eq_ignore_ascii_case(o)) {
            Some(p) => vec![*p],
            None => {
                if work.iter().any(|p| p.id.eq_ignore_ascii_case(o)) {
                    eprintln!("error: {o} cannot orchestrate. Only 6.4 models can orchestrate.");
                } else {
                    eprintln!("error: unknown orchestrator '{o}'. Run `subq orchestrator`.");
                }
                return EXIT_UNKNOWN;
            }
        },
        None => orchs,
    };
    if json {
        let v: Vec<serde_json::Value> = chosen.iter().map(|o| {
            let team: Vec<serde_json::Value> = agent_info(o).team.iter().filter_map(|id| work.iter().find(|p| p.id == *id)).map(|p| {
                let a = agent_info(p);
                serde_json::json!({"id": p.id, "tier": p.discipline, "context": p.context, "role": p.subtitle, "thinking": a.thinking, "expertise": a.expertise})
            }).collect();
            serde_json::json!({"orchestrator": o.id, "subagents": team})
        }).collect();
        print_json(&v);
        return EXIT_OK;
    }
    for o in chosen {
        println!("{}  ·  {}", o.id, agent_info(o).expertise);
        for id in agent_info(o).team {
            if let Some(p) = work.iter().find(|p| p.id == *id) {
                let a = agent_info(p);
                println!("  └ {:<16} {}  ·  {}", p.id, p.context, a.expertise);
            }
        }
        println!();
    }
    println!("Sub-agents run only when the orchestrator calls them. Engine not connected (mock).");
    EXIT_OK
}

// ---------------------------------------------------------------- interactive shell (REPL)

struct TermStyle {
    enabled: bool,
}

impl TermStyle {
    fn detect() -> Self {
        let no_color = std::env::var_os("NO_COLOR").is_some();
        let tty = std::io::stdout().is_terminal();
        Self { enabled: tty && !no_color }
    }

    fn bold(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[1m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn dim(&self, text: &str) -> String {
        if self.enabled {
            format!("\x1b[2m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShellView {
    Home,
    Models,
    Orchestrator,
    Subagents,
}

fn print_shell_banner(st: &TermStyle) {
    let ver = env!("CARGO_PKG_VERSION");
    println!();
    println!("  ┌───┐");
    println!("  │ {} │  {} {}", st.bold("Q"), st.bold("Savant-Harness CLI"), st.dim(&format!("v{ver}")));
    println!("  └───┘  {}", st.dim(engine_status_text()));
    println!();
    println!(
        "  {} Models (12 AI models)   {} Orchestrator (6.4 only)   {} Subagents",
        st.bold("[1]"),
        st.bold("[2]"),
        st.bold("[3]")
    );
    println!(
        "  {}",
        st.dim("Commands: /connect  /status  /models  /models-live  /orchestrator  /subagents  /sub  /team  /crew  /peek  /ask  /howto  /help  /exit")
    );
    println!();
}

fn print_shell_help(st: &TermStyle) {
    println!("{}", st.bold("Savant-Harness CLI commands:"));
    println!("  /connect                     Connect to SubQ Savant 1.4 (hidden key input -> keyring)");
    println!("  /disconnect                  Remove stored SubQ API key from system keyring");
    println!("  /status                      Show connection state, masked key, and models");
    println!("  1 | /models                  Numbered list of the 12 Work AI models");
    println!("  /models-live                 Query GET /v1/models for live SubQ account models");
    println!("  2 | /orchestrator [model]    List the three 6.4 orchestrators (or select one)");
    println!("  3 | /subagents               List 6.3 / 6.2 / 6.1 sub-agents grouped by orchestrator");
    println!("  /sub [1|2|3 <model|off>]     Show or set a sub-agent slot (12 models or off)");
    println!("  /sub-effort <1|2|3> <level>  Set sub-agent slot effort (low | high | max)");
    println!("  /team [on|off|reset]         Toggle 6.4 team orchestration or reset to MASTER team");
    println!("  /crew                        List live herdr terminals via `hc ls`");
    println!("  /peek <terminal>             Read last 40 lines of a terminal via `hc read --lines 40`");
    println!("  /ask <terminal> <message>    Send a message via `hc send` (requires [y/N] confirmation)");
    println!("  /howto agents                Learn how orchestrators, sub-agents, and limits work");
    println!("  /howto terminals             Learn how herdr terminals (`hc`) and crew safety work");
    println!("  /use <model|1-12>            Switch active model");
    println!("  /effort <low|high|max>       Set reasoning effort (default: High; legacy light/medium accepted)");
    println!("  /info [model]                Show thinking capability, expertise, context, role");
    println!("  /usage                       Show session token, duration, and cost totals");
    println!("  /help                        Show this command list");
    println!("  /exit                        Quit Savant-Harness CLI");
    println!("  {}", st.dim("Type plain text to chat (6.4 runs live sub-agent team when /team on; 6.3/6.2/6.1 single call)."));
}

fn print_howto_agents(st: &TermStyle) {
    println!("{}", st.bold("How Sub-Agents & 6.4 Orchestration Work:"));
    for line in team::howto_agents_lines() {
        println!("  {line}");
    }
}

fn print_howto_terminals(st: &TermStyle) {
    println!("{}", st.bold("How Crew & Terminals (hc) Work:"));
    for line in crew::howto_terminals_lines() {
        println!("  {line}");
    }
}

fn print_models_live(st: &TermStyle) {
    match api::resolve_api_key() {
        Some((key, _)) => match api::verify_key(&key) {
            Ok(models) => {
                println!("{}", st.bold("Live SubQ Account Models (GET /v1/models):"));
                for m in &models {
                    println!("  • {m}");
                }
            }
            Err(e) => println!("error: {e}"),
        },
        None => {
            println!("Engine not connected (mock). Run /connect or set SUBQ_API_KEY to query /v1/models.");
        }
    }
}

fn print_shell_models(work: &[Profile], active_id: &str, st: &TermStyle) {
    println!("{}", st.bold("12 AI Models (Work · subq-savant-1.4):"));
    for (i, p) in work.iter().enumerate() {
        let mark = if p.id == active_id { "*" } else { " " };
        let orch = if p.discipline == "6.4" { "orchestrator" } else { "sub-agent" };
        println!(
            "  {mark} {:>2}. {:<17} {}  ·  {}",
            i + 1,
            p.id,
            p.context,
            st.dim(orch)
        );
    }
    println!("{}", st.dim("Select by number (1-12) or /use <model>."));
}

fn print_shell_orchestrators(work: &[Profile], active_id: &str, st: &TermStyle) {
    println!("{}", st.bold("Orchestrators (6.4 only):"));
    let orchs: Vec<&Profile> = work.iter().filter(|p| p.discipline == "6.4").collect();
    for (i, p) in orchs.iter().enumerate() {
        let mark = if p.id == active_id { "*" } else { " " };
        let info = agent_info(p);
        println!("  {mark} {}. {}  ·  {}", i + 1, st.bold(&p.id), info.expertise);
        println!("       team: {}", info.team.join(", "));
    }
    println!("{}", st.dim("Only 6.4 models can orchestrate. Select 1-3 or /use <model>."));
}

fn print_shell_subagents(work: &[Profile], st: &TermStyle) -> Vec<String> {
    println!("{}", st.bold("Subagents (grouped by 6.4 orchestrator):"));
    let mut order = Vec::with_capacity(9);
    let mut idx = 1usize;
    for o in work.iter().filter(|p| p.discipline == "6.4") {
        let o_info = agent_info(o);
        println!("  {}  ·  {}", st.bold(&o.id), st.dim(o_info.expertise));
        for id in o_info.team {
            if let Some(p) = work.iter().find(|x| x.id == *id) {
                let info = agent_info(p);
                println!("    {idx}. {:<17} {}  ·  {}", p.id, p.context, info.expertise);
                order.push(p.id.clone());
                idx += 1;
            }
        }
    }
    println!("{}", st.dim("Select 1-9 to inspect/use a sub-agent, or /info <model>."));
    order
}

fn print_shell_info(p: &Profile, st: &TermStyle) {
    let info = agent_info(p);
    println!("{}", st.bold(&p.id));
    println!("  Tier / group : {} ({})", p.discipline, p.group);
    println!("  Context      : {} (working budget; real window 4M)", p.context);
    println!("  Role         : {}{}", p.subtitle, if p.admiral { " (admiral)" } else { "" });
    println!("  Thinking     : {}", info.thinking);
    println!("  Expertise    : {}", info.expertise);
    if p.discipline == "6.4" {
        println!("  Orchestrator : yes — default team: {}", info.team.join(", "));
    } else {
        println!("  Orchestrator : no — Only 6.4 models can orchestrate");
    }
    println!("  Engine       : {}", engine_status_text());
}

fn print_delegation_trace(p: &Profile, st: &TermStyle, live: bool) {
    if p.discipline != "6.4" {
        if live {
            println!(
                "{}",
                st.dim("Note: Only 6.4 models can orchestrate — direct single call (no delegation).")
            );
        } else {
            println!(
                "{}",
                st.dim("Note: Only 6.4 models can orchestrate — direct mock reply (no sub-agent delegation).")
            );
        }
        return;
    }
    if live {
        println!(
            "{}",
            st.dim("Delegation trace · live multi-agent team (subq-savant-1.4):")
        );
    } else {
        println!("{}", st.dim("Delegation trace (mock · engine not connected):"));
    }
    match p.id.as_str() {
        "SUB-Q6.4-Savant" => {
            println!("  1. SUB-Q6.4-Savant -> surface problem, resources, and gaps");
            println!("  2. SUB-Q6.2-Vertex -> compare impacts, costs, and risks");
            println!("  3. SUB-Q6.2-Robust -> probe uncertainties and future risks");
            println!("  4. SUB-Q6.2-Zenith -> form justified solution decision");
            println!("  5. SUB-Q6.4-Savant -> audit evidence and resource sufficiency");
            println!("  6. [handoff if needed] -> SUB-Q6.4-Robust or SUB-Q6.4-Zenith");
        }
        "SUB-Q6.4-Robust" => {
            println!("  SUB-Q6.4-Robust -> SUB-Q6.3-Vertex -> SUB-Q6.3-Zenith -> SUB-Q6.3-Savant");
        }
        "SUB-Q6.4-Zenith" => {
            println!("  SUB-Q6.4-Zenith -> SUB-Q6.1-Savant -> SUB-Q6.1-Robust -> SUB-Q6.1-Vertex");
        }
        _ => {}
    }
}

fn resolve_work_model_arg<'a>(work: &'a [Profile], arg: &str) -> Option<&'a Profile> {
    let trimmed = arg.trim();
    if let Ok(n) = trimmed.parse::<usize>() {
        if n >= 1 && n <= work.len() {
            return Some(&work[n - 1]);
        }
    }
    work.iter().find(|p| p.id.eq_ignore_ascii_case(trimmed))
}

// ---------------------------------------------------------------- raw termios line editor

struct RawTermGuard {
    fd: libc::c_int,
    orig: libc::termios,
}

impl RawTermGuard {
    fn enter(fd: libc::c_int) -> std::io::Result<Self> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut raw = orig;
        raw.c_iflag &= !(libc::IXON | libc::ICRNL | libc::BRKINT | libc::INPCK | libc::ISTRIP);
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
        raw.c_cc[libc::VMIN] = 1;
        raw.c_cc[libc::VTIME] = 0;
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &raw) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Self { fd, orig })
    }
}

impl Drop for RawTermGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.orig);
        }
    }
}

enum ReadOutcome {
    Line(String),
    Cancelled,
    Eof,
}

const SHELL_COMMANDS: [&str; 21] = [
    "/connect",
    "/disconnect",
    "/status",
    "/models",
    "/models-live",
    "/orchestrator",
    "/subagents",
    "/sub",
    "/sub-effort",
    "/team",
    "/crew",
    "/peek",
    "/ask",
    "/do",
    "/howto",
    "/use",
    "/effort",
    "/info",
    "/usage",
    "/help",
    "/exit",
];

fn complete_input(buf: &mut Vec<char>, cursor: &mut usize, work: &[Profile]) -> Vec<String> {
    let text: String = buf.iter().collect();
    let mut matches: Vec<String> = Vec::new();
    let prefix_to_replace: &str;
    let lead: String;

    if let Some(rest) = text.strip_prefix("/use ") {
        lead = "/use ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for p in work {
            if p.id.to_ascii_lowercase().starts_with(&q) {
                matches.push(p.id.clone());
            }
        }
    } else if let Some(rest) = text.strip_prefix("/info ") {
        lead = "/info ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for p in work {
            if p.id.to_ascii_lowercase().starts_with(&q) {
                matches.push(p.id.clone());
            }
        }
    } else if let Some(rest) = text.strip_prefix("/orchestrator ") {
        lead = "/orchestrator ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for p in work.iter().filter(|p| p.discipline == "6.4") {
            if p.id.to_ascii_lowercase().starts_with(&q) {
                matches.push(p.id.clone());
            }
        }
    } else if let Some(rest) = text.strip_prefix("/effort ") {
        lead = "/effort ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for e in ["low", "high", "max"] {
            if e.starts_with(&q) {
                matches.push(e.to_string());
            }
        }
    } else if let Some(rest) = text.strip_prefix("/team ") {
        lead = "/team ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for opt in ["on", "off", "reset"] {
            if opt.starts_with(&q) {
                matches.push(opt.to_string());
            }
        }
    } else if let Some(rest) = text.strip_prefix("/howto ") {
        lead = "/howto ".to_string();
        prefix_to_replace = rest;
        let q = rest.to_ascii_lowercase();
        for topic in ["agents", "terminals"] {
            if topic.starts_with(&q) {
                matches.push(topic.to_string());
            }
        }
    } else if text.starts_with('/') && !text.contains(' ') {
        lead = String::new();
        prefix_to_replace = &text;
        let q = text.to_ascii_lowercase();
        for cmd in SHELL_COMMANDS {
            if cmd.starts_with(&q) {
                matches.push(cmd.to_string());
            }
        }
    } else {
        return matches;
    }

    if matches.is_empty() {
        return matches;
    }

    if matches.len() == 1 {
        let mut completed = format!("{lead}{}", matches[0]);
        if lead.is_empty()
            && matches!(matches[0].as_str(), "/use" | "/effort" | "/info")
        {
            completed.push(' ');
        }
        *buf = completed.chars().collect();
        *cursor = buf.len();
        return Vec::new();
    }

    // Extend to longest common prefix if longer than current input
    let first_chars: Vec<char> = matches[0].chars().collect();
    let mut lcp_len = first_chars.len();
    for m in &matches[1..] {
        let mc: Vec<char> = m.chars().collect();
        let mut k = 0;
        while k < lcp_len && k < mc.len() && first_chars[k].eq_ignore_ascii_case(&mc[k]) {
            k += 1;
        }
        lcp_len = k;
    }
    let lcp: String = first_chars[..lcp_len].iter().collect();
    if lcp.len() > prefix_to_replace.len() {
        let completed = format!("{lead}{lcp}");
        *buf = completed.chars().collect();
        *cursor = buf.len();
    }
    matches
}

fn redraw_prompt_line(prompt: &str, buf: &[char], cursor: usize) {
    let text: String = buf.iter().collect();
    let mut out = std::io::stdout().lock();
    let _ = write!(out, "\r{prompt}{text}\x1b[K");
    let back = buf.len().saturating_sub(cursor);
    if back > 0 {
        let _ = write!(out, "\x1b[{back}D");
    }
    let _ = out.flush();
}

fn read_byte<R: Read>(reader: &mut R) -> Option<u8> {
    let mut b = [0u8; 1];
    match reader.read(&mut b) {
        Ok(1) => Some(b[0]),
        _ => None,
    }
}

fn read_utf8_char<R: Read>(first: u8, reader: &mut R) -> Option<char> {
    let width = if first < 0x80 {
        1
    } else if (first & 0xE0) == 0xC0 {
        2
    } else if (first & 0xF0) == 0xE0 {
        3
    } else if (first & 0xF8) == 0xF0 {
        4
    } else {
        return None;
    };
    let mut bytes = [0u8; 4];
    bytes[0] = first;
    for slot in bytes.iter_mut().take(width).skip(1) {
        *slot = read_byte(reader)?;
    }
    std::str::from_utf8(&bytes[..width]).ok()?.chars().next()
}

fn read_tty_line(
    prompt: &str,
    history: &[String],
    work: &[Profile],
    st: &TermStyle,
) -> ReadOutcome {
    let stdin = std::io::stdin();
    let fd = stdin.as_raw_fd();
    let _guard = match RawTermGuard::enter(fd) {
        Ok(g) => g,
        Err(_) => {
            // Fallback to plain line reading if termios fails
            print!("{prompt}");
            let _ = std::io::stdout().flush();
            let mut s = String::new();
            return match stdin.read_line(&mut s) {
                Ok(0) | Err(_) => ReadOutcome::Eof,
                Ok(_) => ReadOutcome::Line(s),
            };
        }
    };

    let mut reader = stdin.lock();
    let mut buf: Vec<char> = Vec::new();
    let mut cursor: usize = 0;
    let mut hist_idx: Option<usize> = None;
    let mut saved_draft: Vec<char> = Vec::new();

    redraw_prompt_line(prompt, &buf, cursor);

    while let Some(b) = read_byte(&mut reader) {
        match b {
            b'\r' | b'\n' => {
                println!();
                return ReadOutcome::Line(buf.into_iter().collect());
            }
            0x03 => {
                // Ctrl+C: cancel current line, fresh prompt
                println!("^C");
                return ReadOutcome::Cancelled;
            }
            0x04 => {
                // Ctrl+D: exit on empty line, otherwise delete under cursor
                if buf.is_empty() {
                    println!();
                    return ReadOutcome::Eof;
                }
                if cursor < buf.len() {
                    buf.remove(cursor);
                    redraw_prompt_line(prompt, &buf, cursor);
                }
            }
            0x01 => {
                // Ctrl+A: Home
                cursor = 0;
                redraw_prompt_line(prompt, &buf, cursor);
            }
            0x05 => {
                // Ctrl+E: End
                cursor = buf.len();
                redraw_prompt_line(prompt, &buf, cursor);
            }
            0x15 => {
                // Ctrl+U: clear line
                buf.clear();
                cursor = 0;
                redraw_prompt_line(prompt, &buf, cursor);
            }
            0x0c => {
                // Ctrl+L: clear screen and redraw banner + prompt
                print!("\x1b[2J\x1b[H");
                let _ = std::io::stdout().flush();
                print_shell_banner(st);
                redraw_prompt_line(prompt, &buf, cursor);
            }
            0x7f | 0x08 => {
                // Backspace
                if cursor > 0 {
                    cursor -= 1;
                    buf.remove(cursor);
                    redraw_prompt_line(prompt, &buf, cursor);
                }
            }
            0x09 => {
                // Tab completion
                let suggestions = complete_input(&mut buf, &mut cursor, work);
                if !suggestions.is_empty() {
                    println!();
                    println!("  {}", suggestions.join("  "));
                }
                redraw_prompt_line(prompt, &buf, cursor);
            }
            0x1b => {
                // Escape sequence: parse CSI / SS3 and swallow unknown sequences
                let Some(next) = read_byte(&mut reader) else {
                    continue;
                };
                if next == b'[' {
                    let mut seq = Vec::new();
                    while let Some(c) = read_byte(&mut reader) {
                        seq.push(c);
                        if (0x40..=0x7e).contains(&c) || seq.len() > 16 {
                            break;
                        }
                    }
                    match seq.as_slice() {
                        b"D" => {
                            if cursor > 0 {
                                cursor -= 1;
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                        }
                        b"C" => {
                            if cursor < buf.len() {
                                cursor += 1;
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                        }
                        b"H" | b"1~" | b"7~" => {
                            cursor = 0;
                            redraw_prompt_line(prompt, &buf, cursor);
                        }
                        b"F" | b"4~" | b"8~" => {
                            cursor = buf.len();
                            redraw_prompt_line(prompt, &buf, cursor);
                        }
                        b"3~" => {
                            if cursor < buf.len() {
                                buf.remove(cursor);
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                        }
                        b"A" => {
                            // Up: older history entry
                            if !history.is_empty() {
                                let new_idx = match hist_idx {
                                    None => {
                                        saved_draft = buf.clone();
                                        history.len() - 1
                                    }
                                    Some(0) => 0,
                                    Some(i) => i - 1,
                                };
                                hist_idx = Some(new_idx);
                                buf = history[new_idx].chars().collect();
                                cursor = buf.len();
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                        }
                        b"B" => {
                            // Down: newer history entry or restore draft
                            if let Some(i) = hist_idx {
                                if i + 1 < history.len() {
                                    hist_idx = Some(i + 1);
                                    buf = history[i + 1].chars().collect();
                                } else {
                                    hist_idx = None;
                                    buf = saved_draft.clone();
                                }
                                cursor = buf.len();
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                        }
                        _ => {
                            // Swallow unknown CSI sequence
                        }
                    }
                } else if next == b'O' {
                    if let Some(c) = read_byte(&mut reader) {
                        match c {
                            b'D' if cursor > 0 => {
                                cursor -= 1;
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                            b'C' if cursor < buf.len() => {
                                cursor += 1;
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                            b'H' => {
                                cursor = 0;
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                            b'F' => {
                                cursor = buf.len();
                                redraw_prompt_line(prompt, &buf, cursor);
                            }
                            _ => {}
                        }
                    }
                }
            }
            c if c < 0x20 => {
                // Ignore other control characters
            }
            first => {
                if let Some(ch) = read_utf8_char(first, &mut reader) {
                    buf.insert(cursor, ch);
                    cursor += 1;
                    redraw_prompt_line(prompt, &buf, cursor);
                }
            }
        }
    }

    ReadOutcome::Eof
}

fn interactive_shell() -> u8 {
    let is_tty = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    if is_tty {
        return tui::run_tui();
    }
    let st = TermStyle::detect();
    let work = profiles("work");
    let pricing = load_pricing();
    let mut totals = SessionTotals::new(&pricing);
    let mut active = work[0].clone(); // SUB-Q6.4-Robust
    let mut eff_label: &'static str = "Max";
    let mut eff_api: &'static str = "max";
    let mut team_enabled: bool = true;
    let mut sub_team = team::SubTeam::master(&active.id);
    let mut view = ShellView::Home;
    let mut subagent_order: Vec<String> = Vec::new();
    let mut history: Vec<String> = Vec::new();
    let mut chat_history: Vec<api::ChatMessage> = Vec::new();

    print_shell_banner(&st);

    loop {
        let prompt = format!("{} › ", st.bold(&active.id));
        let line = if is_tty {
            match read_tty_line(&prompt, &history, &work, &st) {
                ReadOutcome::Line(l) => l,
                ReadOutcome::Cancelled => continue,
                ReadOutcome::Eof => break,
            }
        } else {
            print!("{prompt}");
            let _ = std::io::stdout().flush();
            let mut s = String::new();
            match std::io::stdin().read_line(&mut s) {
                Ok(0) | Err(_) => break,
                Ok(_) => s,
            }
        };
        let text = line.trim();
        sub_team.retarget(&active.id);
        if text.is_empty() {
            continue;
        }
        if history.last().map(|s| s.as_str()) != Some(text) {
            history.push(text.to_string());
        }
        if text == "/exit" || text == "/quit" {
            break;
        }
        if text == "/connect" {
            let _ = cmd_connect(!is_tty);
            continue;
        }
        if text == "/disconnect" {
            let _ = cmd_disconnect();
            continue;
        }
        if text == "/status" {
            let _ = cmd_status(false);
            continue;
        }
        if text == "/help" {
            print_shell_help(&st);
            view = ShellView::Home;
            continue;
        }
        if text == "/howto" || text == "/howto agents" {
            print_howto_agents(&st);
            view = ShellView::Home;
            continue;
        }
        if text == "/howto terminals" {
            print_howto_terminals(&st);
            view = ShellView::Home;
            continue;
        }
        if text == "/models-live" {
            print_models_live(&st);
            continue;
        }
        if text == "/crew" {
            match crew::hc_ls() {
                Ok(lines) => {
                    println!("{}", st.bold("Live Crew Terminals (hc ls):"));
                    for l in lines {
                        println!("  {l}");
                    }
                }
                Err(e) => println!("error: {e}"),
            }
            continue;
        }
        if text == "/peek" {
            println!("Usage: /peek <terminal>  (run /crew to list live terminals)");
            continue;
        }
        if let Some(arg) = text.strip_prefix("/peek ") {
            let target = arg.trim();
            match crew::hc_peek(target) {
                Ok(lines) => {
                    println!("{}", st.bold(&format!("Terminal {target} (last 40 lines):")));
                    for l in lines {
                        println!("  {l}");
                    }
                }
                Err(e) => println!("error: {e}"),
            }
            continue;
        }
        if text == "/do" {
            println!("Usage: /do <task>  (SubQ works in this folder; every write and command asks [y/N])");
            continue;
        }
        if let Some(task) = text.strip_prefix("/do ") {
            run_do_line(task.trim(), eff_api);
            continue;
        }
        if text == "/ask" {
            println!("Usage: /ask <terminal> <message>  (asks [y/N] confirmation before sending)");
            continue;
        }
        if let Some(rest) = text.strip_prefix("/ask ") {
            let Some((target, message)) = crew::parse_ask_args(rest) else {
                println!("Usage: /ask <terminal> <message>");
                continue;
            };
            print!("Send to {target}? [y/N] ");
            let _ = std::io::stdout().flush();
            let mut ans = String::new();
            let confirmed = match std::io::stdin().read_line(&mut ans) {
                Ok(n) if n > 0 => matches!(ans.trim().to_ascii_lowercase().as_str(), "y" | "yes"),
                _ => false,
            };
            if confirmed {
                match crew::hc_send(target, message) {
                    Ok(ok_msg) => println!("{ok_msg}"),
                    Err(e) => println!("error: {e}"),
                }
            } else {
                println!("Cancelled — nothing was sent to {target}.");
            }
            continue;
        }
        if text == "/subagents" {
            subagent_order = print_shell_subagents(&work, &st);
            view = ShellView::Subagents;
            continue;
        }
        if text == "/sub-effort" {
            println!("Usage: /sub-effort <1|2|3> <low|high|max>");
            continue;
        }
        if let Some(rest) = text.strip_prefix("/sub-effort ") {
            if active.discipline != "6.4" {
                println!("Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).");
                continue;
            }
            let Some((slot_str, lvl)) = rest.trim().split_once(char::is_whitespace) else {
                println!("Usage: /sub-effort <1|2|3> <low|high|max>");
                continue;
            };
            let slot = slot_str.trim().parse::<usize>().unwrap_or(0);
            match sub_team.set_effort(slot, lvl.trim()) {
                Ok(msg) => {
                    println!("{msg}");
                    println!("  {}", sub_team.status_summary(eff_label));
                }
                Err(e) => println!("error: {e}"),
            }
            continue;
        }
        if text == "/sub" {
            if active.discipline != "6.4" {
                println!("Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).");
                continue;
            }
            println!("Sub-agents for {}:", st.bold(&sub_team.orchestrator));
            for (i, s) in sub_team.slots.iter().enumerate() {
                match &s.model {
                    Some(m) => println!("  {}. {:<17} {}", i + 1, m, s.eff_label),
                    None => println!("  {}. Off", i + 1),
                }
            }
            println!("  {}", sub_team.status_summary(eff_label));
            continue;
        }
        if let Some(rest) = text.strip_prefix("/sub ") {
            if active.discipline != "6.4" {
                println!("Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).");
                continue;
            }
            let Some((slot_str, val)) = rest.trim().split_once(char::is_whitespace) else {
                println!("Usage: /sub <1|2|3> <model|off>");
                continue;
            };
            let slot = slot_str.trim().parse::<usize>().unwrap_or(0);
            match sub_team.set_model(slot, val.trim(), &work) {
                Ok(msg) => {
                    println!("{msg}");
                    println!("  {}", sub_team.status_summary(eff_label));
                }
                Err(e) => println!("error: {e}"),
            }
            continue;
        }
        if text == "/team" {
            let state_str = if team_enabled { "on" } else { "off" };
            let seq = team::orchestrator_sequence(&active.id);
            println!("Team orchestration: {} (active model: {})", st.bold(state_str), active.id);
            if !seq.is_empty() {
                println!("  Team order: {}", seq.join(" -> "));
                println!("  {}", sub_team.status_summary(eff_label));
            } else {
                println!("  Note: Only 6.4 models can orchestrate.");
                println!("  {}", team::single_summary(&active.id, eff_label));
            }
            continue;
        }
        if let Some(arg) = text.strip_prefix("/team ") {
            match arg.trim().to_ascii_lowercase().as_str() {
                "on" => {
                    team_enabled = true;
                    println!("Team orchestration -> {}", st.bold("on"));
                }
                "off" => {
                    team_enabled = false;
                    println!("Team orchestration -> {} (single call mode)", st.bold("off"));
                }
                "reset" => {
                    if active.discipline != "6.4" {
                        println!("Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).");
                    } else {
                        sub_team.reset();
                        println!(
                            "Team reset to MASTER · {}",
                            sub_team.status_summary(eff_label)
                        );
                    }
                }
                _ => println!(
                    "Unknown option '{}' (expected /team on | /team off | /team reset).",
                    arg.trim()
                ),
            }
            continue;
        }
        if text == "/models" {
            print_shell_models(&work, &active.id, &st);
            view = ShellView::Models;
            continue;
        }
        if text == "/orchestrator" || text == "/orchestrators" {
            print_shell_orchestrators(&work, &active.id, &st);
            view = ShellView::Orchestrator;
            continue;
        }
        if let Some(arg) = text.strip_prefix("/orchestrator ").or_else(|| text.strip_prefix("/orchestrators ")) {
            let orchs: Vec<&Profile> = work.iter().filter(|p| p.discipline == "6.4").collect();
            let chosen = arg
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|n| if n >= 1 && n <= orchs.len() { Some(orchs[n - 1]) } else { None })
                .or_else(|| orchs.iter().copied().find(|p| p.id.eq_ignore_ascii_case(arg.trim())));
            match chosen {
                Some(p) => {
                    active = p.clone();
                    let info = agent_info(&active);
                    println!("Active orchestrator -> {} ({})", st.bold(&active.id), info.expertise);
                    println!("  Default sub-agent team: {}", info.team.join(", "));
                    view = ShellView::Home;
                }
                None => {
                    if resolve_work_model_arg(&work, arg).is_some() {
                        println!("Only 6.4 models can orchestrate.");
                    } else {
                        println!("Unknown orchestrator '{}'. Use /orchestrator to list the three 6.4 orchestrators.", arg.trim());
                    }
                }
            }
            continue;
        }
        if let Some(arg) = text.strip_prefix("/use ") {
            match resolve_work_model_arg(&work, arg) {
                Some(p) => {
                    active = p.clone();
                    println!("Active model -> {} ({} · Effort {})", st.bold(&active.id), active.context, eff_label);
                    if active.discipline == "6.4" {
                        println!("  Default sub-agent team: {}", agent_info(&active).team.join(", "));
                    } else {
                        println!("  Note: Only 6.4 models can orchestrate.");
                    }
                    view = ShellView::Home;
                }
                None => {
                    println!("Unknown model '{}'. Use /models for the 12 Work models.", arg.trim());
                }
            }
            continue;
        }
        if text == "/usage" {
            print_session_usage(&totals);
            continue;
        }
        if let Some(arg) = text.strip_prefix("/effort ") {
            match effort_label(arg.trim()) {
                Some((l, r)) => {
                    eff_label = l;
                    eff_api = r;
                    println!("Effort -> {eff_label} (reasoning_effort: {eff_api})");
                }
                None => println!("Unknown effort '{}' (expected low|high|max).", arg.trim()),
            }
            continue;
        }
        if text == "/info" {
            print_shell_info(&active, &st);
            continue;
        }
        if let Some(arg) = text.strip_prefix("/info ") {
            match resolve_work_model_arg(&work, arg) {
                Some(p) => print_shell_info(p, &st),
                None => println!("Unknown model '{}'. Use /models for the 12 Work models.", arg.trim()),
            }
            continue;
        }
        if text.starts_with('/') {
            println!("Unknown command '{text}'. Type /help for available commands.");
            continue;
        }

        // Numeric selection based on current shell view
        if let Ok(num) = text.parse::<usize>() {
            match view {
                ShellView::Home => match num {
                    1 => {
                        print_shell_models(&work, &active.id, &st);
                        view = ShellView::Models;
                        continue;
                    }
                    2 => {
                        print_shell_orchestrators(&work, &active.id, &st);
                        view = ShellView::Orchestrator;
                        continue;
                    }
                    3 => {
                        subagent_order = print_shell_subagents(&work, &st);
                        view = ShellView::Subagents;
                        continue;
                    }
                    _ => {}
                },
                ShellView::Models => {
                    if num >= 1 && num <= work.len() {
                        active = work[num - 1].clone();
                        println!("Active model -> {} ({} · Effort {})", st.bold(&active.id), active.context, eff_label);
                        if active.discipline == "6.4" {
                            println!("  Default sub-agent team: {}", agent_info(&active).team.join(", "));
                        } else {
                            println!("  Note: Only 6.4 models can orchestrate.");
                        }
                        view = ShellView::Home;
                        continue;
                    }
                }
                ShellView::Orchestrator => {
                    let orchs: Vec<&Profile> = work.iter().filter(|p| p.discipline == "6.4").collect();
                    if num >= 1 && num <= orchs.len() {
                        active = orchs[num - 1].clone();
                        let info = agent_info(&active);
                        println!("Active orchestrator -> {} ({})", st.bold(&active.id), info.expertise);
                        println!("  Default sub-agent team: {}", info.team.join(", "));
                        view = ShellView::Home;
                        continue;
                    }
                }
                ShellView::Subagents => {
                    if num >= 1 && num <= subagent_order.len() {
                        if let Some(p) = work.iter().find(|x| x.id == subagent_order[num - 1]) {
                            active = p.clone();
                            println!("Active model -> {} ({} · Effort {})", st.bold(&active.id), active.context, eff_label);
                            println!("  Note: Only 6.4 models can orchestrate.");
                            view = ShellView::Home;
                            continue;
                        }
                    }
                }
            }
        }

        // Plain text -> 6.4 multi-agent orchestration when /team on, else direct single call
        sub_team.retarget(&active.id);
        let live = engine_live();
        let active_subs = sub_team.active();
        if active.discipline == "6.4" && team_enabled && !active_subs.is_empty() {
            if sub_team.is_master() {
                print_delegation_trace(&active, &st, live);
            } else {
                println!("{}", st.dim(&format!("Team: {}", sub_team.status_summary(eff_label))));
            }
            let run = team::run_orchestrated_team(
                &active,
                &work,
                eff_label,
                eff_api,
                &active_subs,
                &chat_history,
                text,
                totals.context_tokens,
                &pricing,
                |ev| match ev {
                    team::StepEvent::Started { agent, phase } => {
                        println!("▸ {agent} … working ({phase})");
                        let _ = std::io::stdout().flush();
                    }
                    team::StepEvent::Finished {
                        agent,
                        phase,
                        duration_ms,
                        total_tokens,
                        is_mock,
                    } => {
                        let secs = (duration_ms as f64) / 1000.0;
                        let tag = if is_mock { " · mock" } else { "" };
                        println!(
                            "  ✓ {agent} ({phase}) · {secs:.2} s · {total_tokens} tok{tag}"
                        );
                    }
                    team::StepEvent::Failed {
                        agent,
                        phase,
                        duration_ms,
                        error,
                    } => {
                        let secs = (duration_ms as f64) / 1000.0;
                        println!("  ✗ {agent} ({phase}) · failed ({secs:.2} s): {error}");
                    }
                },
            );
            if run.is_live {
                chat_history.push(api::ChatMessage {
                    role: "user".into(),
                    content: text.to_string(),
                });
                chat_history.push(api::ChatMessage {
                    role: "assistant".into(),
                    content: run.final_reply.clone(),
                });
            }
            totals.record(&run.aggregate_metrics);
            log_usage("repl-team", &active.id, eff_label, &run.aggregate_metrics);
            println!("{}", run.final_reply);
            println!("{}", st.dim(&run.summary_line()));
        } else {
            if active.discipline == "6.4" && team_enabled && active_subs.is_empty() {
                println!("{}", st.dim("All sub-agents are Off — single orchestrator call."));
            } else if active.discipline == "6.4" && !team_enabled {
                println!(
                    "{}",
                    st.dim("Team orchestration is OFF (/team on to enable) — single call.")
                );
            } else {
                print_delegation_trace(&active, &st, live);
            }
            match send_chat_or_mock(
                "work",
                &active,
                eff_label,
                eff_api,
                &chat_history,
                text,
                totals.context_tokens,
                &pricing,
            ) {
                Ok((reply, metrics, is_live)) => {
                    if is_live {
                        chat_history.push(api::ChatMessage {
                            role: "user".into(),
                            content: text.to_string(),
                        });
                        chat_history.push(api::ChatMessage {
                            role: "assistant".into(),
                            content: reply.clone(),
                        });
                    }
                    totals.record(&metrics);
                    log_usage("repl", &active.id, eff_label, &metrics);
                    println!("{reply}");
                    println!("{}", st.dim(&metrics.format_line()));
                }
                Err(e) => println!("error: {e}"),
            }
        }
    }

    EXIT_OK
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let code = match cli.command {
        None => interactive_shell(),
        Some(Command::Connect { stdin }) => cmd_connect(stdin),
        Some(Command::Disconnect) => cmd_disconnect(),
        Some(Command::Status { json }) => cmd_status(json),
        Some(Command::Models { area, details, json }) => cmd_models(Some(area.unwrap_or_else(|| "work".into())), details, json),
        Some(Command::Agents { tier, json, action }) => cmd_agents(tier, json, action),
        Some(Command::Orchestrator { name: Some(n), json, .. }) => cmd_agents_show(&n, json),
        Some(Command::Orchestrator { name: None, tier, json }) => cmd_orchestrators(tier, json),
        Some(Command::Subagents { name: Some(n), json, .. }) => cmd_agents_show(&n, json),
        Some(Command::Subagents { name: None, orchestrator, json }) => cmd_subagents(orchestrator, json),
        Some(Command::Chat { model, effort, prompt }) => cmd_chat(model, effort, prompt),
        Some(Command::Work { model, effort, task }) => cmd_work(model, effort, task),
        Some(Command::Usage { json }) => cmd_usage(json),
        Some(Command::Doctor { json }) => cmd_doctor(json),
    };
    ExitCode::from(code)
}

#[cfg(test)]
mod editor_tests {
    use super::*;

    #[test]
    fn tab_completes_commands_and_models() {
        let work = profiles("work");

        let mut buf: Vec<char> = "/mod".chars().collect();
        let mut cursor = buf.len();
        let rem = complete_input(&mut buf, &mut cursor, &work);
        assert_eq!(rem, vec!["/models", "/models-live"]);
        assert_eq!(buf.iter().collect::<String>(), "/models");
        assert_eq!(cursor, 7);

        let mut buf: Vec<char> = "/cr".chars().collect();
        let mut cursor = buf.len();
        let rem = complete_input(&mut buf, &mut cursor, &work);
        assert!(rem.is_empty());
        assert_eq!(buf.iter().collect::<String>(), "/crew");
        assert_eq!(cursor, 5);

        let mut buf: Vec<char> = "/use SUB-Q6.4-Sav".chars().collect();
        let mut cursor = buf.len();
        let rem = complete_input(&mut buf, &mut cursor, &work);
        assert!(rem.is_empty());
        assert_eq!(buf.iter().collect::<String>(), "/use SUB-Q6.4-Savant");

        let mut buf: Vec<char> = "/orchestrator SUB-Q6.3".chars().collect();
        let mut cursor = buf.len();
        let rem = complete_input(&mut buf, &mut cursor, &work);
        assert!(rem.is_empty());
        assert_eq!(buf.iter().collect::<String>(), "/orchestrator SUB-Q6.3");
    }

    #[test]
    fn utf8_char_reader_handles_multibyte() {
        let sample = "ğüşİöç";
        let bytes = sample.as_bytes();
        let mut slice = bytes;
        let mut decoded = String::new();
        while let Some(b) = read_byte(&mut slice) {
            if let Some(ch) = read_utf8_char(b, &mut slice) {
                decoded.push(ch);
            }
        }
        assert_eq!(decoded, sample);
    }
}
