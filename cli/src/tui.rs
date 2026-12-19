//! Full-screen alternate-buffer TUI for `subq` (TTY only; pure std + libc).

use std::fmt::Write as FmtWrite;
use std::io::Write;
use std::os::fd::AsRawFd;

use crate::{
    agent, agent_info, api, complete_input, crew, effort_label, format_cost, load_pricing, log_usage,
    profiles, read_byte, read_utf8_char, resolve_work_model_arg, send_chat_or_mock, team, Pricing,
    Profile, SessionTotals, EXIT_OK,
};

// ---------------------------------------------------------------- terminal guard & sizing

struct TuiGuard {
    fd: libc::c_int,
    orig: libc::termios,
}

impl TuiGuard {
    fn enter(fd: libc::c_int) -> std::io::Result<Self> {
        let mut orig: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut orig) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut raw = orig;
        raw.c_iflag &= !(libc::IXON | libc::ICRNL | libc::BRKINT | libc::INPCK | libc::ISTRIP);
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
        // Non-blocking 100ms timeout so resize (TIOCGWINSZ) redraws smoothly even while idle
        raw.c_cc[libc::VMIN] = 0;
        raw.c_cc[libc::VTIME] = 1;
        if unsafe { libc::tcsetattr(fd, libc::TCSAFLUSH, &raw) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut out = std::io::stdout().lock();
        let _ = write!(out, "\x1b[?1049h\x1b[2J\x1b[H");
        let _ = out.flush();
        Ok(Self { fd, orig })
    }
}

impl Drop for TuiGuard {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(self.fd, libc::TCSAFLUSH, &self.orig);
        }
        let mut out = std::io::stdout().lock();
        let _ = write!(out, "\x1b[?25h\x1b[0m\x1b[?1049l");
        let _ = out.flush();
    }
}

pub fn term_size() -> (usize, usize) {
    let mut ws: libc::winsize = unsafe { std::mem::zeroed() };
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) } == 0;
    if ok && ws.ws_col > 0 && ws.ws_row > 0 {
        ((ws.ws_col as usize).max(40), (ws.ws_row as usize).max(12))
    } else {
        (80, 24)
    }
}

// ---------------------------------------------------------------- layout & styling

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub cols: usize,
    pub rows: usize,
    pub chat_top: usize,    // 1-based inclusive
    pub chat_bottom: usize, // 1-based inclusive
    pub overlay_top: usize, // 1-based inclusive (0 if no overlay)
    pub overlay_height: usize,
    pub input_top: usize,   // 3-row framed box: input_top ..= input_top+2
    pub status_row: usize,  // last row
}

pub fn compute_layout(cols: usize, rows: usize, desired_overlay_rows: usize) -> Layout {
    let cols = cols.max(40);
    let rows = rows.max(12);
    let status_row = rows;
    let input_top = rows.saturating_sub(3); // 3 rows: top border, input line, bottom border
    let chat_top = 3; // row 1 header, row 2 divider
    let avail = input_top.saturating_sub(chat_top);
    let overlay_height = desired_overlay_rows.min(avail.saturating_sub(2));
    let overlay_top = if overlay_height > 0 {
        input_top - overlay_height
    } else {
        0
    };
    let chat_bottom = if overlay_height > 0 {
        overlay_top.saturating_sub(1)
    } else {
        input_top.saturating_sub(1)
    };
    Layout {
        cols,
        rows,
        chat_top,
        chat_bottom,
        overlay_top,
        overlay_height,
        input_top,
        status_row,
    }
}

#[derive(Clone, Copy)]
enum LineStyle {
    Normal,
    Bold,
    Dim,
    User,
    CardBorder,
}

#[derive(Clone)]
struct StyledLine {
    text: String,
    style: LineStyle,
}

#[derive(Clone, Copy)]
pub struct CmdSpec {
    pub name: &'static str,
    pub desc: &'static str,
}

pub const TUI_COMMANDS: [CmdSpec; 22] = [
    CmdSpec { name: "/connect", desc: "Connect SubQ API key (hidden input -> keyring)" },
    CmdSpec { name: "/disconnect", desc: "Remove stored SubQ API key from keyring" },
    CmdSpec { name: "/status", desc: "Show connection status, masked key & models" },
    CmdSpec { name: "/models", desc: "List 12 Work AI models & open Team/Model picker" },
    CmdSpec { name: "/models-live", desc: "Query GET /v1/models for live account models" },
    CmdSpec { name: "/orchestrator", desc: "List 6.4 orchestrators & teams" },
    CmdSpec { name: "/subagents", desc: "List 6.3 / 6.2 / 6.1 sub-agents" },
    CmdSpec { name: "/sub", desc: "Set sub-agent slot: /sub 1|2|3 <model|off>" },
    CmdSpec { name: "/sub-effort", desc: "Set sub-agent effort: /sub-effort 1|2|3 low|high|max" },
    CmdSpec { name: "/team", desc: "Toggle 6.4 team orchestration: on | off | reset" },
    CmdSpec { name: "/crew", desc: "List live herdr terminals via `hc ls`" },
    CmdSpec { name: "/peek", desc: "Read last 40 lines of a terminal: /peek <t>" },
    CmdSpec { name: "/do", desc: "SubQ works in this folder (asks [y/N] before writes/commands): /do <task>" },
    CmdSpec { name: "/ask", desc: "Send to a terminal (with [y/N] confirm): /ask <t> <msg>" },
    CmdSpec { name: "/howto", desc: "Guides: /howto agents | /howto terminals" },
    CmdSpec { name: "/use", desc: "Open Team & Model picker (or /use <model>)" },
    CmdSpec { name: "/effort", desc: "Set effort: low | high | max" },
    CmdSpec { name: "/info", desc: "Inspect active or named model" },
    CmdSpec { name: "/usage", desc: "Show session token, duration, and cost totals" },
    CmdSpec { name: "/clear", desc: "Clear conversation area" },
    CmdSpec { name: "/help", desc: "Show commands and shortcuts" },
    CmdSpec { name: "/exit", desc: "Exit Savant-Harness CLI" },
];

pub fn filter_commands(input: &str) -> Vec<CmdSpec> {
    let trimmed = input.trim_start();
    if !trimmed.starts_with('/') || trimmed.contains(' ') {
        return Vec::new();
    }
    let q = trimmed.to_ascii_lowercase();
    TUI_COMMANDS
        .iter()
        .copied()
        .filter(|c| c.name.starts_with(&q))
        .collect()
}

pub fn approx_tokens(text: &str) -> usize {
    if text.is_empty() {
        0
    } else {
        text.chars().count().div_ceil(4)
    }
}

