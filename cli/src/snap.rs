//! SubQ Snap: the decision model each Work Zenith may consult. The model writes
//! the questions, `subq` calls the Decisions API and prints Snap's numbers
//! exactly as returned, then the model explains in its own words.

use crate::api::{self, ChatCompletionResult, ChatMessage};
use serde_json::{Map, Value};

pub const MAX_QUESTIONS: usize = 8;

/// Passes a streamed answer on unless it opens like a Snap request (or a code
/// block that may hold one), which the reader should not see half written.
#[derive(Default)]
pub struct Gate {
    held: String,
    open: bool,
}

impl Gate {
    pub fn push(&mut self, piece: &str, show: &mut dyn FnMut(&str)) {
        if self.open {
            return show(piece);
        }
        self.held.push_str(piece);
        let start = self.held.trim_start();
        if !start.is_empty() && !start.starts_with('{') && !start.starts_with('`') {
            self.open = true;
            show(&self.held);
        }
    }
}

/// Which Snap each Zenith asks.
pub fn model_for(profile_id: &str) -> Option<&'static str> {
    match profile_id {
        "SUB-Q6.2-Zenith" => Some("subq-snap-1.1"),
        "SUB-Q6.3-Zenith" => Some("subq-snap-1.2"),
        "SUB-Q6.4-Zenith" => Some("subq-snap-1.3"),
        _ => None,
    }
}

pub fn guide(snap: &str) -> String {
    format!(
        "Decision model: SubQ Snap ({snap}).\n\
Snap returns calibrated probabilities for judgments. Use it when the user's question turns on a judgment: a yes/no gate, picking between named options, or rating on a scale (urgency, risk, fit, priority). Do not use it for facts, writing, code or open discussion; answer those yourself.\n\
To ask Snap, reply with ONLY this JSON and no other text: {{\"snap\":{{\"state\":\"<the facts to judge>\",\"questions\":{{\"<name>\":{{...}}}}}}}}\n\
Question types (\"type\", \"instructions\" is the question, \"criteria\" is required):\n\
- noul, a yes/no gate: {{\"type\":\"noul\",\"instructions\":\"Does the outage affect paying customers?\",\"criteria\":{{\"true\":\"customers cannot use the product\",\"false\":\"only internal users\"}}}}\n\
- choice, 2 or more named options: {{\"type\":\"choice\",\"instructions\":\"Which team should act first?\",\"criteria\":{{\"operations\":\"servers and networks\",\"support\":null}}}}\n\
- score, 2 to 10 ordered levels, lowest first: {{\"type\":\"score\",\"instructions\":\"How severe is it?\",\"criteria\":[\"cosmetic\",\"degraded\",\"down for some\",\"down for all\"]}}\n\
Writing good questions: one judgment per question, split broad ones, ask related ones together (1 to {MAX_QUESTIONS}). \"state\" holds only the facts from the conversation that matter, stated neutrally: add no facts, no opinion of yours and no expected answer. Give every option or level a clear, distinct meaning. Write in the user's language.\n\
Reading answers: noul is the probability of yes (0 to 1; near 0.5 is uncertain). choice gives the picked option, every option's probability and a confidence. score is a weighted level position (0 is the first level) and may fall between levels. Outputs can vary between calls and SubQ gives no official thresholds: when confidence is low, a noul is near 0.5 or a mistake would be costly, say so and advise a human check.\n\
After Snap answers, explain the result in plain words, give your own reasoning and say where you agree or disagree. Snap's numbers are already shown to the user, so never invent or change numbers."
    )
}

/// `None`: a normal answer. `Some(None)`: a Snap request that cannot be sent.
pub fn parse_request(reply: &str) -> Option<Option<Value>> {
    let mut t = reply.trim();
    if let Some(inner) = t.strip_prefix("```").and_then(|r| r.strip_suffix("```")) {
        t = inner.trim_start_matches(|c: char| c.is_ascii_alphabetic()).trim();
    }
    if !t.starts_with('{') || !t.contains("\"snap\"") {
        return None;
    }
    let request = serde_json::from_str::<Value>(t).ok().and_then(|v| v.get("snap").cloned());
    Some(request.filter(valid_request))
}

