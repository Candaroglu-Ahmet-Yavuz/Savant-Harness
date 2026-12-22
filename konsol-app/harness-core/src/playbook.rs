//! The system map: notes for one field, added only when the message is about it.
//! The text lives in `shared/system-map.json`, the same for the app and `subq`.
use serde_json::Value;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Detailed methods, one file per kind of task. The user's file of the same
/// name in `user_dir()` replaces the built-in one.
const BUILT_IN: &[(&str, &str)] = &[
    ("aime", include_str!("../../shared/methods/aime.md")),
    ("arc", include_str!("../../shared/methods/arc.md")),
    ("bbeh", include_str!("../../shared/methods/bbeh.md")),
    ("code", include_str!("../../shared/methods/code.md")),
    ("decision", include_str!("../../shared/methods/decision.md")),
    ("economics", include_str!("../../shared/methods/economics.md")),
    ("gpqa", include_str!("../../shared/methods/gpqa.md")),
    ("gsm8k", include_str!("../../shared/methods/gsm8k.md")),
    ("instruction", include_str!("../../shared/methods/instruction.md")),
    ("longbench", include_str!("../../shared/methods/longbench.md")),
    ("math", include_str!("../../shared/methods/math.md")),
    ("mmlu-pro", include_str!("../../shared/methods/mmlu-pro.md")),
];
/// The agent these methods belong to.
pub const METHOD_AGENT: &str = "SUB-Q6.4-Robust";
/// The twelve Work agents share the method files and thinking cards.
pub const METHOD_AGENTS: [&str; 12] = [
    METHOD_AGENT, "SUB-Q6.4-Zenith", "SUB-Q6.4-Savant",
    "SUB-Q6.3-Vertex", "SUB-Q6.3-Zenith", "SUB-Q6.3-Savant",
    "SUB-Q6.2-Zenith", "SUB-Q6.2-Robust", "SUB-Q6.2-Vertex",
    "SUB-Q6.1-Savant", "SUB-Q6.1-Robust", "SUB-Q6.1-Vertex",
];
const MAX_METHOD_BYTES: usize = 20_000;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Method {
    pub name: String,
    pub title: String,
    /// True when the user's own file is in use.
    pub custom: bool,
    pub text: String,
}

/// Where the user adds or edits methods.
pub fn user_dir() -> Option<PathBuf> {
    crate::paths::config_dir().map(|c| c.join("methods"))
}

fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("---\r\n").or_else(|| text.strip_prefix("---\n"))?;
    if let Some((head, body)) = rest.split_once("\r\n---\r\n") {
        return Some((head, body));
    }
    if let Some((head, body)) = rest.split_once("\n---\n") {
        return Some((head, body));
    }
    rest.split_once("\r\n---").or_else(|| rest.split_once("\n---"))
}

fn header<'a>(text: &'a str, key: &str) -> &'a str {
    let block = split_frontmatter(text).map_or("", |(head, _)| head);
    block.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')).map_or("", str::trim)
}