pub fn wrap_text(text: &str, max_width: usize) -> Vec<String> {
    let w = max_width.max(8);
    let mut out = Vec::new();
    for raw in text.split('\n') {
        if raw.is_empty() {
            out.push(String::new());
            continue;
        }
        let chars: Vec<char> = raw.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let end = (i + w).min(chars.len());
            if end < chars.len() {
                // Prefer breaking at a space within the slice
                let mut break_at = end;
                for j in (i + 1..end).rev() {
                    if chars[j] == ' ' {
                        break_at = j;
                        break;
                    }
                }
                if break_at > i + w / 3 && break_at < end {
                    out.push(chars[i..break_at].iter().collect());
                    i = break_at + 1;
                    continue;
                }
            }
            out.push(chars[i..end].iter().collect());
            i = end;
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else if max_chars <= 1 {
        s.chars().take(max_chars).collect()
    } else {
        let mut out: String = s.chars().take(max_chars - 1).collect();
        out.push('…');
        out
    }
}

fn pad_right(s: &str, width: usize) -> String {
    let t = truncate_chars(s, width);
    let len = t.chars().count();
    if len >= width {
        t
    } else {
        format!("{t}{}", " ".repeat(width - len))
    }
}

// ---------------------------------------------------------------- TUI state & rendering

struct TuiApp {
    work: Vec<Profile>,
    active: Profile,
    eff_label: &'static str,
    eff_api: &'static str,
    no_color: bool,
    connected: bool,
    team_enabled: bool,
    sub_team: team::SubTeam,

    lines: Vec<StyledLine>,
    chat_history: Vec<api::ChatMessage>,
    scroll_offset: usize, // lines scrolled UP from bottom (0 = pinned to latest)
    pricing: Pricing,
    totals: SessionTotals,

    buf: Vec<char>,
    cursor: usize,
    history: Vec<String>,
    hist_idx: Option<usize>,
    saved_draft: Vec<char>,

    // Overlays & modes
    cmd_menu_idx: usize,
    cmd_menu_dismissed: bool,
    team_picker: Option<team::TeamDraft>,
    secret_input_mode: bool,
    pending_ask: Option<(String, String)>,
    agent: Option<agent::AgentSession>,
    agent_pending: Option<agent::PendingCall>,
}

impl TuiApp {
    fn new() -> Self {
        let work = profiles("work");
        let active = work[0].clone(); // SUB-Q6.4-Robust
        let sub_team = team::SubTeam::master(&active.id);
        let no_color = std::env::var_os("NO_COLOR").is_some();
        let connected = crate::engine_live();
        let pricing = load_pricing();
        let totals = SessionTotals::new(&pricing);
        let mut app = Self {
            work,
            active,
            eff_label: "Max",
            eff_api: "max",
            no_color,
            connected,
            team_enabled: true,
            sub_team,
            lines: Vec::new(),
            chat_history: Vec::new(),
            scroll_offset: 0,
            pricing,
            totals,
            buf: Vec::new(),
            cursor: 0,
            history: Vec::new(),
            hist_idx: None,
            saved_draft: Vec::new(),
            cmd_menu_idx: 0,
            cmd_menu_dismissed: false,
            team_picker: None,
            secret_input_mode: false,
            pending_ask: None,
            agent: None,
            agent_pending: None,
        };
        app.push_welcome();
        app
    }

    fn open_team_picker(&mut self) {
        self.team_picker = Some(team::TeamDraft::new(
            &self.work,
            &self.active.id,
            self.team_enabled,
            self.eff_label,
            self.eff_api,
            &self.sub_team,
        ));
    }

    fn push(&mut self, style: LineStyle, text: impl Into<String>) {
        self.lines.push(StyledLine {
            text: text.into(),
            style,
        });
    }

    fn push_blank(&mut self) {
        self.lines.push(StyledLine {
            text: String::new(),
            style: LineStyle::Normal,
        });
    }

    fn push_welcome(&mut self) {
        self.push(LineStyle::CardBorder, "┌───┐");
        self.push(
            LineStyle::Bold,
            format!("│ Q │  Savant-Harness CLI v{}", env!("CARGO_PKG_VERSION")),
        );
        self.push(
            LineStyle::Dim,
            crate::engine_status_text(),
        );
        self.push_blank();
        if self.connected {
            self.push(
                LineStyle::Dim,
                "Engine connected. Type a prompt to chat with subq-savant-1.4, or press '/' for commands.",
            );
        } else {
            self.push(
                LineStyle::Dim,
                "Type a prompt to run the local mock chain, /connect to link your SubQ API key, or '/' for commands.",
            );
        }
        self.push(
            LineStyle::Dim,
            "Use /use to switch among the 12 models, /orchestrator for 6.4 teams, PgUp/PgDn to scroll.",
        );
        self.push_blank();
    }

    fn push_table_card(&mut self, title: &str, rows: &[String], footer: Option<&str>) {
        let inner = rows
            .iter()
            .map(|r| r.chars().count())
            .chain(std::iter::once(title.chars().count() + 2))
            .chain(footer.map(|f| f.chars().count()))
            .max()
            .unwrap_or(40)
            .clamp(44, 96);
        let top_bar = format!(
            "┌─ {} {}┐",
            title,
            "─".repeat(inner.saturating_sub(title.chars().count() + 1))
        );
        self.push(LineStyle::CardBorder, top_bar);
        for r in rows {
            self.push(LineStyle::Normal, format!("│ {} │", pad_right(r, inner)));
        }
        if let Some(f) = footer {
            self.push(LineStyle::CardBorder, format!("├{}┤", "─".repeat(inner + 2)));
            self.push(LineStyle::Dim, format!("│ {} │", pad_right(f, inner)));
        }
        self.push(LineStyle::CardBorder, format!("└{}┘", "─".repeat(inner + 2)));
        self.push_blank();
    }

    fn cmd_models_card(&mut self) {
        let mut rows = Vec::with_capacity(self.work.len());
        for (i, p) in self.work.iter().enumerate() {
            let mark = if p.id == self.active.id { "●" } else { " " };
            let tag = if p.discipline == "6.4" {
                "orchestrator"
            } else {
                "sub-agent"
            };
            rows.push(format!(
                "{mark} {:>2}. {:<17} {:<3} · {}",
                i + 1,
                p.id,
                p.context,
                tag
            ));
        }
        self.push_table_card(
            "12 AI Models (Work · subq-savant-1.4)",
            &rows,
            Some("Use /use (picker) or /use <model> to switch active model."),
        );
    }

    fn cmd_orchestrator_card(&mut self) {
        let mut rows = Vec::new();
        for (i, p) in self.work.iter().filter(|p| p.discipline == "6.4").enumerate() {
            let mark = if p.id == self.active.id { "●" } else { " " };
            let info = agent_info(p);
            rows.push(format!("{mark} {}. {:<16} · {}", i + 1, p.id, info.expertise));
            rows.push(format!("     team: {}", info.team.join(", ")));
        }
        self.push_table_card(
            "Orchestrators (6.4 only)",
            &rows,
            Some("Only 6.4 models can orchestrate. 6.3 / 6.2 / 6.1 are locked."),
        );
    }

    fn cmd_subagents_card(&mut self) {
        let mut rows = Vec::new();
        for o in self.work.iter().filter(|p| p.discipline == "6.4") {
            let o_info = agent_info(o);
            rows.push(format!("{} · {}", o.id, o_info.expertise));
            for id in o_info.team {
                if let Some(p) = self.work.iter().find(|x| x.id == *id) {
                    let info = agent_info(p);
                    rows.push(format!("  └ {:<16} {:<3} · {}", p.id, p.context, info.expertise));
                }
            }
        }
        self.push_table_card(
            "Subagents (grouped by 6.4 orchestrator)",
            &rows,
            Some("Sub-agents run only when invoked by a 6.4 orchestrator."),
        );
    }

    fn cmd_info_card(&mut self, p: &Profile) {
        let info = agent_info(p);
        let orch = if p.discipline == "6.4" {
            format!("yes — team: {}", info.team.join(", "))
        } else {
            "no — Only 6.4 models can orchestrate".to_string()
        };
        let rows = vec![
            format!("Tier / group : {} ({})", p.discipline, p.group),
            format!("Context      : {} (working budget; real window 4M)", p.context),
            format!(
                "Role         : {}{}",
                p.subtitle,
                if p.admiral { " (admiral)" } else { "" }
            ),
            format!("Thinking     : {}", info.thinking),
            format!("Expertise    : {}", info.expertise),
            format!("Orchestrator : {orch}"),
            format!("Engine       : {}", crate::engine_status_text()),
        ];
        self.push_table_card(&p.id, &rows, None);
    }

    fn cmd_help_card(&mut self) {
        let rows: Vec<String> = TUI_COMMANDS
            .iter()
            .map(|c| format!("{:<15} {}", c.name, c.desc))
            .collect();
        self.push_table_card(
            "Commands & Keys",
            &rows,
            Some("Keys: ←/→ Home/End Backspace/Del · ↑/↓ history · PgUp/PgDn scroll · Tab complete · Ctrl+L clear"),
        );
    }

    fn cmd_usage_card(&mut self) {
        let rows = vec![
            format!("Requests   : {}", self.totals.requests),
            format!("Input      : {} tok", self.totals.tok_in),
            format!("Cache      : {} tok", self.totals.tok_cache),
            format!("Output     : {} tok", self.totals.tok_out),
            format!("Reasoning  : {} tok", self.totals.tok_reason),
            format!("Total      : {} tok", self.totals.total_tokens),
            format!("Duration   : {}", self.totals.duration_summary()),
            format!(
                "Cost       : {}",
                format_cost(self.totals.cost_usd, self.totals.price_configured)
            ),
        ];
        let title = if self.totals.any_live && !self.totals.any_mock {
            "Session Usage (live SubQ API usage)"
        } else if self.totals.any_live && self.totals.any_mock {
            "Session Usage (mixed live + mock)"
        } else {
            "Session Usage (approx ~4 chars = 1 token)"
        };
        self.push_table_card(
            title,
            &rows,
            Some("Duration is real elapsed time. SubQ default pricing: $0.10 in / $0.01 cache / $0.50 out per 1M."),
        );
    }

    fn cmd_do(&mut self, task: &str) {
        if self.agent.is_some() {
            self.push(LineStyle::Bold, "A /do task is already waiting for your y/N.");
            self.push_blank();
            return;
        }
        if api::resolve_api_key().is_none() {
            self.push(LineStyle::Bold, "Not connected. Run /connect first (tools need the live engine).");
            self.push_blank();
            return;
        }
        let Ok(root) = std::env::current_dir() else {
            self.push(LineStyle::Bold, "error: cannot read the current folder.");
            self.push_blank();
            return;
        };
        self.push(LineStyle::Dim, format!("Project folder: {}", root.display()));
        self.agent = Some(agent::AgentSession::new(root, task));
        self.agent_drive();
    }

    fn agent_drive(&mut self) {
        let Some((key, _)) = api::resolve_api_key() else {
            self.push(LineStyle::Bold, "error: key not found.");
            self.agent = None;
            return;
        };
        self.push(LineStyle::Dim, "SubQ is working…");
        self.scroll_offset = 0;
        let (c, r) = term_size();
        self.render(c, r);
        let effort = self.eff_api;
        let Some(mut s) = self.agent.take() else { return };
        match s.advance(&key, effort) {
            Ok(agent::Next::Final(text)) => {
                for l in text.lines() {
                    self.push(LineStyle::Normal, l.to_string());
                }
                let u = &s.usage;
                self.push(
                    LineStyle::Dim,
                    format!("task usage: in {} · cache {} · out {} · reasoning {} · total {} tok", u.prompt_tokens, u.cached_tokens, u.completion_tokens, u.reasoning_tokens, u.total_tokens),
                );
                self.push_blank();
            }
            Ok(agent::Next::NeedApproval(call)) => {
                self.push(LineStyle::Bold, format!("SubQ wants to {}", call.describe()));
                if call.name == "write_file" {
                    let content = call.args["content"].as_str().unwrap_or("");
                    for l in content.lines().take(12) {
                        self.push(LineStyle::Dim, format!("  | {l}"));
                    }
                    if content.lines().count() > 12 {
                        self.push(LineStyle::Dim, "  | […]");
                    }
                }
                self.push(LineStyle::Dim, "Type y + Enter to allow, or Enter/Esc to deny.");
                self.push_blank();
                self.agent_pending = Some(call);
                self.agent = Some(s);
            }
            Err(e) => {
                self.push(LineStyle::Bold, format!("error: {e}"));
                s.cancel();
                self.push_blank();
            }
        }
        self.scroll_offset = 0;
    }

    fn agent_answer(&mut self, approve: bool) {
        self.agent_pending = None;
        if let Some(s) = self.agent.as_mut() {
            let shown = s.resolve(approve);
            let first = shown.lines().next().unwrap_or("").to_string();
            self.push(LineStyle::Dim, if approve { format!("done: {first}") } else { "denied".to_string() });
        }
        self.agent_drive();
    }

    fn cmd_status_card(&mut self) {
        match api::resolve_api_key() {
            Some((key, source)) => {
                self.connected = true;
                let masked = api::mask_key(&key);
                let mut rows = vec![
                    format!("Status : Engine connected · {}", api::ENGINE_MODEL),
                    format!("Key    : {} ({})", masked, source.label()),
                ];
                match api::verify_key(&key) {
                    Ok(models) => rows.push(format!("Models : {}", models.join(", "))),
                    Err(e) => rows.push(format!("Check  : {e}")),
                }
                self.push_table_card(
                    "Connection Status",
                    &rows,
                    Some("Use /disconnect to remove the stored keyring key."),
                );
            }
            None => {
                self.connected = false;
                let rows = vec![
                    "Status : Engine not connected (mock)".to_string(),
                    "Key    : none".to_string(),
                    "Models : local mock catalog (12 Work profiles)".to_string(),
                ];
                self.push_table_card(
                    "Connection Status",
                    &rows,
                    Some("Run /connect to store your SubQ API key in the system keyring, or set SUBQ_API_KEY."),
                );
            }
        }
    }

    fn submit_connect_key(&mut self, raw_key: String) {
        let key = raw_key.trim().to_string();
        if key.is_empty() {
            self.push(LineStyle::Dim, "Connect cancelled (empty API key).");
            self.push_blank();
            return;
        }
        match api::verify_key(&key) {
            Ok(_models) => match api::keyring_store(&key) {
                Ok(()) => {
                    self.connected = true;
                    self.push(
                        LineStyle::Bold,
                        format!("Connected · {} ({})", api::ENGINE_MODEL, api::mask_key(&key)),
                    );
                    self.push(
                        LineStyle::Dim,
                        "Key stored in system keyring. Prompts now run live against SubQ Savant 1.4.",
                    );
                    self.push_blank();
                }
                Err(e) => {
                    self.push(LineStyle::Bold, format!("error: {e}"));
                    self.push_blank();
                }
            },
            Err(e) => {
                self.push(LineStyle::Bold, format!("error: {e}"));
                self.push_blank();
            }
        }
        self.scroll_offset = 0;
    }

    fn cmd_howto_agents_card(&mut self) {
        let rows = team::howto_agents_lines();
        self.push_table_card(
            "How Sub-Agents & 6.4 Orchestration Work",
            &rows,
            Some("Use /team on|off to toggle orchestration, /models to pick a 6.4 orchestrator."),
        );
    }

    fn cmd_howto_terminals_card(&mut self) {
        let rows = crew::howto_terminals_lines();
        self.push_table_card(
            "How Crew & Terminals (hc) Work",
            &rows,
            Some("Use /crew to list live terminals, /peek <t> to read, /ask <t> <msg> to send with confirmation."),
        );
    }

    fn cmd_crew_card(&mut self) {
        match crew::hc_ls() {
            Ok(rows) => {
                self.push_table_card(
                    "Live Crew Terminals (hc ls)",
                    &rows,
                    Some("Use /peek <t> to read 40 lines or /ask <t> <message> to send (requires [y/N] confirm)."),
                );
            }
            Err(e) => {
                self.push(LineStyle::Bold, format!("error: {e}"));
                self.push_blank();
            }
        }
    }

    fn cmd_peek_card(&mut self, target: &str) {
        match crew::hc_peek(target) {
            Ok(rows) => {
                self.push_table_card(
                    &format!("Terminal {target} · last 40 lines (hc read)"),
                    &rows,
                    Some("Read-only snapshot. Use /ask <t> <message> to send a confirmed message."),
                );
            }
            Err(e) => {
                self.push(LineStyle::Bold, format!("error: {e}"));
                self.push_blank();
            }
        }
    }

    fn cmd_models_live_card(&mut self) {
        match api::resolve_api_key() {
            Some((key, _)) => match api::verify_key(&key) {
                Ok(models) => {
                    let rows: Vec<String> = models.iter().map(|m| format!("• {m}")).collect();
                    self.push_table_card(
                        "Live SubQ Account Models (GET /v1/models)",
                        &rows,
                        Some("Savant-Harness 24 profiles run on subq-savant-1.4."),
                    );
                }
                Err(e) => {
                    self.push(LineStyle::Bold, format!("error: {e}"));
                    self.push_blank();
                }
            },
            None => {
                self.push(
                    LineStyle::Dim,
                    "Engine not connected (mock). Run /connect or set SUBQ_API_KEY to query /v1/models.",
                );
                self.push_blank();
            }
        }
    }

    fn run_prompt(&mut self, text: &str) {
        self.push(LineStyle::User, format!("› {text}"));
        let live = crate::engine_live();
        self.connected = live;
        self.sub_team.retarget(&self.active.id);
        let active_subs = self.sub_team.active();

        if self.active.discipline == "6.4" && self.team_enabled && !active_subs.is_empty() {
            let active = self.active.clone();
            let work = self.work.clone();
            let eff_label = self.eff_label;
            let eff_api = self.eff_api;
            let history = self.chat_history.clone();
            let prev_ctx = self.totals.context_tokens;
            let pricing = self.pricing;

            let mode_tag = if live { "live team" } else { "mock team" };
            let summary = self.sub_team.status_summary(eff_label);
            self.push(LineStyle::Dim, format!("{summary} ({mode_tag}):"));
            let mut active_step_line: Option<usize> = None;
            let run = team::run_orchestrated_team(
                &active,
                &work,
                eff_label,
                eff_api,
                &active_subs,
                &history,
                text,
                prev_ctx,
                &pricing,
                |ev| {
                    match ev {
                        team::StepEvent::Started { agent, phase } => {
                            let idx = self.lines.len();
                            self.push(LineStyle::Dim, format!("▸ {agent} … working ({phase})"));
                            active_step_line = Some(idx);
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
                            let done = format!(
                                "  ✓ {agent} ({phase}) · {secs:.2} s · {total_tokens} tok{tag}"
                            );
                            if let Some(idx) = active_step_line.take() {
                                if let Some(slot) = self.lines.get_mut(idx) {
                                    slot.text = done;
                                    slot.style = LineStyle::Dim;
                                }
                            } else {
                                self.push(LineStyle::Dim, done);
                            }
                        }
                        team::StepEvent::Failed {
                            agent,
                            phase,
                            duration_ms,
                            error,
                        } => {
                            let secs = (duration_ms as f64) / 1000.0;
                            let fail = format!("  ✗ {agent} ({phase}) · failed ({secs:.2} s): {error}");
                            if let Some(idx) = active_step_line.take() {
                                if let Some(slot) = self.lines.get_mut(idx) {
                                    slot.text = fail;
                                    slot.style = LineStyle::Bold;
                                }
                            } else {
                                self.push(LineStyle::Bold, fail);
                            }
                        }
                    }
                    self.scroll_offset = 0;
                    let (c, r) = term_size();
                    self.render(c, r);
                },
            );
            self.connected = run.is_live;
            if run.is_live {
                self.chat_history.push(api::ChatMessage {
                    role: "user".into(),
                    content: text.to_string(),
                });
                self.chat_history.push(api::ChatMessage {
                    role: "assistant".into(),
                    content: run.final_reply.clone(),
                });
            }
            self.totals.record(&run.aggregate_metrics);
            log_usage("tui-team", &self.active.id, self.eff_label, &run.aggregate_metrics);
            self.push(LineStyle::Bold, run.final_reply.clone());
            self.push(LineStyle::Dim, run.summary_line());
            self.push_blank();
            self.scroll_offset = 0;
            return;
        }

        if self.active.discipline == "6.4" && self.team_enabled && active_subs.is_empty() {
            self.push(
                LineStyle::Dim,
                "All sub-agents are Off — single orchestrator call.",
            );
        } else if self.active.discipline == "6.4" && !self.team_enabled {
            self.push(
                LineStyle::Dim,
                "Team orchestration is OFF (/team on to enable) — single call.",
            );
        } else if live {
            self.push(
                LineStyle::Dim,
                "Note: Only 6.4 models can orchestrate — direct single call (no delegation).",
            );
        } else {
            self.push(
                LineStyle::Dim,
                "Note: Only 6.4 models can orchestrate — direct mock reply (no delegation).",
            );
        }

        match send_chat_or_mock(
            "work",
            &self.active,
            self.eff_label,
            self.eff_api,
            &self.chat_history,
            text,
            self.totals.context_tokens,
            &self.pricing,
        ) {
            Ok((reply, metrics, is_live)) => {
                self.connected = is_live;
                if is_live {
                    self.chat_history.push(api::ChatMessage {
                        role: "user".into(),
                        content: text.to_string(),
                    });
                    self.chat_history.push(api::ChatMessage {
                        role: "assistant".into(),
                        content: reply.clone(),
                    });
                }
                self.totals.record(&metrics);
                log_usage("tui", &self.active.id, self.eff_label, &metrics);
                self.push(LineStyle::Bold, reply);
                self.push(LineStyle::Dim, metrics.format_line());
            }
            Err(e) => {
                self.push(LineStyle::Bold, format!("error: {e}"));
            }
        }
        self.push_blank();
        self.scroll_offset = 0;
    }

    /// Returns true if the user requested exit.
    fn execute_line(&mut self, raw: &str) -> bool {
        let quit = self.execute_line_inner(raw);
        self.sub_team.retarget(&self.active.id);
        quit
    }

    fn execute_line_inner(&mut self, raw: &str) -> bool {
        let text = raw.trim();
        if text.is_empty() {
            return false;
        }
        if self.history.last().map(|s| s.as_str()) != Some(text) {
            self.history.push(text.to_string());
        }
        self.scroll_offset = 0;

        if text == "/exit" || text == "/quit" {
            return true;
        }
        if text == "/connect" {
            self.secret_input_mode = true;
            self.buf.clear();
            self.cursor = 0;
            self.push(
                LineStyle::Dim,
                "Enter your SubQ API key below (input is hidden). Press Enter to verify & store, Esc to cancel.",
            );
            self.push_blank();
            return false;
        }
        if text == "/disconnect" {
            match api::keyring_clear() {
                Ok(()) => {
                    self.connected = crate::engine_live();
                    self.push(
                        LineStyle::Bold,
                        "Disconnected — API key removed from system keyring.",
                    );
                    if self.connected {
                        self.push(
                            LineStyle::Dim,
                            "Note: SUBQ_API_KEY environment variable is still set in this shell.",
                        );
                    }
                    self.push_blank();
                }
                Err(e) => {
                    self.push(LineStyle::Bold, format!("error: {e}"));
                    self.push_blank();
                }
            }
            return false;
        }
        if text == "/status" {
            self.cmd_status_card();
            return false;
        }
        if text == "/clear" {
            self.lines.clear();
            self.chat_history.clear();
            self.push_welcome();
            return false;
        }
        if text == "/help" {
            self.cmd_help_card();
            return false;
        }
        if text == "/howto" || text == "/howto agents" {
            self.cmd_howto_agents_card();
            return false;
        }
        if text == "/howto terminals" {
            self.cmd_howto_terminals_card();
            return false;
        }
        if text == "/models-live" {
            self.cmd_models_live_card();
            return false;
        }
        if text == "/crew" {
            self.cmd_crew_card();
            return false;
        }
        if text == "/peek" {
            self.push(
                LineStyle::Dim,
                "Usage: /peek <terminal>  (run /crew to list live terminals)",
            );
            self.push_blank();
            return false;
        }
        if let Some(arg) = text.strip_prefix("/peek ") {
            self.cmd_peek_card(arg.trim());
            return false;
        }
        if text == "/do" {
            self.push(LineStyle::Dim, "Usage: /do <task>  (SubQ works in this folder; every write and command asks [y/N])");
            self.push_blank();
            return false;
        }
        if let Some(task) = text.strip_prefix("/do ") {
            self.cmd_do(task.trim());
            return false;
        }
        if text == "/ask" {
            self.push(
                LineStyle::Dim,
                "Usage: /ask <terminal> <message>  (asks Send to <t>? [y/N] before sending)",
            );
            self.push_blank();
            return false;
        }
        if let Some(rest) = text.strip_prefix("/ask ") {
            if let Some((target, msg)) = crew::parse_ask_args(rest) {
                self.pending_ask = Some((target.to_string(), msg.to_string()));
                self.push(
                    LineStyle::Bold,
                    format!("Send to {target}? [y/N]  Message: \"{msg}\""),
                );
                self.push(
                    LineStyle::Dim,
                    "Type y + Enter to send via `hc send`, or press Enter/Esc to cancel.",
                );
                self.push_blank();
            } else {
                self.push(LineStyle::Dim, "Usage: /ask <terminal> <message>");
                self.push_blank();
            }
            return false;
        }
        if text == "/subagents" {
            self.cmd_subagents_card();
            return false;
        }
        if text == "/sub-effort" {
            self.push(LineStyle::Dim, "Usage: /sub-effort <1|2|3> <low|high|max>");
            self.push_blank();
            return false;
        }
        if let Some(rest) = text.strip_prefix("/sub-effort ") {
            if self.active.discipline != "6.4" {
                self.push(
                    LineStyle::Bold,
                    "Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).",
                );
                self.push_blank();
                return false;
            }
            let Some((slot_str, lvl)) = rest.trim().split_once(char::is_whitespace) else {
                self.push(LineStyle::Dim, "Usage: /sub-effort <1|2|3> <low|high|max>");
                self.push_blank();
                return false;
            };
            let slot = slot_str.trim().parse::<usize>().unwrap_or(0);
            match self.sub_team.set_effort(slot, lvl.trim()) {
                Ok(msg) => {
                    self.push(LineStyle::Bold, msg);
                    self.push(
                        LineStyle::Dim,
                        format!("  {}", self.sub_team.status_summary(self.eff_label)),
                    );
                }
                Err(e) => self.push(LineStyle::Bold, format!("error: {e}")),
            }
            self.push_blank();
            return false;
        }
        if text == "/sub" {
            if self.active.discipline != "6.4" {
                self.push(
                    LineStyle::Bold,
                    "Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).",
                );
                self.push_blank();
                return false;
            }
            let rows: Vec<String> = self
                .sub_team
                .slots
                .iter()
                .enumerate()
                .map(|(i, s)| match &s.model {
                    Some(m) => format!("{}. {:<17} {}", i + 1, m, s.eff_label),
                    None => format!("{}. Off", i + 1),
                })
                .collect();
            let title = format!("Sub-agents · {}", self.sub_team.orchestrator);
            let footer = self.sub_team.status_summary(self.eff_label);
            self.push_table_card(&title, &rows, Some(&footer));
            return false;
        }
        if let Some(rest) = text.strip_prefix("/sub ") {
            if self.active.discipline != "6.4" {
                self.push(
                    LineStyle::Bold,
                    "Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).",
                );
                self.push_blank();
                return false;
            }
            let Some((slot_str, val)) = rest.trim().split_once(char::is_whitespace) else {
                self.push(LineStyle::Dim, "Usage: /sub <1|2|3> <model|off>");
                self.push_blank();
                return false;
            };
            let slot = slot_str.trim().parse::<usize>().unwrap_or(0);
            match self.sub_team.set_model(slot, val.trim(), &self.work) {
                Ok(msg) => {
                    self.push(LineStyle::Bold, msg);
                    self.push(
                        LineStyle::Dim,
                        format!("  {}", self.sub_team.status_summary(self.eff_label)),
                    );
                }
                Err(e) => self.push(LineStyle::Bold, format!("error: {e}")),
            }
            self.push_blank();
            return false;
        }
        if text == "/team" {
            let state_str = if self.team_enabled { "on" } else { "off" };
            let seq = team::orchestrator_sequence(&self.active.id);
            self.push(
                LineStyle::Bold,
                format!("Team orchestration: {state_str} (active: {})", self.active.id),
            );
            if !seq.is_empty() {
                self.push(LineStyle::Dim, format!("  Team order: {}", seq.join(" -> ")));
                self.push(
                    LineStyle::Dim,
                    format!("  {}", self.sub_team.status_summary(self.eff_label)),
                );
            } else {
                self.push(LineStyle::Dim, "  Note: Only 6.4 models can orchestrate.");
                self.push(
                    LineStyle::Dim,
                    format!("  {}", team::single_summary(&self.active.id, self.eff_label)),
                );
            }
            self.push_blank();
            return false;
        }
        if let Some(arg) = text.strip_prefix("/team ") {
            match arg.trim().to_ascii_lowercase().as_str() {
                "on" => {
                    self.team_enabled = true;
                    self.push(LineStyle::Bold, "Team orchestration -> on");
                }
                "off" => {
                    self.team_enabled = false;
                    self.push(
                        LineStyle::Bold,
                        "Team orchestration -> off (single call mode)",
                    );
                }
                "reset" => {
                    if self.active.discipline != "6.4" {
                        self.push(
                            LineStyle::Bold,
                            "Select a 6.4 orchestrator first (Only 6.4 models can orchestrate).",
                        );
                    } else {
                        self.sub_team.reset();
                        self.push(
                            LineStyle::Bold,
                            format!(
                                "Team reset to MASTER · {}",
                                self.sub_team.status_summary(self.eff_label)
                            ),
                        );
                    }
                }
                _ => {
                    self.push(
                        LineStyle::Dim,
                        format!(
                            "Unknown option '{}' (expected /team on | /team off | /team reset).",
                            arg.trim()
                        ),
                    );
                }
            }
            self.push_blank();
            return false;
        }
        if text == "/models" {
            self.cmd_models_card();
            self.open_team_picker();
            return false;
        }
        if let Ok(n) = text.parse::<usize>() {
            if n >= 1 && n <= self.work.len() {
                self.active = self.work[n - 1].clone();
                let info = agent_info(&self.active);
                self.push(LineStyle::Bold, format!("Active model -> {} ({})", self.active.id, info.expertise));
                self.push_blank();
                return false;
            }
        }
        if text == "/orchestrator" || text == "/orchestrators" {
            self.cmd_orchestrator_card();
            return false;
        }
        if let Some(arg) = text
            .strip_prefix("/orchestrator ")
            .or_else(|| text.strip_prefix("/orchestrators "))
        {
            let orchs: Vec<Profile> = self
                .work
                .iter()
                .filter(|p| p.discipline == "6.4")
                .cloned()
                .collect();
            let chosen = arg
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|n| if n >= 1 && n <= orchs.len() { Some(orchs[n - 1].clone()) } else { None })
                .or_else(|| orchs.into_iter().find(|p| p.id.eq_ignore_ascii_case(arg.trim())));
            match chosen {
                Some(p) => {
                    self.active = p;
                    let info = agent_info(&self.active);
                    self.push(
                        LineStyle::Bold,
                        format!("Active orchestrator -> {} ({})", self.active.id, info.expertise),
                    );
                    self.push(LineStyle::Dim, format!("  Default team: {}", info.team.join(", ")));
                    self.push_blank();
                }
                None => {
                    if resolve_work_model_arg(&self.work, arg).is_some() {
                        self.push(LineStyle::Bold, "Only 6.4 models can orchestrate.");
                    } else {
                        self.push(
                            LineStyle::Dim,
                            format!("Unknown orchestrator '{}'. Use /orchestrator to list 6.4 models.", arg.trim()),
                        );
                    }
                    self.push_blank();
                }
            }
            return false;
        }
        if text == "/use" {
            self.open_team_picker();
            return false;
        }
        if let Some(arg) = text.strip_prefix("/use ") {
            match resolve_work_model_arg(&self.work, arg).cloned() {
                Some(p) => {
                    self.select_model(p);
                }
                None => {
                    self.push(
                        LineStyle::Dim,
                        format!("Unknown model '{}'. Use /use to open the 12-model selector.", arg.trim()),
                    );
                    self.push_blank();
                }
            }
            return false;
        }
        if text == "/usage" {
            self.cmd_usage_card();
            return false;
        }
        if let Some(arg) = text.strip_prefix("/effort ") {
            match effort_label(arg.trim()) {
                Some((l, r)) => {
                    self.eff_label = l;
                    self.eff_api = r;
                    self.push(
                        LineStyle::Bold,
                        format!("Effort -> {} (reasoning_effort: {})", l, r),
                    );
                    self.push_blank();
                }
                None => {
                    self.push(
                        LineStyle::Dim,
                        format!("Unknown effort '{}' (expected low|high|max).", arg.trim()),
                    );
                    self.push_blank();
                }
            }
            return false;
        }
        if text == "/effort" {
            self.push(
                LineStyle::Dim,
                format!("Current effort: {} (use /effort low|high|max)", self.eff_label),
            );
            self.push_blank();
            return false;
        }
        if text == "/info" {
            let p = self.active.clone();
            self.cmd_info_card(&p);
            return false;
        }
        if let Some(arg) = text.strip_prefix("/info ") {
            match resolve_work_model_arg(&self.work, arg).cloned() {
                Some(p) => self.cmd_info_card(&p),
                None => {
                    self.push(
                        LineStyle::Dim,
                        format!("Unknown model '{}'. Use /models for the 12 models.", arg.trim()),
                    );
                    self.push_blank();
                }
            }
            return false;
        }
        if text.starts_with('/') {
            self.push(
                LineStyle::Dim,
                format!("Unknown command '{text}'. Press '/' or type /help."),
            );
            self.push_blank();
            return false;
        }

        self.run_prompt(text);
        false
    }

    fn select_model(&mut self, p: Profile) {
        self.active = p;
        self.push(
            LineStyle::Bold,
            format!(
                "Active model -> {} ({} · Effort {})",
                self.active.id, self.active.context, self.eff_label
            ),
        );
        if self.active.discipline == "6.4" {
            let team = agent_info(&self.active).team.join(", ");
            self.push(LineStyle::Dim, format!("  Orchestrator team: {team}"));
        } else {
            self.push(LineStyle::Dim, "  Note: Only 6.4 models can orchestrate.");
        }
        self.push_blank();
        self.scroll_offset = 0;
    }

    fn sgr<'a>(&self, code: &'a str) -> &'a str {
        if self.no_color { "" } else { code }
    }

    fn current_cmd_matches(&self) -> Vec<CmdSpec> {
        if self.team_picker.is_some()
            || self.cmd_menu_dismissed
            || self.secret_input_mode
            || self.pending_ask.is_some()
            || self.agent_pending.is_some()
        {
            return Vec::new();
        }
        let s: String = self.buf.iter().collect();
        filter_commands(&s)
    }

    fn render(&mut self, cols: usize, rows: usize) {
        let cmd_matches = self.current_cmd_matches();
        let desired_overlay = if self.team_picker.is_some() {
            team::PICKER_ROWS.len() + 2
        } else if !cmd_matches.is_empty() {
            cmd_matches.len() + 2
        } else {
            0
        };

        let lay = compute_layout(cols, rows, desired_overlay);

        // Pre-wrap chat lines for current width
        let content_width = lay.cols.saturating_sub(2);
        let mut wrapped: Vec<(LineStyle, String)> = Vec::new();
        for item in &self.lines {
            for seg in wrap_text(&item.text, content_width) {
                wrapped.push((item.style, seg));
            }
        }

        let chat_height = if lay.chat_bottom >= lay.chat_top {
            lay.chat_bottom - lay.chat_top + 1
        } else {
            0
        };
        let max_scroll = wrapped.len().saturating_sub(chat_height);
        if self.scroll_offset > max_scroll {
            self.scroll_offset = max_scroll;
        }

        let mut frame = String::with_capacity(lay.cols * lay.rows * 2);
        let bold = self.sgr("\x1b[1m");
        let dim = self.sgr("\x1b[2m");
        let rev = self.sgr("\x1b[7m");
        let rst = self.sgr("\x1b[0m");

        // Hide cursor during frame paint
        frame.push_str("\x1b[?25l");

        // Row 1: Top Header Bar
        let _ = write!(frame, "\x1b[1;1H\x1b[2K");
        let badge = format!("{rev} Q {rst}");
        let team_tag = if self.active.discipline == "6.4" {
            if self.team_enabled { " · team:on" } else { " · team:off" }
        } else {
            ""
        };
        let header_meta = format!(
            "  {}  ·  {}{}  ·  {}{}{}",
            self.active.id,
            self.eff_label,
            team_tag,
            dim,
            if self.connected {
                "Engine connected"
            } else {
                "not connected (mock)"
            },
            rst
        );
        let scroll_note = if self.scroll_offset > 0 {
            format!("  {dim}[↑ +{}]{rst}", self.scroll_offset)
        } else {
            String::new()
        };
        let _ = write!(
            frame,
            " {badge} {bold}Savant-Harness{rst}{header_meta}{scroll_note}"
        );

        // Row 2: Divider
        let _ = write!(
            frame,
            "\x1b[2;1H\x1b[2K{dim}{}{rst}",
            "─".repeat(lay.cols)
        );

        // Middle: Scrollable Chat Area
        let start_idx = wrapped
            .len()
            .saturating_sub(chat_height + self.scroll_offset);
        for row_offset in 0..chat_height {
            let term_row = lay.chat_top + row_offset;
            let _ = write!(frame, "\x1b[{term_row};1H\x1b[2K");
            if let Some((style, text)) = wrapped.get(start_idx + row_offset) {
                let line = truncate_chars(text, content_width);
                match style {
                    LineStyle::Normal => {
                        let _ = write!(frame, " {line}");
                    }
                    LineStyle::Bold => {
                        let _ = write!(frame, " {bold}{line}{rst}");
                    }
                    LineStyle::Dim | LineStyle::CardBorder => {
                        let _ = write!(frame, " {dim}{line}{rst}");
                    }
                    LineStyle::User => {
                        let _ = write!(frame, " {bold}{line}{rst}");
                    }
                }
            }
        }

        // Floating Overlay (Model Picker or Command Menu)
        if lay.overlay_height >= 3 {
            let box_w = lay.cols.saturating_sub(2).min(78);
            let inner_w = box_w.saturating_sub(2);
            let visible_items = lay.overlay_height - 2;

            if let Some(ref draft) = self.team_picker {
                let title = "Team & Model (Tab row · ↑/↓ choose · ←/→ effort · Enter apply · Esc cancel)";
                let top_fill = inner_w.saturating_sub(title.chars().count() + 2);
                let _ = write!(
                    frame,
                    "\x1b[{};1H\x1b[2K {dim}╭─ {rst}{bold}{}{rst}{dim} {}╮{rst}",
                    lay.overlay_top,
                    truncate_chars(title, inner_w.saturating_sub(2)),
                    "─".repeat(top_fill)
                );
                let idx = draft.row.min(team::PICKER_ROWS.len().saturating_sub(1));
                let win_start = if idx >= visible_items {
                    idx + 1 - visible_items
                } else {
                    0
                };
                for i in 0..visible_items {
                    let r = lay.overlay_top + 1 + i;
                    let _ = write!(frame, "\x1b[{r};1H\x1b[2K");
                    let r_idx = win_start + i;
                    if let Some(&row_label) = team::PICKER_ROWS.get(r_idx) {
                        let sel = r_idx == draft.row;
                        let enabled = draft.row_enabled(r_idx);
                        let (val, eff) = draft.row_text(r_idx);
                        let line = format!(
                            "{} {:<13} {:<22} {}",
                            if sel { ">" } else { " " },
                            row_label,
                            val,
                            eff
                        );
                        let padded = pad_right(&line, inner_w);
                        if sel {
                            let _ = write!(frame, " {dim}│{rst}{rev}{padded}{rst}{dim}│{rst}");
                        } else if !enabled {
                            let _ = write!(frame, " {dim}│{padded}│{rst}");
                        } else {
                            let _ = write!(frame, " {dim}│{rst}{padded}{dim}│{rst}");
                        }
                    }
                }
                let _ = write!(
                    frame,
                    "\x1b[{};1H\x1b[2K {dim}╰{}╯{rst}",
                    lay.overlay_top + lay.overlay_height - 1,
                    "─".repeat(inner_w)
                );
            } else if !cmd_matches.is_empty() {
                let title = "Commands (↑/↓ Enter · Tab complete · Esc close)";
                let top_fill = inner_w.saturating_sub(title.chars().count() + 2);
                let _ = write!(
                    frame,
                    "\x1b[{};1H\x1b[2K {dim}╭─ {rst}{bold}{}{rst}{dim} {}╮{rst}",
                    lay.overlay_top,
                    truncate_chars(title, inner_w.saturating_sub(2)),
                    "─".repeat(top_fill)
                );
                let idx = self.cmd_menu_idx.min(cmd_matches.len().saturating_sub(1));
                let win_start = if idx >= visible_items {
                    idx + 1 - visible_items
                } else {
                    0
                };
                for i in 0..visible_items {
                    let r = lay.overlay_top + 1 + i;
                    let _ = write!(frame, "\x1b[{r};1H\x1b[2K");
                    if let Some(c) = cmd_matches.get(win_start + i) {
                        let sel = win_start + i == idx;
                        let label = format!(
                            "{} {:<15} {}",
                            if sel { ">" } else { " " },
                            c.name,
                            c.desc
                        );
                        let padded = pad_right(&label, inner_w);
                        if sel {
                            let _ = write!(frame, " {dim}│{rst}{rev}{padded}{rst}{dim}│{rst}");
                        } else {
                            let _ = write!(frame, " {dim}│{rst}{padded}{dim}│{rst}");
                        }
                    }
                }
                let _ = write!(
                    frame,
                    "\x1b[{};1H\x1b[2K {dim}╰{}╯{rst}",
                    lay.overlay_top + lay.overlay_height - 1,
                    "─".repeat(inner_w)
                );
            }
        }

        // Framed Input Box (3 rows)
        let box_inner = lay.cols.saturating_sub(4);
        let _ = write!(
            frame,
            "\x1b[{};1H\x1b[2K {dim}╭{}╮{rst}",
            lay.input_top,
            "─".repeat(box_inner + 2)
        );

        let text_area = box_inner.saturating_sub(2); // "› " takes 2 cols
        let (visible_input, cursor_col_offset) = if self.buf.is_empty() {
            let ph_owned: String;
            let ph_str: &str = if self.secret_input_mode {
                "Paste SubQ API key (hidden) · Enter to verify · Esc to cancel"
            } else if let Some(ref call) = self.agent_pending {
                ph_owned = format!("Allow {}? [y/N] · type y + Enter to allow", truncate_chars(&call.describe(), 60));
                &ph_owned
            } else if let Some((ref target, _)) = self.pending_ask {
                ph_owned = format!("Send to {target}? [y/N] · type y + Enter to confirm");
                &ph_owned
            } else {
                "Ask anything, / for commands"
            };
            let ph = truncate_chars(ph_str, text_area);
            (format!("{dim}{ph}{rst}"), 0usize)
        } else {
            let scroll_x = if self.cursor >= text_area {
                self.cursor + 1 - text_area
            } else {
                0
            };
            let slice: String = if self.secret_input_mode {
                "•".repeat(self.buf.len().saturating_sub(scroll_x).min(text_area))
            } else {
                self.buf.iter().skip(scroll_x).take(text_area).collect()
            };
            (slice, self.cursor - scroll_x)
        };
        let prompt_sym = if self.secret_input_mode { "*" } else { "›" };
        let input_row = lay.input_top + 1;
        let _ = write!(
            frame,
            "\x1b[{input_row};1H\x1b[2K {dim}│{rst} {bold}{prompt_sym}{rst} {visible_input}\x1b[{input_row};{}H{dim}│{rst}",
            lay.cols - 1
        );
        let _ = write!(
            frame,
            "\x1b[{};1H\x1b[2K {dim}╰{}╯{rst}",
            lay.input_top + 2,
            "─".repeat(box_inner + 2)
        );

        // Bottom Status Bar
        let secs = (self.totals.duration_ms as f64) / 1000.0;
        let cost_short = if self.totals.price_configured {
            format!("${:.4}", self.totals.cost_usd)
        } else {
            "$0.0000 (price not set)".to_string()
        };
        let tok_prefix = if self.connected || (self.totals.any_live && !self.totals.any_mock) {
            ""
        } else {
            "~"
        };
        let conn_short = if self.connected {
            "Engine connected"
        } else {
            "not connected (mock)"
        };
        let team_part = if self.active.discipline == "6.4" && self.team_enabled {
            self.sub_team.status_summary(self.eff_label)
        } else {
            team::single_summary(&self.active.id, self.eff_label)
        };
        let left = format!(
            " {} · {} · {} · {} req · {}{} tok · {:.2} s · {}",
            conn_short,
            team_part,
            self.active.context,
            self.totals.requests,
            tok_prefix,
            self.totals.total_tokens,
            secs,
            cost_short
        );
        let right = "Ctrl+C quit · / commands · Tab complete ";
        let gap = lay
            .cols
            .saturating_sub(left.chars().count() + right.chars().count());
        let status_line = if gap >= 1 {
            format!("{left}{}{right}", " ".repeat(gap))
        } else {
            truncate_chars(&format!("{left} · {right}"), lay.cols)
        };
        let _ = write!(
            frame,
            "\x1b[{};1H\x1b[2K{dim}{status_line}{rst}",
            lay.status_row
        );

        // Place hardware cursor inside input box (unless team picker is open)
        if self.team_picker.is_none() {
            let cur_col = (6 + cursor_col_offset).min(lay.cols.saturating_sub(2));
            let _ = write!(frame, "\x1b[{input_row};{cur_col}H\x1b[?25h");
        }

        let mut out = std::io::stdout().lock();
        let _ = out.write_all(frame.as_bytes());
        let _ = out.flush();
    }
}