fn valid_request(request: &Value) -> bool {
    let has_state = match request.get("state") {
        Some(Value::String(s)) => !s.trim().is_empty(),
        Some(Value::Object(_) | Value::Array(_)) => true,
        _ => false,
    };
    let Some(questions) = request.get("questions").and_then(Value::as_object) else {
        return false;
    };
    has_state
        && (1..=MAX_QUESTIONS).contains(&questions.len())
        && questions.values().all(valid_question)
}

fn valid_question(q: &Value) -> bool {
    let asked = q.get("instructions").and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty());
    let criteria = q.get("criteria");
    let shaped = match q.get("type").and_then(Value::as_str) {
        Some("noul") => criteria.is_some_and(Value::is_object),
        Some("choice") => criteria.and_then(Value::as_object).is_some_and(|c| c.len() >= 2),
        Some("score") => criteria.and_then(Value::as_array).is_some_and(|c| (2..=10).contains(&c.len())),
        _ => false,
    };
    asked && shaped
}

fn percent(v: Option<&Value>) -> String {
    v.and_then(Value::as_f64).map_or_else(|| "?".into(), |p| format!("{:.1}%", p * 100.0))
}

fn answer_line(a: &Value) -> String {
    match a.get("type").and_then(Value::as_str) {
        Some("noul") => format!("yes {}", percent(a.get("noul"))),
        Some("choice") => {
            let mut all: Vec<(&String, &Value)> =
                a.get("probabilities").and_then(Value::as_object).map(|m| m.iter().collect()).unwrap_or_default();
            all.sort_by(|x, y| y.1.as_f64().unwrap_or(0.0).total_cmp(&x.1.as_f64().unwrap_or(0.0)));
            let listed: Vec<String> = all.iter().map(|(n, p)| format!("{n} {}", percent(Some(p)))).collect();
            format!(
                "{} ({}) · confidence {}",
                a.get("choice").and_then(Value::as_str).unwrap_or("?"),
                listed.join(", "),
                percent(a.get("confidence"))
            )
        }
        Some("score") => {
            let score = a.get("score").and_then(Value::as_f64).unwrap_or(0.0);
            let legend = a.get("legend").and_then(Value::as_object);
            let top = legend.map_or(0, |l| l.len().saturating_sub(1));
            let nearest = legend
                .and_then(|l| l.get(&(score.round() as i64).to_string()))
                .and_then(Value::as_str)
                .unwrap_or("");
            format!("{score:.2} of {top} → \"{nearest}\" · confidence {}", percent(a.get("confidence")))
        }
        _ => "no answer".into(),
    }
}

pub fn format_answers(snap: &str, request: &Value, answers: &Map<String, Value>) -> String {
    let mut out = format!("Snap decision ({snap})");
    if let Some(questions) = request.get("questions").and_then(Value::as_object) {
        for (name, q) in questions {
            let asked = q.get("instructions").and_then(Value::as_str).unwrap_or(name);
            let line = answers.get(name).map_or_else(|| "no answer".into(), answer_line);
            out.push_str(&format!("\n• {asked}\n   {line}"));
        }
    }
    out
}

fn add_usage(second: &mut ChatCompletionResult, first: &ChatCompletionResult) {
    second.usage.prompt_tokens += first.usage.prompt_tokens;
    second.usage.cached_tokens += first.usage.cached_tokens;
    second.usage.completion_tokens += first.usage.completion_tokens;
    second.usage.reasoning_tokens += first.usage.reasoning_tokens;
    second.usage.total_tokens += first.usage.total_tokens;
}

