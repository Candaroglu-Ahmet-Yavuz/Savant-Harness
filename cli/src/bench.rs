//! `/verify` (one task through the check-and-retry loop) and `subq bench`
//! (the same tasks with and without the loop, scored by hidden tests).

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use harness_core::verify::{self, Outcome, Turn};
pub use harness_core::verify::describe;
use serde::Deserialize;
use serde_json::json;

use crate::api;

const CODER: &str = "You are a careful Python programmer.";
const PLAIN_RULES: &str = "Answer with one ```python block containing the complete solution and nothing that runs on its own.";

#[derive(Default)]
pub struct Spent {
    pub calls: usize,
    pub tokens: usize,
}

/// One engine reply to the exchange so far. The account allows ten requests at
/// once, so a rate limit is waited out (up to ten minutes).
fn ask(key: &str, system: &str, effort: &str, turns: &[Turn], spent: &mut Spent, python: bool) -> Result<String, String> {
    let (last, before) = turns.split_last().ok_or("empty exchange")?;
    let history: Vec<api::ChatMessage> = before
        .iter()
        .map(|(role, content)| api::ChatMessage { role: (*role).to_string(), content: content.clone(), agent: None })
        .collect();
    let mut waits = std::iter::repeat_n(15, 40);
    // A dropped connection is retried a few times, not for ever.
    let mut drops = 2;
    loop {
        let reply = if python {
            api::chat_with_tools(key, system, &history, &last.1, effort, None, true, &mut |s| eprintln!("{s}")).map(|(reply, _, calls)| (reply, calls))
        } else {
            api::chat_completion_stream(key, system, &history, &last.1, effort, &mut |_| {}).map(|reply| (reply, 1))
        };
        match reply {
            Ok((reply, calls)) => {
                spent.calls += calls;
                spent.tokens += reply.usage.total_tokens;
                return Ok(reply.content);
            }
            // Do not replay an entire tool exchange after a partial failure.
            Err(e) if python => return Err(e),
            Err(e) if e.contains("429") => match waits.next() {
                Some(s) => std::thread::sleep(Duration::from_secs(s)),
                None => return Err(e),
            },
            Err(e) if e.contains("Network error") && drops > 0 => drops -= 1,
            Err(e) => return Err(e),
        }
    }
}

/// Solve one task with the loop, as the given agent.
pub fn solve_task(key: &str, persona: &str, effort: &str, tries: usize, task: &str) -> Result<(Outcome, Spent), String> {
    solve_task_with_python(key, persona, effort, tries, task, false)
}

fn solve_task_with_python(key: &str, persona: &str, effort: &str, tries: usize, task: &str, python: bool) -> Result<(Outcome, Spent), String> {
    let system = if persona.is_empty() { CODER } else { persona };
    let mut spent = Spent::default();
    let outcome = verify::solve(task, tries, &mut |turns| ask(key, system, effort, turns, &mut spent, python))?;
    Ok((outcome, spent))
}

#[derive(Deserialize)]
struct Item {
    id: String,
    prompt: String,
    tests: String,
    /// Empty when the set ships no solution (HumanEval).
    #[serde(default)]
    reference: String,
}

fn passes(code: Option<&str>, tests: &str) -> bool {
    code.is_some_and(|c| verify::run_python(c, Some(tests)).is_ok_and(|r| r.passed))
}

#[derive(Deserialize)]
struct Answer {
    id: String,
    code: String,
}

/// Score programs written elsewhere (JSON lines: id, code) with the same hidden tests.
pub fn score(file: &Path, answers: &Path) -> Result<String, String> {
    fn lines<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("{} line {}: {e}", path.display(), n + 1)))
            .collect()
    }
    let items: Vec<Item> = lines(file)?;
    let answers: Vec<Answer> = lines(answers)?;
    let valid: Vec<&Item> = items.iter().filter(|i| i.reference.is_empty() || passes(Some(&i.reference), &i.tests)).collect();
    let mut failed = Vec::new();
    let mut missing = 0;
    for item in &valid {
        match answers.iter().find(|a| a.id == item.id) {
            None => missing += 1,
            Some(a) if !passes(Some(&a.code), &item.tests) => failed.push(item.id.as_str()),
            Some(_) => {}
        }
    }
    Ok(format!(
        "{} of {} passed ({missing} unanswered); failed: {}",
        valid.len() - failed.len() - missing,
        valid.len(),
        if failed.is_empty() { "none".to_string() } else { failed.join(" ") }
    ))
}