pub fn run_tui() -> u8 {
    let stdin = std::io::stdin();
    let fd = stdin.as_raw_fd();
    let _guard = match TuiGuard::enter(fd) {
        Ok(g) => g,
        Err(_) => return EXIT_OK,
    };

    let mut app = TuiApp::new();
    let mut last_size = term_size();
    app.render(last_size.0, last_size.1);

    let mut reader = stdin.lock();
    loop {
        let cur_size = term_size();
        if cur_size != last_size {
            last_size = cur_size;
            app.render(last_size.0, last_size.1);
        }

        let Some(b) = read_byte(&mut reader) else {
            // 100ms timeout tick — loop to re-check TIOCGWINSZ resize
            continue;
        };

        let mut dirty = true;

        // Keys while the Team & Model picker is open
        if app.team_picker.is_some() {
            match b {
                0x03 => {
                    app.team_picker = None;
                    app.push(LineStyle::Dim, "Team picker cancelled.");
                    app.push_blank();
                }
                0x09 => {
                    if let Some(ref mut draft) = app.team_picker {
                        draft.next_row();
                    }
                }
                b'\r' | b'\n' => {
                    if let Some(mut draft) = app.team_picker.take() {
                        if draft.row == 5 {
                            draft.reset_team();
                        }
                        let (chosen_id, enabled, eff_l, eff_a, new_team) = draft.finish();
                        if let Some(p) = app.work.iter().find(|x| x.id == chosen_id).cloned() {
                            app.active = p;
                        }
                        app.team_enabled = enabled;
                        app.eff_label = eff_l;
                        app.eff_api = eff_a;
                        app.sub_team = new_team;
                        let summary = if app.active.discipline == "6.4" && app.team_enabled {
                            app.sub_team.status_summary(app.eff_label)
                        } else {
                            team::single_summary(&app.active.id, app.eff_label)
                        };
                        app.push(LineStyle::Bold, format!("Team -> {summary}"));
                        app.push_blank();
                        app.scroll_offset = 0;
                    }
                }
                0x1b => {
                    let Some(next) = read_byte(&mut reader) else {
                        app.team_picker = None;
                        app.push(LineStyle::Dim, "Team picker cancelled.");
                        app.push_blank();
                        app.render(last_size.0, last_size.1);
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
                        if let Some(ref mut draft) = app.team_picker {
                            match seq.as_slice() {
                                b"Z" => draft.prev_row(),
                                b"A" => draft.cycle_value(false),
                                b"B" => draft.cycle_value(true),
                                b"C" => draft.cycle_effort(true),
                                b"D" => draft.cycle_effort(false),
                                _ => dirty = false,
                            }
                        }
                    } else if next == b'O' {
                        if let Some(c) = read_byte(&mut reader) {
                            if let Some(ref mut draft) = app.team_picker {
                                match c {
                                    b'A' => draft.cycle_value(false),
                                    b'B' => draft.cycle_value(true),
                                    b'C' => draft.cycle_effort(true),
                                    b'D' => draft.cycle_effort(false),
                                    _ => dirty = false,
                                }
                            }
                        }
                    } else {
                        dirty = false;
                    }
                }
                _ => {
                    dirty = false;
                }
            }
            if dirty {
                let size = term_size();
                last_size = size;
                app.render(last_size.0, last_size.1);
            }
            continue;
        }

        match b {
            0x03 => {
                // Ctrl+C: cancel confirm/secret input, clear buffer, or exit cleanly if empty
                if app.agent_pending.is_some() {
                    app.buf.clear();
                    app.cursor = 0;
                    app.agent_answer(false);
                } else if let Some((target, _)) = app.pending_ask.take() {
                    app.buf.clear();
                    app.cursor = 0;
                    app.push(
                        LineStyle::Dim,
                        format!("Cancelled — nothing was sent to {target}."),
                    );
                    app.push_blank();
                } else if app.secret_input_mode {
                    app.secret_input_mode = false;
                    app.buf.clear();
                    app.cursor = 0;
                    app.push(LineStyle::Dim, "Connect cancelled.");
                    app.push_blank();
                } else if !app.buf.is_empty() {
                    app.buf.clear();
                    app.cursor = 0;
                    app.cmd_menu_dismissed = false;
                } else {
                    break;
                }
            }
            0x04 => {
                // Ctrl+D: quit on empty line, delete under cursor otherwise
                if app.buf.is_empty() && !app.secret_input_mode && app.pending_ask.is_none() {
                    break;
                }
                if app.cursor < app.buf.len() {
                    app.buf.remove(app.cursor);
                }
            }
            b'\r' | b'\n' => {
                if app.agent_pending.is_some() {
                    let ans: String = app.buf.drain(..).collect();
                    app.cursor = 0;
                    app.agent_answer(matches!(ans.trim().to_ascii_lowercase().as_str(), "y" | "yes"));
                } else if let Some((target, msg)) = app.pending_ask.take() {
                    let ans: String = app.buf.drain(..).collect();
                    app.cursor = 0;
                    if matches!(ans.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
                        match crew::hc_send(&target, &msg) {
                            Ok(ok_msg) => app.push(LineStyle::Bold, ok_msg),
                            Err(e) => app.push(LineStyle::Bold, format!("error: {e}")),
                        }
                    } else {
                        app.push(
                            LineStyle::Dim,
                            format!("Cancelled — nothing was sent to {target}."),
                        );
                    }
                    app.push_blank();
                    app.scroll_offset = 0;
                } else if app.secret_input_mode {
                    let key: String = app.buf.drain(..).collect();
                    app.cursor = 0;
                    app.secret_input_mode = false;
                    app.submit_connect_key(key);
                } else {
                    let cmd_matches = app.current_cmd_matches();
                    if !cmd_matches.is_empty() {
                        let picked = cmd_matches[app.cmd_menu_idx.min(cmd_matches.len() - 1)].name;
                        app.buf.clear();
                        app.cursor = 0;
                        app.cmd_menu_idx = 0;
                        app.cmd_menu_dismissed = false;
                        if matches!(
                            picked,
                            "/effort" | "/info" | "/peek" | "/ask" | "/do" | "/sub" | "/sub-effort"
                        ) {
                            let pre = format!("{picked} ");
                            app.buf = pre.chars().collect();
                            app.cursor = app.buf.len();
                        } else if app.execute_line(picked) {
                            break;
                        }
                    } else {
                        let line: String = app.buf.drain(..).collect();
                        app.cursor = 0;
                        app.hist_idx = None;
                        app.cmd_menu_dismissed = false;
                        if app.execute_line(&line) {
                            break;
                        }
                    }
                }
            }
            0x01 => {
                app.cursor = 0;
            }
            0x05 => {
                app.cursor = app.buf.len();
            }
            0x15 => {
                app.buf.clear();
                app.cursor = 0;
                app.cmd_menu_dismissed = false;
            }
            0x0c => {
                // Ctrl+L: full screen refresh
                let mut out = std::io::stdout().lock();
                let _ = write!(out, "\x1b[2J\x1b[H");
                let _ = out.flush();
            }
            0x7f | 0x08 => {
                if app.cursor > 0 {
                    app.cursor -= 1;
                    app.buf.remove(app.cursor);
                    app.cmd_menu_dismissed = false;
                    app.cmd_menu_idx = 0;
                }
            }
            0x09 => {
                // Tab completion
                if !app.secret_input_mode {
                    let _ = complete_input(&mut app.buf, &mut app.cursor, &app.work);
                    app.cmd_menu_idx = 0;
                }
            }
            0x1b => {
                // Escape or CSI/SS3 sequence
                let Some(next) = read_byte(&mut reader) else {
                    // Bare Esc: cancel ask confirm, secret input, or close overlay
                    if let Some((target, _)) = app.pending_ask.take() {
                        app.buf.clear();
                        app.cursor = 0;
                        app.push(
                            LineStyle::Dim,
                            format!("Cancelled — nothing was sent to {target}."),
                        );
                        app.push_blank();
                    } else if app.secret_input_mode {
                        app.secret_input_mode = false;
                        app.buf.clear();
                        app.cursor = 0;
                        app.push(LineStyle::Dim, "Connect cancelled.");
                        app.push_blank();
                    } else {
                        app.cmd_menu_dismissed = true;
                    }
                    app.render(last_size.0, last_size.1);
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
                        b"5~" => {
                            // PgUp
                            app.scroll_offset = app.scroll_offset.saturating_add(8);
                        }
                        b"6~" => {
                            // PgDn
                            app.scroll_offset = app.scroll_offset.saturating_sub(8);
                        }
                        b"A" => {
                            // Up
                            if app.secret_input_mode {
                                dirty = false;
                            } else {
                                let cm = app.current_cmd_matches();
                                if !cm.is_empty() {
                                    app.cmd_menu_idx = app.cmd_menu_idx.saturating_sub(1);
                                } else if !app.history.is_empty() {
                                    let idx = match app.hist_idx {
                                        None => {
                                            app.saved_draft = app.buf.clone();
                                            app.history.len() - 1
                                        }
                                        Some(0) => 0,
                                        Some(i) => i - 1,
                                    };
                                    app.hist_idx = Some(idx);
                                    app.buf = app.history[idx].chars().collect();
                                    app.cursor = app.buf.len();
                                }
                            }
                        }
                        b"B" => {
                            // Down
                            if app.secret_input_mode {
                                dirty = false;
                            } else {
                                let cm = app.current_cmd_matches();
                                if !cm.is_empty() {
                                    if app.cmd_menu_idx + 1 < cm.len() {
                                        app.cmd_menu_idx += 1;
                                    }
                                } else if let Some(i) = app.hist_idx {
                                    if i + 1 < app.history.len() {
                                        app.hist_idx = Some(i + 1);
                                        app.buf = app.history[i + 1].chars().collect();
                                    } else {
                                        app.hist_idx = None;
                                        app.buf = app.saved_draft.clone();
                                    }
                                    app.cursor = app.buf.len();
                                }
                            }
                        }
                        b"D" => {
                            app.cursor = app.cursor.saturating_sub(1);
                        }
                        b"C" => {
                            if app.cursor < app.buf.len() {
                                app.cursor += 1;
                            }
                        }
                        b"H" | b"1~" | b"7~" => {
                            app.cursor = 0;
                        }
                        b"F" | b"4~" | b"8~" => {
                            app.cursor = app.buf.len();
                        }
                        b"3~" => {
                            if app.cursor < app.buf.len() {
                                app.buf.remove(app.cursor);
                            }
                        }
                        _ => {
                            // Swallow unknown CSI sequence
                            dirty = false;
                        }
                    }
                } else if next == b'O' {
                    if let Some(c) = read_byte(&mut reader) {
                        match c {
                            b'D' => {
                                app.cursor = app.cursor.saturating_sub(1);
                            }
                            b'C' if app.cursor < app.buf.len() => {
                                app.cursor += 1;
                            }
                            b'H' => app.cursor = 0,
                            b'F' => app.cursor = app.buf.len(),
                            _ => dirty = false,
                        }
                    }
                } else {
                    dirty = false;
                }
            }
            c if c < 0x20 => {
                dirty = false;
            }
            first => {
                if let Some(ch) = read_utf8_char(first, &mut reader) {
                    app.buf.insert(app.cursor, ch);
                    app.cursor += 1;
                    app.cmd_menu_dismissed = false;
                    app.cmd_menu_idx = 0;
                }
            }
        }

        if dirty {
            let size = term_size();
            last_size = size;
            app.render(last_size.0, last_size.1);
        }
    }

    EXIT_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_bounds_are_consistent_across_sizes() {
        for (cols, rows, ov) in [(120, 36, 0), (120, 36, 11), (80, 24, 14), (40, 12, 20)] {
            let l = compute_layout(cols, rows, ov);
            assert_eq!(l.status_row, l.rows);
            assert_eq!(l.input_top + 3, l.status_row);
            assert!(l.chat_top <= l.chat_bottom);
            if l.overlay_height > 0 {
                assert_eq!(l.overlay_top + l.overlay_height, l.input_top);
                assert_eq!(l.chat_bottom + 1, l.overlay_top);
            } else {
                assert_eq!(l.chat_bottom + 1, l.input_top);
            }
        }
    }

    #[test]
    fn command_menu_filters_prefix() {
        assert_eq!(filter_commands("/").len(), TUI_COMMANDS.len());
        let or = filter_commands("/or");
        assert_eq!(or.len(), 1);
        assert_eq!(or[0].name, "/orchestrator");
        assert!(filter_commands("/use SUB-Q").is_empty());
        assert!(filter_commands("hello").is_empty());
        assert!(filter_commands("/zzz").is_empty());
    }

    #[test]
    fn wrap_text_handles_utf8_and_long_words() {
        let lines = wrap_text("Savant-Harness ğüşİöç test line", 14);
        assert!(lines.len() >= 2);
        for l in &lines {
            assert!(l.chars().count() <= 14, "line too wide: {l}");
        }
    }

    #[test]
    fn approx_tokens_estimates_sensibly() {
        assert_eq!(approx_tokens(""), 0);
        assert_eq!(approx_tokens("abcd"), 1);
        assert_eq!(approx_tokens("abcdefgh"), 2);
    }
}
