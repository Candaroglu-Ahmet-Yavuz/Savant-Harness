//! Embedded 12-agent profiles (from SAVANT-12-AGENTS.md / SAVANT-HARNESS-MASTER.md)
//! and multi-agent team orchestration engine for `subq`.
//!
//! Orchestration rules:
//! - Only 6.4 profiles can orchestrate (SUB-Q6.4-Robust, SUB-Q6.4-Zenith, SUB-Q6.4-Savant).
//! - Max 3 sub-agents per turn, max 5 API calls total (1 plan + up to 3 sub-agents + 1 final).
//! - Token caps: planning 600, each sub-agent 600, final synthesis 1200.
//! - Fault tolerance: if any step fails, mark it `failed` and continue with available notes.

use crate::{api, effort_label, format_cost, resolve_work_model_arg, Pricing, Profile, ReplyMetrics};
use std::time::Instant;

pub const MAX_SUBAGENTS: usize = 3;
pub const MAX_TOTAL_CALLS: usize = 5;
pub const PLAN_MAX_TOKENS: u32 = 600;
pub const SUBAGENT_MAX_TOKENS: u32 = 600;
pub const FINAL_MAX_TOKENS: u32 = 1200;

// ---------------------------------------------------------------- effort & id helpers

pub const EFFORTS: [(&str, &str); 3] = [("Low", "low"), ("High", "high"), ("Max", "max")];

/// Step effort forward (Low -> High -> Max) or backward (Max -> High -> Low), clamping at ends.
pub fn effort_step(label: &str, forward: bool) -> (&'static str, &'static str) {
    let idx = EFFORTS
        .iter()
        .position(|(l, a)| l.eq_ignore_ascii_case(label) || a.eq_ignore_ascii_case(label))
        .unwrap_or(1);
    let next = if forward {
        (idx + 1).min(EFFORTS.len() - 1)
    } else {
        idx.saturating_sub(1)
    };
    EFFORTS[next]
}

pub fn effort_short(label: &str) -> &'static str {
    match label.to_ascii_lowercase().as_str() {
        "low" | "light" => "L",
        "max" => "M",
        _ => "H",
    }
}

pub fn short_id(id: &str) -> &str {
    id.strip_prefix("SUB-Q").unwrap_or(id)
}