fn check_execution_mode(out: &Path, python: bool) -> Result<(), String> {
    let text = match std::fs::read_to_string(out) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    for row in text.lines().filter(|line| !line.trim().is_empty()) {
        let row: serde_json::Value = serde_json::from_str(row).map_err(|e| e.to_string())?;
        if (row["execution"] == "with code execution") != python {
            return Err("Output has results from a different Python mode; choose another --out.".into());
        }
    }
    Ok(())
}

fn label_execution(row: &mut serde_json::Value, python: bool) {
    if python { row["execution"] = json!("with code execution"); }
}

/// One answer per task, no checking loop: the same conditions as a model
/// that is asked once. Every answer is kept in `out`.
pub fn run_once(key: &str, file: &Path, out: &Path, effort: &str, persona: &str, python: bool) -> Result<String, String> {
    check_execution_mode(out, python)?;
    let system = if persona.is_empty() { CODER } else { persona };
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let items: Vec<Item> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let valid: Vec<Item> = items.into_iter().filter(|i| i.reference.is_empty() || passes(Some(&i.reference), &i.tests)).collect();
    // A rerun keeps what was already answered and asks only the rest.
    let kept: Vec<serde_json::Value> = std::fs::read_to_string(out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|r: &serde_json::Value| r.get("error").is_none() && r.get("pass").is_some())
        .collect();
    let todo: Vec<&Item> = valid.iter().filter(|i| !kept.iter().any(|r| r["id"] == i.id.as_str())).collect();
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(kept);
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| loop {
                let Some(item) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let mut spent = Spent::default();
                let asked = Instant::now();
                let mut row = match ask(key, system, effort, &[("user", format!("{}\n\n{PLAIN_RULES}", item.prompt))], &mut spent, python) {
                    Ok(reply) => {
                        let code = verify::extract_python(&reply);
                        let pass = passes(code.as_deref(), &item.tests);
                        eprintln!("{} {} ({:.0} s)", item.id, if pass { "PASS" } else { "FAIL" }, asked.elapsed().as_secs_f64());
                        json!({"id": item.id, "pass": pass, "tokens": spent.tokens, "calls": spent.calls, "code": code})
                    }
                    Err(e) => {
                        eprintln!("{} ERROR {e}", item.id);
                        json!({"id": item.id, "error": e})
                    }
                };
                label_execution(&mut row, python);
                let mut rows = rows.lock().expect("rows");
                rows.push(row);
                // Written as it goes, so a stop loses nothing.
                let so_far: String = rows.iter().map(|r| format!("{r}\n")).collect();
                let _ = std::fs::write(out, so_far);
            });
        }
    });
    let mut rows = rows.into_inner().map_err(|e| e.to_string())?;
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    let body: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(out, body).map_err(|e| format!("{}: {e}", out.display()))?;
    let ids = |want: &dyn Fn(&serde_json::Value) -> bool| rows.iter().filter(|r| want(r)).filter_map(|r| r["id"].as_str()).collect::<Vec<_>>().join(" ");
    Ok(format!(
        "{} of {} passed with one answer; failed: {}; errors: {}; time: {:.0} s",
        rows.iter().filter(|r| r["pass"] == true).count(),
        valid.len(),
        ids(&|r| r["pass"] == false),
        ids(&|r| r.get("error").is_some()),
        started.elapsed().as_secs_f64()
    ))
}