/// A normal answer is returned unchanged; a Snap request is sent once and the
/// model then answers with the result.
pub fn answer(
    api_key: &str,
    snap: &str,
    history: &[ChatMessage],
    text: &str,
    first: ChatCompletionResult,
    // (earlier turns, note for the model, Snap block to show first) -> reply
    ask: &mut dyn FnMut(&[ChatMessage], &str, &str) -> Result<ChatCompletionResult, String>,
) -> Result<ChatCompletionResult, String> {
    let Some(request) = parse_request(&first.content) else {
        return Ok(first);
    };
    let mut block = String::new();
    let note = match request {
        None => format!(
            "That Snap request was not valid (1 to {MAX_QUESTIONS} questions, each with type, instructions and criteria). Answer my message directly in plain language, without JSON."
        ),
        Some(request) => match api::decide(api_key, snap, &request) {
            Ok(reply) => {
                let answers = reply.get("answers").and_then(Value::as_object).cloned().unwrap_or_default();
                block = format_answers(snap, &request, &answers);
                format!(
                    "Snap results (JSON): {}\nNow answer my previous message in my language: explain the result and give your own reasoning. Do not ask Snap again, do not output JSON and do not repeat the numbers table.",
                    Value::Object(answers)
                )
            }
            Err(e) => {
                block = format!("Snap decision ({snap}) was not available: {e}");
                "Snap is not available. Answer my previous message yourself in my language, without JSON, and do not guess probabilities.".into()
            }
        },
    };

    let mut turns: Vec<ChatMessage> = history.to_vec();
    turns.push(ChatMessage { role: "user".into(), content: text.to_string(), agent: None });
    turns.push(ChatMessage { role: "assistant".into(), content: first.content.clone(), agent: None });
    let mut second = ask(&turns, &note, &block)?;
    add_usage(&mut second, &first);
    if parse_request(&second.content).is_some() {
        second.content = "The model did not add an explanation.".into();
    }
    if !block.is_empty() {
        second.content = format!("{block}\n\n{}", second.content);
    }
    Ok(second)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn each_zenith_has_its_snap() {
        assert_eq!(model_for("SUB-Q6.2-Zenith"), Some("subq-snap-1.1"));
        assert_eq!(model_for("SUB-Q6.3-Zenith"), Some("subq-snap-1.2"));
        assert_eq!(model_for("SUB-Q6.4-Zenith"), Some("subq-snap-1.3"));
        assert_eq!(model_for("SUB-Q6.4-Robust"), None);
    }

    #[test]
    fn holds_back_what_may_be_a_request() {
        let feed = |pieces: &[&str]| {
            let (mut gate, mut shown) = (Gate::default(), String::new());
            pieces.iter().for_each(|p| gate.push(p, &mut |s| shown.push_str(s)));
            shown
        };
        assert_eq!(feed(&[" ", "{\"snap\"", ":{}}"]), "");
        assert_eq!(feed(&[" ", "Mer", "haba"]), " Merhaba");
    }

    #[test]
    fn tells_answers_from_requests() {
        assert!(parse_request("The answer is {\"snap\": 1}.").is_none());
        assert_eq!(parse_request("{\"snap\":{\"state\":\"x\",\"questions\":{}}}"), Some(None));
        let ok = "```json\n{\"snap\":{\"state\":\"x\",\"questions\":{\"u\":{\"type\":\"noul\",\"instructions\":\"Urgent?\",\"criteria\":{}}}}}\n```";
        assert!(matches!(parse_request(ok), Some(Some(_))));
    }

    #[test]
    fn prints_snap_numbers_as_returned() {
        let request = json!({"questions":{"sev":{"instructions":"How severe?"}}});
        let answers = json!({"sev":{"type":"score","score":1.86,"legend":{"0":"low","1":"mid","2":"high"},"confidence":0.79}});
        let out = format_answers("subq-snap-1.1", &request, answers.as_object().unwrap());
        assert!(out.contains("How severe?"));
        assert!(out.contains("1.86 of 2 → \"high\" · confidence 79.0%"), "{out}");
    }
}