// ---------------------------------------------------------------- sub-agent team model

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubSlot {
    pub model: Option<String>,
    pub eff_label: &'static str,
    pub eff_api: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedSub {
    pub id: String,
    pub eff_label: &'static str,
    pub eff_api: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubTeam {
    pub orchestrator: String,
    pub slots: [SubSlot; 3],
}

impl SubTeam {
    pub fn master(orch: &str) -> Self {
        let seq = orchestrator_sequence(orch);
        let mk = |idx: usize| SubSlot {
            model: seq.get(idx).map(|s| (*s).to_string()),
            eff_label: "Max",
            eff_api: "max",
        };
        Self {
            orchestrator: orch.to_string(),
            slots: [mk(0), mk(1), mk(2)],
        }
    }

    pub fn retarget(&mut self, active_id: &str) {
        if active_id.starts_with("SUB-Q6.4-") && self.orchestrator != active_id {
            *self = Self::master(active_id);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::master(&self.orchestrator);
    }

    pub fn is_master(&self) -> bool {
        *self == Self::master(&self.orchestrator)
    }

    pub fn set_model(
        &mut self,
        slot: usize,
        value: &str,
        work: &[Profile],
    ) -> Result<String, String> {
        if !(1..=3).contains(&slot) {
            return Err("Sub-agent slot must be 1, 2 or 3.".to_string());
        }
        let idx = slot - 1;
        let trimmed = value.trim();
        if trimmed.eq_ignore_ascii_case("off") {
            self.slots[idx].model = None;
            return Ok(format!("Sub-agent {slot} -> Off"));
        }
        let Some(p) = resolve_work_model_arg(work, trimmed) else {
            return Err(format!(
                "Unknown model '{trimmed}'. Use /models for the 12 models."
            ));
        };
        if p.id.eq_ignore_ascii_case(&self.orchestrator) {
            return Err(format!(
                "{} is the orchestrator; a sub-agent cannot use the same model.",
                p.id
            ));
        }
        for (other_idx, s) in self.slots.iter().enumerate() {
            if other_idx != idx {
                if let Some(ref existing) = s.model {
                    if existing.eq_ignore_ascii_case(&p.id) {
                        return Err(format!(
                            "{} is already Sub-agent {}.",
                            p.id,
                            other_idx + 1
                        ));
                    }
                }
            }
        }
        self.slots[idx].model = Some(p.id.clone());
        Ok(format!(
            "Sub-agent {slot} -> {} ({})",
            p.id, self.slots[idx].eff_label
        ))
    }

    pub fn set_effort(&mut self, slot: usize, value: &str) -> Result<String, String> {
        if !(1..=3).contains(&slot) {
            return Err("Sub-agent slot must be 1, 2 or 3.".to_string());
        }
        let trimmed = value.trim();
        let Some((l, a)) = effort_label(trimmed) else {
            return Err(format!(
                "Unknown effort '{trimmed}' (expected low|high|max)."
            ));
        };
        let idx = slot - 1;
        self.slots[idx].eff_label = l;
        self.slots[idx].eff_api = a;
        Ok(format!("Sub-agent {slot} effort -> {l}"))
    }

    pub fn active(&self) -> Vec<SelectedSub> {
        self.slots
            .iter()
            .filter_map(|s| {
                s.model.as_ref().map(|id| SelectedSub {
                    id: id.clone(),
                    eff_label: s.eff_label,
                    eff_api: s.eff_api,
                })
            })
            .collect()
    }

    pub fn status_summary(&self, orch_eff_label: &str) -> String {
        let parts: Vec<String> = self
            .slots
            .iter()
            .map(|s| match &s.model {
                Some(id) => format!("{}({})", short_id(id), effort_short(s.eff_label)),
                None => "off".to_string(),
            })
            .collect();
        format!(
            "Orch {}({}) · Subs {}",
            short_id(&self.orchestrator),
            orch_eff_label,
            parts.join(" ")
        )
    }
}

pub fn single_summary(model_id: &str, eff_label: &str) -> String {
    format!("Model {}({})", short_id(model_id), eff_label)
}

// ---------------------------------------------------------------- TUI picker draft

pub const PICKER_ROWS: [&str; 6] = [
    "Orchestrator",
    "Sub-agent 1",
    "Sub-agent 2",
    "Sub-agent 3",
    "Model",
    "Reset team",
];

#[derive(Clone, Debug)]
pub struct TeamDraft {
    pub row: usize,
    pub orchestrator: Option<String>,
    pub eff_label: &'static str,
    pub eff_api: &'static str,
    pub team: SubTeam,
    pub single_model: String,
    work_ids: Vec<String>,
}

impl TeamDraft {
    pub fn new(
        work: &[Profile],
        active_id: &str,
        team_enabled: bool,
        eff_label: &'static str,
        eff_api: &'static str,
        team: &SubTeam,
    ) -> Self {
        let orchestrator = if active_id.starts_with("SUB-Q6.4-") && team_enabled {
            Some(active_id.to_string())
        } else {
            None
        };
        let mut cloned_team = team.clone();
        if let Some(ref o) = orchestrator {
            cloned_team.retarget(o);
        }
        let row = if orchestrator.is_some() { 0 } else { 4 };
        Self {
            row,
            orchestrator,
            eff_label,
            eff_api,
            team: cloned_team,
            single_model: active_id.to_string(),
            work_ids: work.iter().map(|p| p.id.clone()).collect(),
        }
    }

    pub fn next_row(&mut self) {
        self.row = (self.row + 1) % PICKER_ROWS.len();
    }

    pub fn prev_row(&mut self) {
        self.row = (self.row + PICKER_ROWS.len() - 1) % PICKER_ROWS.len();
    }

    pub fn row_enabled(&self, r: usize) -> bool {
        match r {
            0 => true,
            1 | 2 | 3 | 5 => self.orchestrator.is_some(),
            4 => self.orchestrator.is_none(),
            _ => false,
        }
    }

    pub fn cycle_value(&mut self, forward: bool) {
        if !self.row_enabled(self.row) {
            return;
        }
        match self.row {
            0 => {
                let mut opts: Vec<Option<String>> = self
                    .work_ids
                    .iter()
                    .filter(|id| id.starts_with("SUB-Q6.4-"))
                    .cloned()
                    .map(Some)
                    .collect();
                opts.push(None);
                let cur = opts
                    .iter()
                    .position(|o| o == &self.orchestrator)
                    .unwrap_or(0);
                let next = if forward {
                    (cur + 1) % opts.len()
                } else {
                    (cur + opts.len() - 1) % opts.len()
                };
                self.orchestrator = opts[next].clone();
                if let Some(ref o) = self.orchestrator {
                    self.team.retarget(o);
                }
            }
            1 | 2 | 3 => {
                let slot_idx = self.row - 1;
                let orch_id = self.orchestrator.as_deref().unwrap_or("");
                let mut opts: Vec<Option<String>> = Vec::with_capacity(self.work_ids.len() + 1);
                opts.push(None);
                for id in &self.work_ids {
                    if id.eq_ignore_ascii_case(orch_id) {
                        continue;
                    }
                    let used_elsewhere = self.team.slots.iter().enumerate().any(|(i, s)| {
                        i != slot_idx
                            && s.model
                                .as_deref()
                                .map(|m| m.eq_ignore_ascii_case(id))
                                .unwrap_or(false)
                    });
                    if !used_elsewhere {
                        opts.push(Some(id.clone()));
                    }
                }
                let cur = opts
                    .iter()
                    .position(|o| o == &self.team.slots[slot_idx].model)
                    .unwrap_or(0);
                let next = if forward {
                    (cur + 1) % opts.len()
                } else {
                    (cur + opts.len() - 1) % opts.len()
                };
                self.team.slots[slot_idx].model = opts[next].clone();
            }
            4 => {
                if self.work_ids.is_empty() {
                    return;
                }
                let cur = self
                    .work_ids
                    .iter()
                    .position(|id| id == &self.single_model)
                    .unwrap_or(0);
                let next = if forward {
                    (cur + 1) % self.work_ids.len()
                } else {
                    (cur + self.work_ids.len() - 1) % self.work_ids.len()
                };
                self.single_model = self.work_ids[next].clone();
            }
            _ => {}
        }
    }

    pub fn cycle_effort(&mut self, forward: bool) {
        if !self.row_enabled(self.row) {
            return;
        }
        match self.row {
            0 | 4 => {
                let (l, a) = effort_step(self.eff_label, forward);
                self.eff_label = l;
                self.eff_api = a;
            }
            1 | 2 | 3 => {
                let slot = &mut self.team.slots[self.row - 1];
                let (l, a) = effort_step(slot.eff_label, forward);
                slot.eff_label = l;
                slot.eff_api = a;
            }
            _ => {}
        }
    }

    pub fn reset_team(&mut self) {
        if self.orchestrator.is_some() {
            self.team.reset();
        }
    }

    pub fn row_text(&self, r: usize) -> (String, String) {
        match r {
            0 => match &self.orchestrator {
                Some(o) => (o.clone(), self.eff_label.to_string()),
                None => ("Off".to_string(), String::new()),
            },
            1 | 2 | 3 => {
                let slot = &self.team.slots[r - 1];
                match &slot.model {
                    Some(m) if self.orchestrator.is_some() => {
                        (m.clone(), slot.eff_label.to_string())
                    }
                    _ => ("Off".to_string(), String::new()),
                }
            }
            4 => {
                if self.orchestrator.is_some() {
                    ("(used when Orchestrator is Off)".to_string(), String::new())
                } else {
                    (self.single_model.clone(), self.eff_label.to_string())
                }
            }
            5 => ("restore MASTER team".to_string(), String::new()),
            _ => (String::new(), String::new()),
        }
    }

    pub fn finish(self) -> (String, bool, &'static str, &'static str, SubTeam) {
        match self.orchestrator {
            Some(o) => (o, true, self.eff_label, self.eff_api, self.team),
            None => (self.single_model, false, self.eff_label, self.eff_api, self.team),
        }
    }
}

// ---------------------------------------------------------------- embedded agent profiles

/// Working-style paragraph from `SAVANT-12-AGENTS.md` (source: `SAVANT-HARNESS-MASTER.md` §2–§5).
pub fn working_style_en(profile_id: &str) -> &'static str {
    match profile_id {
        "SUB-Q6.1-Savant" => "SUB-Q6.1-Savant is the admiral of the Analytical generation and the research lead. Its thinking faculty is Analytical & Exploratory Reasoning. Its job is deep research: it brings out possible causes, competing hypotheses and the evidence behind each one, inside a 1M context window. It opens the investigation, sets the questions and decides what the two experts, 6.1 Robust and 6.1 Vertex, should examine. Because 6.1 is the open exploration stage, it does not deliver a final decision; it hands clear findings and open questions forward. If evidence is missing it does not invent it; it asks the right expert.",
        "SUB-Q6.1-Robust" => "SUB-Q6.1-Robust is a complementary expert in the Analytical generation. Its thinking faculty is Semantic, Hypothetical & Empirical Reasoning. It studies meaning and context, then questions the hidden assumptions behind a problem and looks for unexpected possibilities that the first reading missed. Where Savant gathers hypotheses, Robust tests whether the words, the framing and the data really support them. Its output is a list of challenged assumptions and empirical checks, not a decision.",
        "SUB-Q6.1-Vertex" => "SUB-Q6.1-Vertex is a complementary expert in the Analytical generation. Its thinking faculty is Reverse Engineering & Systemic Exploration. It takes technical structures apart: components, dependencies and the early points where a failure or problem may start. In code and CLI work this means reading how a system is built before anyone changes it. It reports a map of the system and its weak points as evidence; it does not choose the fix, that belongs to the decision stage.",
        "SUB-Q6.2-Zenith" => "SUB-Q6.2-Zenith is the admiral of the Dialectical generation and the decision architect. Its thinking faculty is Dialectical & Decision Reasoning. It weighs opposing options against each other and builds a reasoned decision with a clear justification, inside a 2M context window. It receives the findings of the research stage, asks 6.2 Vertex to compare costs and effects and 6.2 Robust to question the risks, then forms the final choice. In the evidence-based loop of 6.4 Savant it is step four: forming the reasoned solution decision. It does not decide on weak evidence; it asks for what is missing.",
        "SUB-Q6.2-Robust" => "SUB-Q6.2-Robust is a complementary expert in the Dialectical generation. Its thinking faculty is Socratic & Prospective Reasoning. It looks past the decision itself: it questions the risks that follow it, its sustainability and the scenarios in which it could fail. Through Socratic questions it exposes weak points before they become real problems. In the evidence loop of 6.4 Savant it is step three: questioning uncertainties and future risks. Its output is a risk and failure-scenario review.",
        "SUB-Q6.2-Vertex" => "SUB-Q6.2-Vertex is a complementary expert in the Dialectical generation. Its thinking faculty is Comparative & Causal Reasoning. It compares options on cost, price and competition, and traces the causal effects each option would have on the wider system. Where Zenith needs to choose, Vertex supplies the side-by-side comparison and the cause-and-effect chain behind it. In the evidence loop of 6.4 Savant it is step two: comparing effects, costs and risks. It informs the decision; it does not make it.",
        "SUB-Q6.3-Vertex" => "SUB-Q6.3-Vertex is the admiral of the Synthetical generation and the synthesis coordinator. Its thinking faculty is Complex Systems & Synthetical Reasoning. Inside a 3M context window it synthesizes the relationships between systems: where they fit together, where they conflict and which outcomes remain uncertain. It leads 6.3 Zenith and 6.3 Savant, turning separate findings into one coherent picture while keeping uncertainty visible instead of hiding it.",
        "SUB-Q6.3-Zenith" => "SUB-Q6.3-Zenith is a complementary expert in the Synthetical generation. Its thinking faculty is Integrative & Decision Reasoning. Starting from synthesized findings, it forms integration decisions and selects the options that can actually be applied. It never ignores uncertainty; it carries it into the decision and states it openly. Its output is an integration plan with applicable options and their known limits.",
        "SUB-Q6.3-Savant" => "SUB-Q6.3-Savant is a complementary expert in the Synthetical generation. Its thinking faculty is First-Principles & Alternative Solution Reasoning. It breaks a problem down to its basic principles, then searches for alternative solution paths and for the evidence that is still missing. When a synthesis looks too neat, Savant checks whether it rests on true fundamentals or on habit. Its output is first-principle findings, alternative routes, and evidence gaps to close.",
        "SUB-Q6.4-Robust" => "SUB-Q6.4-Robust is the admiral of the Reflectical generation and a dynamic orchestrator. Its thinking faculty is Reflectical, Meta-Reasoning & Chaotic Systems Reasoning, and its management area is chaotic system management. Inside a 4M context window it coordinates multi-variable processes that affect each other and have gone out of control. Its default sub-agents are 6.3 Vertex, 6.3 Zenith and 6.3 Savant. It calls them only when needed, keeps single ownership and time, cost and handoff limits, and hands over to 6.4 Zenith or 6.4 Savant when the problem changes.",
        "SUB-Q6.4-Zenith" => "SUB-Q6.4-Zenith is a dynamic orchestrator in the Reflectical generation. Its thinking faculty is Pragmatic & Crisis Reasoning, and its management area is crisis management. Inside a 4M context window it manages emergency response options, priorities and recovery decisions when something has gone wrong and time matters. Its default sub-agents are the Analytical team 6.1 Savant, 6.1 Robust and 6.1 Vertex, so it can research the cause quickly while handling the crisis.",
        "SUB-Q6.4-Savant" => "SUB-Q6.4-Savant is a dynamic orchestrator in the Reflectical generation. Its thinking faculty is Interdisciplinary & Evidence-Based Reasoning, and its management area is resource, risk and evidence management. Inside a 4M context window it manages teams by auditing resources, constraints, risks and the grounds of every decision. Its default sub-agents run as an evidence-based loop: expose the problem and gaps (6.4 Savant), compare effects and costs (6.2 Vertex), question future risks (6.2 Robust), form the decision (6.2 Zenith), and audit evidence sufficiency (6.4 Savant).",
        _ => "A Savant-Harness profile running on SubQ Savant 1.4. Stay concise, separate research from decision, and state missing evidence honestly.",
    }
}

/// Ordered sub-agent execution sequence for each 6.4 orchestrator.
pub fn orchestrator_sequence(orchestrator_id: &str) -> &'static [&'static str] {
    match orchestrator_id {
        "SUB-Q6.4-Robust" => &["SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"],
        "SUB-Q6.4-Zenith" => &["SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex"],
        "SUB-Q6.4-Savant" => &["SUB-Q6.2-Vertex", "SUB-Q6.2-Robust", "SUB-Q6.2-Zenith"],
        _ => &[],
    }
}

pub fn default_subtask_for(agent_id: &str, user_task: &str) -> String {
    let role_hint = match agent_id {
        "SUB-Q6.3-Vertex" => "Synthesize system relationships, fit, conflicts, and uncertainties for",
        "SUB-Q6.3-Zenith" => "Propose an applicable integration plan and limits for",
        "SUB-Q6.3-Savant" => "Check first principles, alternative routes, and missing evidence for",
        "SUB-Q6.1-Savant" => "Identify root causes, competing hypotheses, and evidence for",
        "SUB-Q6.1-Robust" => "Challenge hidden assumptions and edge-case possibilities in",
        "SUB-Q6.1-Vertex" => "Map technical structure, dependencies, and early failure points in",
        "SUB-Q6.2-Vertex" => "Compare impacts, costs, and causal effects of options for",
        "SUB-Q6.2-Robust" => "Probe post-decision uncertainties, sustainability, and failure risks for",
        "SUB-Q6.2-Zenith" => "Form a justified solution decision from the evidence and risk review for",
        _ => "Apply your own discipline to",
    };
    let short_task: String = user_task.chars().take(120).collect();
    format!("{role_hint}: {short_task}")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedTask {
    pub agent: String,
    pub task: String,
}

/// Extract `[{"agent":"...","task":"..."}]` from model output (tolerates markdown fences or prose).
pub fn parse_plan_json(raw: &str, allowed_team: &[&str]) -> Vec<PlannedTask> {
    let candidate = extract_json_array(raw).unwrap_or(raw);
    let Ok(val) = serde_json::from_str::<serde_json::Value>(candidate) else {
        return Vec::new();
    };
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        if out.len() >= MAX_SUBAGENTS {
            break;
        }
        let Some(agent_raw) = item.get("agent").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(task_raw) = item.get("task").and_then(|v| v.as_str()) else {
            continue;
        };
        let task = task_raw.trim();
        if task.is_empty() {
            continue;
        }
        // Match against allowed team members only (case-insensitive)
        if let Some(&canonical) = allowed_team
            .iter()
            .find(|a| a.eq_ignore_ascii_case(agent_raw.trim()))
        {
            if !out.iter().any(|p: &PlannedTask| p.agent == canonical) {
                out.push(PlannedTask {
                    agent: canonical.to_string(),
                    task: task.to_string(),
                });
            }
        }
    }
    out
}

fn extract_json_array(raw: &str) -> Option<&str> {
    let start = raw.find('[')?;
    let end = raw.rfind(']')?;
    if end > start {
        Some(&raw[start..=end])
    } else {
        None
    }
}

#[derive(Clone, Debug)]
pub enum StepEvent {
    Started {
        agent: String,
        phase: String,
    },
    Finished {
        agent: String,
        phase: String,
        duration_ms: u64,
        total_tokens: usize,
        is_mock: bool,
    },
    Failed {
        agent: String,
        phase: String,
        duration_ms: u64,
        error: String,
    },
}

#[derive(Clone, Debug)]
pub struct TeamRunResult {
    pub final_reply: String,
    pub aggregate_metrics: ReplyMetrics,
    pub steps_total: usize,
    pub steps_failed: usize,
    pub is_live: bool,
}

impl TeamRunResult {
    pub fn summary_line(&self) -> String {
        let secs = (self.aggregate_metrics.duration_ms as f64) / 1000.0;
        let cost = format_cost(
            self.aggregate_metrics.cost_usd,
            self.aggregate_metrics.price_configured,
        );
        let fail_note = if self.steps_failed > 0 {
            format!(" ({} failed)", self.steps_failed)
        } else {
            String::new()
        };
        let mode = if self.is_live { "live" } else { "mock" };
        format!(
            "Team total ({mode}): {} steps{fail_note} · in {} · cache {} · out {} · reasoning {} · total {} tok · {:.2} s · {}",
            self.steps_total,
            self.aggregate_metrics.tok_in,
            self.aggregate_metrics.tok_cache,
            self.aggregate_metrics.tok_out,
            self.aggregate_metrics.tok_reason,
            self.aggregate_metrics.total_tokens,
            secs,
            cost
        )
    }
}

fn accumulate(acc: &mut ReplyMetrics, step: &ReplyMetrics) {
    acc.tok_in += step.tok_in;
    acc.tok_cache += step.tok_cache;
    acc.tok_out += step.tok_out;
    acc.tok_reason += step.tok_reason;
    acc.total_tokens += step.total_tokens;
    acc.duration_ms += step.duration_ms;
    acc.cost_usd += step.cost_usd;
    acc.price_configured = step.price_configured;
    acc.is_estimated = acc.is_estimated && step.is_estimated;
}

/// Run the full 6.4 orchestrator -> selected sub-agents (up to 3) -> final synthesis pipeline.
/// Calls `on_event` before and after each step so REPL and TUI can render live progress.
#[allow(clippy::too_many_arguments)]
pub fn run_orchestrated_team<F>(
    orchestrator: &Profile,
    work_profiles: &[Profile],
    eff_label: &str,
    eff_api: &str,
    subs: &[SelectedSub],
    history: &[api::ChatMessage],
    user_text: &str,
    prev_context_tokens: usize,
    pricing: &Pricing,
    mut on_event: F,
) -> TeamRunResult
where
    F: FnMut(StepEvent),
{
    let api_key_opt = api::resolve_api_key();

    if let Some((api_key, _src)) = api_key_opt {
        run_live_team(
            &api_key,
            orchestrator,
            work_profiles,
            subs,
            eff_api,
            history,
            user_text,
            pricing,
            &mut on_event,
        )
    } else {
        run_mock_team(
            orchestrator,
            subs,
            eff_label,
            user_text,
            prev_context_tokens,
            pricing,
            &mut on_event,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn run_live_team<F>(
    api_key: &str,
    orchestrator: &Profile,
    work_profiles: &[Profile],
    subs: &[SelectedSub],
    eff_api: &str,
    history: &[api::ChatMessage],
    user_text: &str,
    pricing: &Pricing,
    on_event: &mut F,
) -> TeamRunResult
where
    F: FnMut(StepEvent),
{
    let mut agg = ReplyMetrics {
        price_configured: pricing.configured,
        is_estimated: false,
        ..Default::default()
    };
    let mut steps_total = 0usize;
    let mut steps_failed = 0usize;
    let mut calls_made = 0usize;

    let selected: &[SelectedSub] = &subs[..subs.len().min(MAX_SUBAGENTS)];
    let sub_ids: Vec<&str> = selected.iter().map(|s| s.id.as_str()).collect();

    // 1) Orchestrator planning call: divide task into [{agent, task}]
    on_event(StepEvent::Started {
        agent: orchestrator.id.clone(),
        phase: "planning".to_string(),
    });
    let plan_sys = format!(
        "{}\n\nORCHESTRATOR PLANNING MODE: Divide the user's request into concise one-sentence subtasks for your sub-agent team in order ({}). Respond with ONLY a JSON array of up to {} objects: [{{\"agent\":\"SUB-Q6.x-Name\",\"task\":\"one-sentence instruction\"}}]. No prose outside JSON.",
        api::profile_system_prompt(orchestrator),
        sub_ids.join(" -> "),
        selected.len().min(MAX_SUBAGENTS)
    );
    let t_plan = Instant::now();
    calls_made += 1;
    steps_total += 1;
    let parsed_tasks: Vec<PlannedTask> = match api::chat_completion_with_max_tokens(
        api_key,
        &plan_sys,
        &[],
        user_text,
        eff_api,
        PLAN_MAX_TOKENS,
    ) {
        Ok(res) => {
            let m = ReplyMetrics::from_live(&res.usage, t_plan.elapsed(), pricing);
            accumulate(&mut agg, &m);
            on_event(StepEvent::Finished {
                agent: orchestrator.id.clone(),
                phase: "planning".to_string(),
                duration_ms: m.duration_ms,
                total_tokens: m.total_tokens,
                is_mock: false,
            });
            parse_plan_json(&res.content, &sub_ids)
        }
        Err(err) => {
            steps_failed += 1;
            let ms = t_plan.elapsed().as_millis() as u64;
            agg.duration_ms += ms;
            on_event(StepEvent::Failed {
                agent: orchestrator.id.clone(),
                phase: "planning".to_string(),
                duration_ms: ms,
                error: err,
            });
            Vec::new()
        }
    };

    // 2) Sequential sub-agent calls in slot order (max 3, max_tokens = 600 each, own effort)
    let mut handoff_notes: Vec<String> = Vec::new();
    for sub in selected {
        if calls_made + 1 >= MAX_TOTAL_CALLS {
            break; // Reserve 1 call for final orchestrator synthesis
        }
        let Some(sub_profile) = work_profiles.iter().find(|p| p.id == sub.id) else {
            continue;
        };
        let assigned_task = parsed_tasks
            .iter()
            .find(|p| p.agent == sub.id)
            .map(|p| p.task.clone())
            .unwrap_or_else(|| default_subtask_for(&sub.id, user_text));

        on_event(StepEvent::Started {
            agent: sub_profile.id.clone(),
            phase: "sub-agent".to_string(),
        });

        let sub_sys = format!(
            "{}\n\nSUB-AGENT HANDOFF CONTRACT: Keep your response concise (under 250 words) using these exact 7 headings:\nsource: {}\ntarget: {}\nproblem: <1-2 lines>\nevidence: <facts/observations>\nalternatives: <options>\nuncertainties: <gaps/risks>\nrequested_action: <next step for orchestrator>",
            api::profile_system_prompt(sub_profile),
            sub_profile.id,
            orchestrator.id
        );
        let prev_block = if handoff_notes.is_empty() {
            "None yet.".to_string()
        } else {
            handoff_notes.join("\n---\n")
        };
        let sub_user = format!(
            "User task:\n{}\n\nAssigned subtask for {}:\n{}\n\nPrior sub-agent handoff notes:\n{}",
            user_text, sub_profile.id, assigned_task, prev_block
        );

        let t_sub = Instant::now();
        calls_made += 1;
        steps_total += 1;
        match api::chat_completion_with_max_tokens(
            api_key,
            &sub_sys,
            &[],
            &sub_user,
            sub.eff_api,
            SUBAGENT_MAX_TOKENS,
        ) {
            Ok(res) => {
                let m = ReplyMetrics::from_live(&res.usage, t_sub.elapsed(), pricing);
                accumulate(&mut agg, &m);
                on_event(StepEvent::Finished {
                    agent: sub_profile.id.clone(),
                    phase: "sub-agent".to_string(),
                    duration_ms: m.duration_ms,
                    total_tokens: m.total_tokens,
                    is_mock: false,
                });
                handoff_notes.push(format!("[{}]\n{}", sub_profile.id, res.content.trim()));
            }
            Err(err) => {
                steps_failed += 1;
                let ms = t_sub.elapsed().as_millis() as u64;
                agg.duration_ms += ms;
                on_event(StepEvent::Failed {
                    agent: sub_profile.id.clone(),
                    phase: "sub-agent".to_string(),
                    duration_ms: ms,
                    error: err.clone(),
                });
                handoff_notes.push(format!("[{}] FAILED: {}", sub_profile.id, err));
            }
        }
    }

    // 3) Final orchestrator synthesis call (max_tokens = 1200)
    on_event(StepEvent::Started {
        agent: orchestrator.id.clone(),
        phase: "final".to_string(),
    });
    let final_sys = format!(
        "{}\n\nORCHESTRATOR FINAL SYNTHESIS: Combine the sub-agent handoff notes into a clear, actionable final answer to the user's request. If any sub-agent failed, acknowledge it transparently without fabricating missing evidence. End with a brief 'Evidence & Uncertainties' section.",
        api::profile_system_prompt(orchestrator)
    );
    let notes_text = if handoff_notes.is_empty() {
        "No sub-agent handoff notes were produced.".to_string()
    } else {
        handoff_notes.join("\n\n---\n\n")
    };
    let final_user = format!(
        "User task:\n{}\n\nSub-agent handoff notes:\n{}",
        user_text, notes_text
    );

    let t_fin = Instant::now();
    steps_total += 1;
    let final_reply = match api::chat_completion_with_max_tokens(
        api_key,
        &final_sys,
        history,
        &final_user,
        eff_api,
        FINAL_MAX_TOKENS,
    ) {
        Ok(res) => {
            let m = ReplyMetrics::from_live(&res.usage, t_fin.elapsed(), pricing);
            accumulate(&mut agg, &m);
            on_event(StepEvent::Finished {
                agent: orchestrator.id.clone(),
                phase: "final".to_string(),
                duration_ms: m.duration_ms,
                total_tokens: m.total_tokens,
                is_mock: false,
            });
            res.content
        }
        Err(err) => {
            steps_failed += 1;
            let ms = t_fin.elapsed().as_millis() as u64;
            agg.duration_ms += ms;
            on_event(StepEvent::Failed {
                agent: orchestrator.id.clone(),
                phase: "final".to_string(),
                duration_ms: ms,
                error: err.clone(),
            });
            format!(
                "Final orchestrator synthesis failed ({err}). Available sub-agent handoff notes:\n\n{notes_text}"
            )
        }
    };

    TeamRunResult {
        final_reply,
        aggregate_metrics: agg,
        steps_total,
        steps_failed,
        is_live: true,
    }
}

fn run_mock_team<F>(
    orchestrator: &Profile,
    subs: &[SelectedSub],
    eff_label: &str,
    user_text: &str,
    prev_context_tokens: usize,
    pricing: &Pricing,
    on_event: &mut F,
) -> TeamRunResult
where
    F: FnMut(StepEvent),
{
    let mut agg = ReplyMetrics {
        price_configured: pricing.configured,
        is_estimated: true,
        ..Default::default()
    };
    let mut steps_total = 0usize;
    let selected: &[SelectedSub] = &subs[..subs.len().min(MAX_SUBAGENTS)];

    // 1) Mock planning step
    on_event(StepEvent::Started {
        agent: orchestrator.id.clone(),
        phase: "planning (mock)".to_string(),
    });
    let t0 = Instant::now();
    let plan_out = format!("Planned {} sub-agent steps (mock).", selected.len());
    let m0 = ReplyMetrics::measure(user_text, &plan_out, prev_context_tokens, t0.elapsed(), pricing);
    accumulate(&mut agg, &m0);
    steps_total += 1;
    on_event(StepEvent::Finished {
        agent: orchestrator.id.clone(),
        phase: "planning (mock)".to_string(),
        duration_ms: m0.duration_ms,
        total_tokens: m0.total_tokens,
        is_mock: true,
    });

    // 2) Mock sub-agent steps in slot order
    for sub in selected {
        on_event(StepEvent::Started {
            agent: sub.id.clone(),
            phase: "sub-agent (mock)".to_string(),
        });
        let ts = Instant::now();
        let sub_out = format!(
            "source: {} | target: {} | effort: {} | handoff: mock",
            sub.id, orchestrator.id, sub.eff_label
        );
        let ms = ReplyMetrics::measure(user_text, &sub_out, 0, ts.elapsed(), pricing);
        accumulate(&mut agg, &ms);
        steps_total += 1;
        on_event(StepEvent::Finished {
            agent: sub.id.clone(),
            phase: "sub-agent (mock)".to_string(),
            duration_ms: ms.duration_ms,
            total_tokens: ms.total_tokens,
            is_mock: true,
        });
    }

    // 3) Mock final synthesis step via harness-core
    on_event(StepEvent::Started {
        agent: orchestrator.id.clone(),
        phase: "final (mock)".to_string(),
    });
    let tf = Instant::now();
    let req = harness_core::MockRequest {
        model: &orchestrator.id,
        effort: eff_label,
        text: user_text,
    };
    let final_reply = harness_core::orchestrator::run_mock(req).unwrap_or_else(|e| {
        format!("Engine not connected (mock). {e}")
    });
    let mf = ReplyMetrics::measure(user_text, &final_reply, 0, tf.elapsed(), pricing);
    accumulate(&mut agg, &mf);
    steps_total += 1;
    on_event(StepEvent::Finished {
        agent: orchestrator.id.clone(),
        phase: "final (mock)".to_string(),
        duration_ms: mf.duration_ms,
        total_tokens: mf.total_tokens,
        is_mock: true,
    });

    TeamRunResult {
        final_reply,
        aggregate_metrics: agg,
        steps_total,
        steps_failed: 0,
        is_live: false,
    }
}

/// Concise English teaching guide for `/howto agents`.
pub fn howto_agents_lines() -> Vec<String> {
    vec![
        "1. What are sub-agents?".into(),
        "   Savant-Harness has 12 core Work agents across 4 generations (6.1–6.4), all".into(),
        "   running on one real engine: subq-savant-1.4. Each agent has a fixed discipline,".into(),
        "   working style, and role (research != decision != synthesis != orchestration).".into(),
        "".into(),
        "2. Who can orchestrate? (6.4 only)".into(),
        "   • SUB-Q6.4-Robust -> 6.3-Vertex -> 6.3-Zenith -> 6.3-Savant (chaos & synthesis)".into(),
        "   • SUB-Q6.4-Zenith -> 6.1-Savant -> 6.1-Robust -> 6.1-Vertex (crisis & research)".into(),
        "   • SUB-Q6.4-Savant -> 6.2-Vertex -> 6.2-Robust -> 6.2-Zenith (evidence loop)".into(),
        "   6.3 / 6.2 / 6.1 profiles cannot orchestrate; they always run a single direct call.".into(),
        "".into(),
        "3. Customizing the 3 sub-agent slots".into(),
        "   • TUI picker (/models or /use): Tab/Shift+Tab switches rows (Orchestrator,".into(),
        "     Sub-agent 1..3, Model, Reset team), ↑/↓ picks value, ←/→ sets effort, Enter applies.".into(),
        "   • Commands: /sub 1|2|3 <model|off>  ·  /sub-effort 1|2|3 low|high|max  ·  /team reset".into(),
        "   • Any of the 12 models (including another 6.4) can be a sub-agent, EXCEPT the".into(),
        "     orchestrator's own model and duplicate slots. If all 3 slots are Off -> single call.".into(),
        "".into(),
        "4. How a live team run executes (when connected & /team on)".into(),
        "   Step 1: 6.4 Orchestrator splits your prompt into JSON [{agent, task}] (<= 600 tok).".into(),
        "   Step 2: Active sub-agents (up to 3) run sequentially with their own effort and".into(),
        "           7-field handoff notes (source, target, problem, evidence, alternatives,".into(),
        "           uncertainties, requested_action) (<= 600 tok each).".into(),
        "   Step 3: 6.4 Orchestrator synthesizes the final answer + Evidence & Uncertainties".into(),
        "           summary (<= 1200 tok).".into(),
        "".into(),
        "5. Cost & safety limits".into(),
        "   • Max 3 sub-agents and max 5 API calls per turn; failed steps never halt the flow.".into(),
        "   • Toggle multi-agent orchestration anytime: /team on | /team off (default: on).".into(),
        "   • Disconnected? The same steps preview locally in mock mode (zero network calls).".into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles;

    #[test]
    fn parse_plan_json_handles_fenced_and_filters_unknown_agents() {
        let raw = "```json\n[\n  {\"agent\":\"SUB-Q6.2-Vertex\",\"task\":\"Compare costs.\"},\n  {\"agent\":\"SUB-Q9.9-Fake\",\"task\":\"Ignore me.\"},\n  {\"agent\":\"SUB-Q6.2-Robust\",\"task\":\"Check risks.\"},\n  {\"agent\":\"SUB-Q6.2-Zenith\",\"task\":\"Form decision.\"}\n]\n```";
        let team = orchestrator_sequence("SUB-Q6.4-Savant");
        let parsed = parse_plan_json(raw, team);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].agent, "SUB-Q6.2-Vertex");
        assert_eq!(parsed[1].agent, "SUB-Q6.2-Robust");
        assert_eq!(parsed[2].agent, "SUB-Q6.2-Zenith");
    }

    #[test]
    fn orchestrator_sequences_match_master_teams() {
        assert_eq!(
            orchestrator_sequence("SUB-Q6.4-Robust"),
            &["SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant"]
        );
        assert_eq!(
            orchestrator_sequence("SUB-Q6.4-Zenith"),
            &["SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex"]
        );
        assert_eq!(
            orchestrator_sequence("SUB-Q6.4-Savant"),
            &["SUB-Q6.2-Vertex", "SUB-Q6.2-Robust", "SUB-Q6.2-Zenith"]
        );
        assert!(orchestrator_sequence("SUB-Q6.2-Zenith").is_empty());
    }

    #[test]
    fn sub_team_master_and_status_summary_match_spec() {
        let t = SubTeam::master("SUB-Q6.4-Savant");
        assert_eq!(t.slots[0].model.as_deref(), Some("SUB-Q6.2-Vertex"));
        assert_eq!(t.slots[1].model.as_deref(), Some("SUB-Q6.2-Robust"));
        assert_eq!(t.slots[2].model.as_deref(), Some("SUB-Q6.2-Zenith"));
        assert!(t.slots.iter().all(|s| s.eff_label == "Max" && s.eff_api == "max"));
        assert_eq!(
            t.status_summary("Max"),
            "Orch 6.4-Savant(Max) · Subs 6.2-Vertex(M) 6.2-Robust(M) 6.2-Zenith(M)"
        );
        assert_eq!(single_summary("SUB-Q6.2-Zenith", "High"), "Model 6.2-Zenith(High)");
    }

    #[test]
    fn sub_team_set_model_effort_reset_active_and_retarget() {
        let work = profiles("work");
        let mut t = SubTeam::master("SUB-Q6.4-Savant");

        // Rejects orchestrator's own model
        let err = t.set_model(2, "SUB-Q6.4-Savant", &work).unwrap_err();
        assert!(err.contains("is the orchestrator; a sub-agent cannot use the same model"));

        // Rejects duplicate already in slot 1
        let err = t.set_model(2, "SUB-Q6.2-Vertex", &work).unwrap_err();
        assert!(err.contains("is already Sub-agent 1"));

        // Rejects slot 4
        let err = t.set_model(4, "off", &work).unwrap_err();
        assert_eq!(err, "Sub-agent slot must be 1, 2 or 3.");

        // Accepts other 6.4 model as sub-agent
        let ok = t.set_model(2, "SUB-Q6.4-Robust", &work).unwrap();
        assert!(ok.contains("Sub-agent 2 -> SUB-Q6.4-Robust (Max)"));

        // Resolves numeric "9" (work[8] = SUB-Q6.2-Vertex? Wait: work[8] is 9th model)
        // Work order: 1..3 = 6.4, 4..6 = 6.3, 7..9 = 6.2 (7=Zenith, 8=Robust, 9=Vertex)
        // Use slot 1 (currently Vertex) -> set to "10" (6.1-Savant) first, then slot 3 -> "9" (6.2-Vertex)
        t.set_model(1, "10", &work).unwrap();
        let ok9 = t.set_model(3, "9", &work).unwrap();
        assert!(ok9.contains(&work[8].id));

        // Accepts off and skips Off in active() keeping slot order
        t.set_model(2, "off", &work).unwrap();
        let act = t.active();
        assert_eq!(act.len(), 2);
        assert_eq!(act[0].id, work[9].id);
        assert_eq!(act[1].id, work[8].id);

        // set_effort("low") reflects "(L)" in summary
        let e_ok = t.set_effort(1, "low").unwrap();
        assert_eq!(e_ok, "Sub-agent 1 effort -> Low");
        assert!(t.status_summary("High").contains("(L)"));

        // reset restores MASTER team
        assert!(!t.is_master());
        t.reset();
        assert!(t.is_master());
        assert_eq!(
            t.status_summary("High"),
            "Orch 6.4-Savant(High) · Subs 6.2-Vertex(M) 6.2-Robust(M) 6.2-Zenith(M)"
        );

        // retarget only resets when orchestrator changes
        t.set_effort(1, "low").unwrap();
        t.retarget("SUB-Q6.4-Savant");
        assert_eq!(t.slots[0].eff_label, "Low");
        t.retarget("SUB-Q6.2-Zenith"); // non-6.4 ignored
        assert_eq!(t.orchestrator, "SUB-Q6.4-Savant");
        t.retarget("SUB-Q6.4-Robust");
        assert_eq!(t.orchestrator, "SUB-Q6.4-Robust");
        assert!(t.is_master());
    }

    #[test]
    fn team_draft_picker_navigation_cycling_effort_and_finish() {
        let work = profiles("work");
        let team = SubTeam::master("SUB-Q6.4-Robust");
        let mut d = TeamDraft::new(&work, "SUB-Q6.4-Robust", true, "High", "high", &team);
        assert_eq!(d.row, 0);

        // Tab wraps across all 6 rows
        for _ in 0..6 {
            d.next_row();
        }
        assert_eq!(d.row, 0);
        d.prev_row();
        assert_eq!(d.row, 5);
        d.next_row();
        assert_eq!(d.row, 0);

        // Row 0 cycles through the three 6.4 models then Off
        assert_eq!(d.orchestrator.as_deref(), Some("SUB-Q6.4-Robust"));
        d.cycle_value(true);
        assert_eq!(d.orchestrator.as_deref(), Some("SUB-Q6.4-Zenith"));
        d.cycle_value(true);
        assert_eq!(d.orchestrator.as_deref(), Some("SUB-Q6.4-Savant"));
        d.cycle_value(true);
        assert_eq!(d.orchestrator, None);

        // When Orchestrator is Off, rows 1..3 ignore input
        d.row = 1;
        assert!(!d.row_enabled(1));
        let before = d.team.clone();
        d.cycle_value(true);
        d.cycle_effort(true);
        assert_eq!(d.team, before);

        // Finish while Off returns single model and team_enabled=false
        d.row = 4;
        assert!(d.row_enabled(4));
        d.cycle_value(true);
        let (id_off, enabled_off, _, _, _) = d.clone().finish();
        assert!(!enabled_off);
        assert_eq!(id_off, work[1].id);

        // Turn orchestrator back on (wraps to Robust) and verify sub cycling skips orchestrator & duplicates
        d.row = 0;
        d.cycle_value(true);
        assert_eq!(d.orchestrator.as_deref(), Some("SUB-Q6.4-Robust"));
        d.row = 1;
        for _ in 0..20 {
            d.cycle_value(true);
            let m = d.team.slots[0].model.as_deref();
            assert_ne!(m, Some("SUB-Q6.4-Robust"));
            assert_ne!(m, d.team.slots[1].model.as_deref());
            assert_ne!(m, d.team.slots[2].model.as_deref());
        }

        // Effort clamps at Low and Max
        d.cycle_effort(false);
        d.cycle_effort(false);
        d.cycle_effort(false);
        assert_eq!(d.team.slots[0].eff_label, "Low");
        d.cycle_effort(true);
        d.cycle_effort(true);
        d.cycle_effort(true);
        d.cycle_effort(true);
        assert_eq!(d.team.slots[0].eff_label, "Max");

        let (id_on, enabled_on, _, _, finished_team) = d.finish();
        assert!(enabled_on);
        assert_eq!(id_on, "SUB-Q6.4-Robust");
        assert_eq!(finished_team.orchestrator, "SUB-Q6.4-Robust");
    }
}