/// Run every task twice: one plain answer, and the loop. The hidden tests only
/// score the two final programs.
pub fn run_bench(key: &str, file: &Path, out: &Path, effort: &str, tries: usize, persona: &str, python: bool) -> Result<String, String> {
    check_execution_mode(out, python)?;
    // With an agent, both arms answer as that agent; without, as a bare coder.
    let system = if persona.is_empty() { CODER } else { persona };
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let items: Vec<Item> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("line {}: {e}", n + 1)))
        .collect::<Result<_, _>>()?;
    let total = items.len();
    // A task counts only if its own reference solution passes its tests.
    let valid: Vec<Item> = items.into_iter().filter(|i| i.reference.is_empty() || passes(Some(&i.reference), &i.tests)).collect();
    if valid.is_empty() {
        return Err("No task has a reference that passes its tests.".to_string());
    }
    // Like the one-answer run: a rerun asks only what is missing.
    let kept: Vec<serde_json::Value> = std::fs::read_to_string(out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|r: &serde_json::Value| r.get("error").is_none() && r.get("loop_pass").is_some())
        .collect();
    let todo: Vec<&Item> = valid.iter().filter(|i| !kept.iter().any(|r| r["id"] == i.id.as_str())).collect();
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(kept);
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| loop {
                let Some(item) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let mut plain = Spent::default();
                let raw = ask(key, system, effort, &[("user", format!("{}\n\n{PLAIN_RULES}", item.prompt))], &mut plain, python);
                let raw_pass = raw.as_ref().is_ok_and(|r| passes(verify::extract_python(r).as_deref(), &item.tests));
                let looped = solve_task_with_python(key, persona, effort, tries, &item.prompt, python);
                let mut row = match (&raw, looped) {
                    (Ok(_), Ok((outcome, spent))) => json!({
                        "id": item.id, "raw_pass": raw_pass, "loop_pass": passes(outcome.code.as_deref(), &item.tests),
                        "verified": outcome.verified, "tries": outcome.tries,
                        "raw_tokens": plain.tokens, "raw_calls": plain.calls, "loop_tokens": spent.tokens, "loop_calls": spent.calls,
                    }),
                    (raw, looped) => json!({"id": item.id, "error": raw.as_ref().err().cloned().or_else(|| looped.err())}),
                };
                eprintln!("{row}");
                label_execution(&mut row, python);
                let mut rows = rows.lock().expect("rows");
                rows.push(row);
                let so_far: String = rows.iter().map(|r| format!("{r}\n")).collect();
                let _ = std::fs::write(out, so_far);
            });
        }
    });
    let mut rows = rows.into_inner().map_err(|e| e.to_string())?;
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    let body: String = rows.iter().map(|r| format!("{r}\n")).collect();
    std::fs::write(out, body).map_err(|e| format!("{}: {e}", out.display()))?;
    let done: Vec<_> = rows.iter().filter(|r| r.get("error").is_none()).collect();
    let count = |k: &str| done.iter().filter(|r| r[k] == true).count();
    let sum = |k: &str| done.iter().filter_map(|r| r[k].as_u64()).sum::<u64>();
    let wrong_but_verified = done.iter().filter(|r| r["verified"] == true && r["loop_pass"] == false).count();
    let lost = done.iter().filter(|r| r["raw_pass"] == true && r["loop_pass"] == false).count();
    let gained = done.iter().filter(|r| r["raw_pass"] == false && r["loop_pass"] == true).count();
    Ok(format!(
        "tasks: {total} in file, {} with a valid reference, {} finished\nplain engine: {} passed\nwith the loop: {} passed (gained {gained}, lost {lost})\nverified by the loop: {}, of which wrong: {wrong_but_verified}\ntokens: plain {} / loop {}\ntime: {:.0} s\nresults: {}",
        valid.len(),
        done.len(),
        count("raw_pass"),
        count("loop_pass"),
        count("verified"),
        sum("raw_tokens"),
        sum("loop_tokens"),
        started.elapsed().as_secs_f64(),
        out.display()
    ))
}

/// Questions with one right answer (multiple choice or a number), in the
/// `soru / secenekler / altin` form of the downloaded public sets.
#[derive(Deserialize)]
struct Quiz {
    id: String,
    soru: String,
    #[serde(default)]
    secenekler: Vec<String>,
    altin: serde_json::Value,
}

fn gold(q: &Quiz) -> String {
    q.altin.as_str().map_or_else(|| q.altin.to_string(), str::to_string)
}

fn quiz_prompt(q: &Quiz) -> String {
    let options: String = q.secenekler.iter().enumerate().map(|(i, o)| format!("\n{}. {o}", (b'A' + i as u8) as char)).collect();
    let kind = if q.secenekler.is_empty() { "the final number" } else { "the letter of the correct option" };
    format!("{}\n{options}\n\nEnd your reply with one line in exactly this form, giving {kind}:\nANSWER: <value>", q.soru)
}