fn body(text: &str) -> &str {
    split_frontmatter(text).map_or(text, |(_, rest)| rest).trim()
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Built-in methods, replaced or extended by the files in `dir`.
pub fn methods(dir: Option<&Path>) -> Vec<Method> {
    let make = |name: &str, text: String, custom: bool| {
        let title = Some(header(&text, "title")).filter(|t| !t.is_empty()).unwrap_or(name).to_string();
        Method { name: name.to_string(), title, custom, text }
    };
    let mut all: Vec<Method> = BUILT_IN.iter().map(|(name, text)| make(name, (*text).to_string(), false)).collect();
    for entry in dir.and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten() {
        let path = entry.path();
        let Some(name) = path.file_stem().and_then(|s| s.to_str()).filter(|n| valid_name(n)) else { continue };
        let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_METHOD_BYTES as u64);
        if path.extension().is_none_or(|x| x != "md") || !small {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(&path) {
            all.retain(|m| m.name != name);
            all.push(make(name, text, true));
        }
    }
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// Save the user's version of a method (or a new one).
pub fn save(dir: &Path, name: &str, text: &str) -> Result<(), String> {
    if !valid_name(name) {
        return Err("Use small letters, digits and hyphens for a method name.".into());
    }
    if text.len() > MAX_METHOD_BYTES {
        return Err("A method file is at most 20 KB.".into());
    }
    std::fs::create_dir_all(dir).and_then(|()| std::fs::write(dir.join(format!("{name}.md")), text)).map_err(|e| e.to_string())
}

/// Drop the user's version; a built-in method comes back.
pub fn reset(dir: &Path, name: &str) -> Result<(), String> {
    if !valid_name(name) {
        return Err("Unknown method.".into());
    }
    match std::fs::remove_file(dir.join(format!("{name}.md"))) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// What to add to the system prompt for this message: the short notes of the
/// system map, and for Robust also the method file that fits.
pub fn notes_for(model: &str, message: &str) -> Option<String> {
    notes_from(user_dir().as_deref(), model, message)
}

fn notes_from(dir: Option<&Path>, model: &str, message: &str) -> Option<String> {
    if !METHOD_AGENTS.contains(&model) {
        return select(message);
    }
    let lower = message.to_lowercase();
    let tokens = tokens(&lower);
    let method = methods(dir)
        .into_iter()
        .map(|m| (2 * matches(header(&m.text, "strong"), &lower, &tokens) + matches(header(&m.text, "weak"), &lower, &tokens), m))
        .filter(|(score, _)| *score >= 2)
        .max_by_key(|(score, _)| *score)
        .map(|(_, m)| format!("## Method for this message\n{}", body(&m.text)));
    // The method file shapes the work, the thinking cards the reasoning, the system map adds the field.
    let parts: Vec<String> = [method, thinking(message), select(message)].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

fn library() -> &'static Value {
    static LIBRARY: OnceLock<Value> = OnceLock::new();
    LIBRARY.get_or_init(|| serde_json::from_str(include_str!("../../shared/thinking-methods.json")).expect("thinking-methods.json is valid"))
}

/// Exam questions rarely name a method, so their form chooses: options, formulas.
fn by_form(text: &str) -> &'static [&'static str] {
    let text = format!(" {}", text.replace('\n', " "));
    let options = [" a) ", " b) ", " c) "].iter().all(|mark| text.contains(mark));
    let formulas = ["$$", "\\frac", "\\("].iter().any(|mark| text.contains(mark));
    match (options, formulas) {
        (true, true) => &["first-principles", "reflective"],
        (true, false) => &["analysis", "reflective"],
        (false, true) => &["first-principles", "decomposition"],
        (false, false) => &[],
    }
}

/// At most two thinking-method cards for the words of the message.
/// The file order breaks ties: the narrower methods come first.
fn thinking(message: &str) -> Option<String> {
    let text = message.to_lowercase();
    let tokens = tokens(&text);
    let mut hits: Vec<(usize, &Value)> = library()["methods"]
        .as_array()?
        .iter()
        .map(|m| {
            let score = words(&m["triggers"]).filter(|k| found(k, &text, &tokens)).map(|k| 1 + usize::from(k.contains(' '))).sum();
            (score, m)
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    if hits.is_empty() {
        let fallback = by_form(&text);
        let all = library()["methods"].as_array()?;
        hits = fallback.iter().filter_map(|id| all.iter().find(|m| m["id"] == **id)).map(|m| (0, m)).collect();
    } else if hits.len() == 1 {
        // One matched word must not drop the check the form of the question asks for.
        let all = library()["methods"].as_array()?;
        let form = by_form(&text).iter().find(|id| hits[0].1["id"] != **id);
        hits.extend(form.and_then(|id| all.iter().find(|m| m["id"] == *id)).map(|m| (0, m)));
    }
    let cards: Vec<String> = hits
        .iter()
        .take(2)
        .map(|(_, m)| {
            let field = |key: &str| m[key].as_str().unwrap_or_default();
            format!("{}: {}\nSteps: {}\nSlip: {}", field("name"), field("what"), words(&m["steps"]).collect::<Vec<_>>().join(" "), field("slip"))
        })
        .collect();
    (!cards.is_empty()).then(|| format!("## Thinking method for this message\n{}", cards.join("\n\n")))
}

fn tokens(text: &str) -> HashSet<&str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '+').filter(|t| !t.is_empty()).collect()
}

/// One word must be a whole word; a phrase (a key with a space, quote, tag bracket or colon) may appear anywhere.
fn found(key: &str, text: &str, tokens: &HashSet<&str>) -> bool {
    if key.contains([' ', '\'', '<', ':']) { text.contains(key) } else { tokens.contains(key) }
}

fn matches(list: &str, text: &str, tokens: &HashSet<&str>) -> usize {
    list.split(',').map(str::trim).filter(|k| !k.is_empty() && found(k, text, tokens)).count()
}

fn map() -> &'static Value {
    static MAP: OnceLock<Value> = OnceLock::new();
    MAP.get_or_init(|| serde_json::from_str(include_str!("../../shared/system-map.json")).expect("system-map.json is valid"))
}

fn words(list: &Value) -> impl Iterator<Item = &str> {
    list.as_array().into_iter().flatten().filter_map(Value::as_str)
}

/// The notes for at most two fields the message is about, or `None`.
pub fn select(message: &str) -> Option<String> {
    let text = message.to_lowercase();
    let tokens = tokens(&text);
    let has = |key: &str| found(key, &text, &tokens);
    let mut hits: Vec<(usize, &Value)> = map()["domains"]
        .as_array()?
        .iter()
        .map(|d| (2 * words(&d["strong"]).filter(|k| has(k)).count() + words(&d["weak"]).filter(|k| has(k)).count(), d))
        .filter(|(score, _)| *score >= 2)
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0));
    let notes: Vec<String> = hits
        .iter()
        .take(2)
        .map(|(_, d)| {
            let part = |name: &str, label: &str| {
                let lines: String = words(&d[name]).map(|w| format!("\n- {w}")).collect();
                if lines.is_empty() { String::new() } else { format!("\n{label}:{lines}") }
            };
            format!("## For this message: {}{}{}{}", d["title"].as_str().unwrap_or(""), part("route", "Route"), part("checks", "Check"), part("sources", "Sources"))
        })
        .collect();
    (!notes.is_empty()).then(|| notes.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::select;

    #[test]
    fn picks_the_field_of_the_message() {
        assert!(select("Solve for x: the quadratic equation x^2 - 1 = 0").unwrap().contains("Algebra"));
        let inflation = select("What is the latest inflation figure in the euro area?").unwrap();
        assert!(inflation.contains("Economics") && inflation.contains("Current figures") && inflation.contains("eurostat"));
    }

    #[test]
    fn robust_gets_its_method_and_the_user_can_change_it() {
        let dir = std::env::temp_dir().join(format!("savant-methods-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ask = "Solve this AIME problem.";
        let own = super::notes_from(Some(&dir), super::METHOD_AGENT, ask).unwrap();
        assert!(own.starts_with("## Method for this message") && own.contains("0 to 999"), "{own}");
        // The 6.4 Zenith and Savant share the method; other agents keep the short notes of the system map.
        assert!(super::notes_from(Some(&dir), "SUB-Q6.4-Zenith", ask).unwrap().starts_with("## Method for this message"));
        assert!(super::notes_from(Some(&dir), "SUB-Q6.4-Stark", ask).unwrap().starts_with("## For this message"));
        super::save(&dir, "aime", "---\ntitle: Mine\nstrong: aime\n---\nMy own way.").unwrap();
        assert!(super::notes_from(Some(&dir), super::METHOD_AGENT, ask).unwrap().contains("My own way."));
        super::reset(&dir, "aime").unwrap();
        assert!(super::notes_from(Some(&dir), super::METHOD_AGENT, ask).unwrap().contains("0 to 999"));
        assert!(super::save(&dir, "../escape", "x").is_err());
        assert_eq!(super::notes_from(Some(&dir), super::METHOD_AGENT, "Hazır mısın?"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn small_talk_gets_nothing() {
        assert_eq!(select("Hazır mısın?"), None);
        assert_eq!(select("Thanks, that was a good answer."), None);
    }

    #[test]
    fn parses_crlf_frontmatter() {
        let crlf = "---\r\ntitle: Mine\r\nstrong: aime\r\n---\r\nBody line.\r\n";
        assert_eq!(super::header(crlf, "title"), "Mine");
        assert_eq!(super::header(crlf, "strong"), "aime");
        assert_eq!(super::body(crlf), "Body line.");
    }
}

#[cfg(test)]
mod both_notes {
    use super::*;

    #[test]
    fn robust_gets_the_method_and_the_field_notes() {
        let dir = std::env::temp_dir().join(format!("savant-both-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("zzz-test.md"), "strong: qqzzqq\nweak: \n\nDo the test step.").unwrap();
        let message = "qqzzqq algebra polynomial quadratic inequality";
        let field = select(message).expect("a field of the system map matches");
        let notes = notes_from(Some(&dir), METHOD_AGENT, message).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(notes.starts_with("## Method for this message"));
        assert!(notes.ends_with(&field));
    }
}

#[cfg(test)]
mod thinking_cards {
    use super::*;

    #[test]
    fn every_method_is_complete_and_matches_its_own_triggers() {
        let all = library()["methods"].as_array().unwrap();
        assert_eq!(all.len(), 14);
        for m in all {
            assert!(["id", "name", "what", "use_when", "slip"].iter().all(|k| m[*k].as_str().is_some_and(|v| !v.is_empty())));
            assert!(words(&m["steps"]).count() >= 3);
            for trigger in words(&m["triggers"]) {
                assert_eq!(trigger, trigger.to_lowercase());
                assert!(thinking(&format!("x {trigger} x")).is_some(), "{trigger}");
            }
        }
    }

    #[test]
    fn the_form_of_a_question_chooses_when_no_word_does() {
        let options = thinking("Which of these fits? A) one B) two C) three").unwrap();
        assert!(options.contains("Analysis:") && options.contains("Reflective:"));
        let formula = thinking("Solve $$3x = 6$$ for x.").unwrap();
        assert!(formula.contains("First principles:"));
    }

    #[test]
    fn a_word_naming_a_change_calls_the_opposition_method() {
        let cards = thinking("Which idea drove the reformers in this renaissance text? A) one B) two C) three").unwrap();
        assert!(cards.contains("Dialectical:"), "{cards}");
    }

    #[test]
    fn one_matched_word_keeps_the_card_of_the_form() {
        let cards = thinking("Which did the reformers hold? A) one B) two C) three").unwrap();
        assert!(cards.contains("Dialectical:") && cards.contains("Analysis:"), "{cards}");
    }

    #[test]
    fn a_long_document_question_loads_the_long_document_method() {
        let message = "<document>\nThe policy of the board: the decision must be made by vote.\n</document>\n\nQuestion: Which option follows from Table 1?\nA one\nB two";
        let notes = notes_from(None, METHOD_AGENT, message).unwrap_or_default();
        assert!(notes.contains("## Method for this message") && notes.contains("Long documents"), "{notes}");
    }

    #[test]
    fn words_like_input_and_output_do_not_load_the_code_method() {
        let notes = notes_from(None, METHOD_AGENT, "Which input changes the output of an economy? A) x B) y C) z");
        assert!(!notes.unwrap_or_default().contains("## Method for this message"));
    }

    #[test]
    fn at_most_two_cards_and_none_for_a_greeting() {
        assert!(thinking("Hello, how are you?").is_none());
        let many = thinking("What if the base rate differs? Diagnose the root cause and give both sides.").unwrap();
        assert_eq!(many.matches("\nSteps: ").count(), 2);
        let notes = notes_from(None, METHOD_AGENT, "Find the root cause of this failure.").unwrap();
        assert!(notes.contains("Abduction:"));
        for agent in ["SUB-Q6.4-Zenith", "SUB-Q6.4-Savant"] {
            assert!(notes_from(None, agent, "Find the root cause of this failure.").unwrap().contains("Abduction:"), "{agent}");
        }
        assert!(!notes_from(None, "SUB-Q6.4-Stark", "Find the root cause of this failure.").unwrap_or_default().contains("Thinking method"));
    }
}