/// The value after the last "ANSWER:", without markup.
fn answer_of(reply: &str) -> Option<String> {
    let rest = &reply[reply.to_ascii_uppercase().rfind("ANSWER:")? + 7..];
    let line = rest.lines().next()?.trim_matches(|c: char| c.is_whitespace() || "*`$.".contains(c));
    (!line.is_empty()).then(|| line.to_string())
}

fn right(q: &Quiz, answer: Option<&str>) -> bool {
    let (Some(a), g) = (answer, gold(q)) else { return false };
    // Grids and lists are compared as values.
    if g.starts_with("[[") {
        let parse = |t: &str| serde_json::from_str::<serde_json::Value>(t).ok();
        return parse(a).is_some() && parse(a) == parse(&g);
    }
    let bare = |t: &str| t.trim().trim_matches(|c: char| "()[]<>".contains(c)).to_string();
    let (a, g) = (&bare(a), bare(&g));
    // A lettered option with its text after it ("(E) only 5") counts as its letter when the key is a single letter.
    let letter = |t: &str| {
        let t = t.trim().trim_start_matches('(');
        let mut chars = t.chars();
        match (chars.next(), chars.next()) {
            (Some(c), Some(')')) if c.is_ascii_alphabetic() => Some(c.to_string()),
            _ => None,
        }
    };
    if g.chars().count() == 1 && g.chars().all(|c| c.is_ascii_alphabetic()) {
        if let Some(l) = letter(a) {
            return l.eq_ignore_ascii_case(&g);
        }
    }
    let number = |t: &str| t.replace([',', ' '], "").parse::<f64>().ok();
    match (number(a), number(&g)) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-9,
        _ => a.eq_ignore_ascii_case(&g),
    }
}

pub fn is_quiz(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|t| t.lines().next().is_some_and(|l| l.contains("\"altin\"")))
}

fn quiz_items(file: &Path) -> Result<Vec<Quiz>, String> {
    std::fs::read_to_string(file)
        .map_err(|e| format!("{}: {e}", file.display()))?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect()
}

fn quiz_total(total: usize, rows: &[serde_json::Value]) -> String {
    let passed = rows.iter().filter(|r| r["pass"] == true).count();
    let failed = rows.iter().filter(|r| r["pass"] == false).count();
    format!("{passed} of {total} passed; wrong: {failed}; unanswered: {}", total - passed - failed)
}

/// Ask each question once; a rerun asks only what has no answer yet.
pub fn run_quiz(key: &str, file: &Path, out: &Path, effort: &str, persona: &str, python: bool) -> Result<String, String> {
    check_execution_mode(out, python)?;
    let system = if persona.is_empty() { "You answer exam questions carefully." } else { persona };
    let items = quiz_items(file)?;
    let kept: Vec<serde_json::Value> = std::fs::read_to_string(out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .filter(|r: &serde_json::Value| r.get("pass").is_some())
        .collect();
    let todo: Vec<&Quiz> = items.iter().filter(|q| !kept.iter().any(|r| r["id"] == q.id.as_str())).collect();
    let next = AtomicUsize::new(0);
    let rows = Mutex::new(kept);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| loop {
                let Some(q) = todo.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
                let mut spent = Spent::default();
                let mut row = match ask(key, system, effort, &[("user", quiz_prompt(q))], &mut spent, python) {
                    Ok(reply) => {
                        let answer = answer_of(&reply);
                        let pass = right(q, answer.as_deref());
                        eprintln!("{} {}", q.id, if pass { "PASS" } else { "FAIL" });
                        json!({"id": q.id, "pass": pass, "answer": answer, "tokens": spent.tokens, "calls": spent.calls})
                    }
                    Err(e) => {
                        eprintln!("{} ERROR {e}", q.id);
                        json!({"id": q.id, "error": e})
                    }
                };
                label_execution(&mut row, python);
                let mut rows = rows.lock().expect("rows");
                rows.push(row);
                let so_far: String = rows.iter().map(|r| format!("{r}\n")).collect();
                let _ = std::fs::write(out, so_far);
            });
        }
    });
    let rows = rows.into_inner().map_err(|e| e.to_string())?;
    Ok(quiz_total(items.len(), &rows))
}

/// Score saved answers: one `{"id", "answer"}` per line.
pub fn score_quiz(file: &Path, answers: &Path) -> Result<String, String> {
    let items = quiz_items(file)?;
    let text = std::fs::read_to_string(answers).map_err(|e| format!("{}: {e}", answers.display()))?;
    let given: Vec<serde_json::Value> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("{} line {}: {e}", answers.display(), n + 1)))
        .collect::<Result<_, _>>()?;
    let rows: Vec<serde_json::Value> = items
        .iter()
        .filter_map(|q| {
            let row = given.iter().find(|r| r["id"] == q.id.as_str())?;
            let a = row["answer"].as_str().map_or_else(|| row["answer"].to_string(), str::to_string);
            Some(json!({"pass": right(q, Some(a.trim()))}))
        })
        .collect();
    Ok(quiz_total(items.len(), &rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_results_cannot_mix_with_plain_results() {
        let out = std::env::temp_dir().join(format!("subq-python-mode-{}.jsonl", std::process::id()));
        let mut row = json!({"id":"synthetic","pass":true});
        label_execution(&mut row, true);
        assert_eq!(row["execution"], "with code execution");
        std::fs::write(&out, format!("{row}\n")).unwrap();
        let enabled = check_execution_mode(&out, true);
        let disabled = check_execution_mode(&out, false);
        std::fs::remove_file(&out).unwrap();
        assert!(enabled.is_ok() && disabled.is_err());
    }

    #[test]
    fn reads_and_scores_quiz_answers() {
        let q = |gold: &str, options: usize| Quiz { id: "q".into(), soru: "?".into(), secenekler: vec!["x".into(); options], altin: json!(gold) };
        assert_eq!(answer_of("so it is\n**ANSWER: C**").as_deref(), Some("C"));
        assert_eq!(answer_of("Answer: 1,000.").as_deref(), Some("1,000"));
        assert!(right(&q("1000", 0), Some("1,000")) && right(&q("C", 4), Some("c")));
        assert!(!right(&q("C", 4), Some("B")) && !right(&q("33", 0), None));
        assert!(right(&q("(A)", 0), answer_of("ANSWER: A").as_deref()));
        assert!(right(&q("(E)", 0), Some("(E) only 5")) && !right(&q("(E)", 0), Some("(F) only 5")));
        assert!(right(&q("yes, unknown, no", 0), Some("<yes, unknown, no>")));
        assert!(right(&q("[[1,2],[3,0]]", 0), answer_of("ANSWER: [[1, 2], [3, 0]]").as_deref()));
        assert!(!right(&q("[[1,2]]", 0), Some("[[2,1]]")));
        assert!(quiz_prompt(&q("A", 2)).contains("\nA. x\nB. x"));
    }

    #[test]
    fn an_unverified_answer_is_said_to_be_so() {
        let mut outcome = Outcome { code: Some("x = 1\n".into()), verified: false, tries: 3, problem: "checks failed".into() };
        assert!(describe(&outcome).contains("NOT verified after 3 tries. checks failed"));
        outcome.verified = true;
        assert!(describe(&outcome).contains("Checked:") && !describe(&outcome).contains("NOT verified"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn answers_written_elsewhere_get_the_same_tests() {
        let dir = std::env::temp_dir().join(format!("subq-score-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let item = |id: &str| json!({"id": id, "prompt": "p", "tests": "assert f() == 1", "reference": "def f():\n    return 1\n"}).to_string();
        std::fs::write(dir.join("q"), format!("{}\n{}\n{}\n", item("a"), item("b"), item("c"))).unwrap();
        let answer = |id: &str, n: u8| json!({"id": id, "code": format!("def f():\n    return {n}\n")}).to_string();
        std::fs::write(dir.join("a"), format!("{}\n{}\n", answer("a", 1), answer("b", 2))).unwrap();
        assert_eq!(score(&dir.join("q"), &dir.join("a")).unwrap(), "1 of 3 passed (1 unanswered); failed: b");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn hidden_tests_score_only_what_really_runs() {
        assert!(passes(Some("def f():\n    return 1\n"), "assert f() == 1"));
        assert!(!passes(Some("def f():\n    return 2\n"), "assert f() == 1"));
        assert!(!passes(None, "assert True"));
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn hidden_tests_refuse_to_run_without_linux_sandbox() {
        assert!(!passes(Some("def f():\n    return 1\n"), "assert f() == 1"));
    }
}
