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
fn ask(key: &str, system: &str, effort: &str, turns: &[Turn], spent: &mut Spent) -> Result<String, String> {
    let (last, before) = turns.split_last().ok_or("empty exchange")?;
    let history: Vec<api::ChatMessage> = before
        .iter()
        .map(|(role, content)| api::ChatMessage { role: (*role).to_string(), content: content.clone(), agent: None })
        .collect();
    let mut waits = std::iter::repeat_n(15, 40);
    // A dropped connection is retried a few times, not for ever.
    let mut drops = 2;
    loop {
        match api::chat_completion_stream(key, system, &history, &last.1, effort, &mut |_| {}) {
            Ok(reply) => {
                spent.calls += 1;
                spent.tokens += reply.usage.total_tokens;
                return Ok(reply.content);
            }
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
    let system = if persona.is_empty() { CODER } else { persona };
    let mut spent = Spent::default();
    let outcome = verify::solve(task, tries, &mut |turns| ask(key, system, effort, turns, &mut spent))?;
    Ok((outcome, spent))
}

#[derive(Deserialize)]
struct Item {
    id: String,
    prompt: String,
    tests: String,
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
    let valid: Vec<&Item> = items.iter().filter(|i| passes(Some(&i.reference), &i.tests)).collect();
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

/// One answer per task, no checking loop: the same conditions as a model
/// that is asked once. Every answer is kept in `out`.
pub fn run_once(key: &str, file: &Path, out: &Path, effort: &str, persona: &str) -> Result<String, String> {
    let system = if persona.is_empty() { CODER } else { persona };
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let items: Vec<Item> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| e.to_string()))
        .collect::<Result<_, _>>()?;
    let valid: Vec<Item> = items.into_iter().filter(|i| passes(Some(&i.reference), &i.tests)).collect();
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
                let row = match ask(key, system, effort, &[("user", format!("{}\n\n{PLAIN_RULES}", item.prompt))], &mut spent) {
                    Ok(reply) => {
                        let code = verify::extract_python(&reply);
                        let pass = passes(code.as_deref(), &item.tests);
                        eprintln!("{} {} ({:.0} s)", item.id, if pass { "PASS" } else { "FAIL" }, asked.elapsed().as_secs_f64());
                        json!({"id": item.id, "pass": pass, "tokens": spent.tokens, "code": code})
                    }
                    Err(e) => {
                        eprintln!("{} ERROR {e}", item.id);
                        json!({"id": item.id, "error": e})
                    }
                };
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
pub fn run_bench(key: &str, file: &Path, out: &Path, effort: &str, tries: usize, persona: &str) -> Result<String, String> {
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
    let valid: Vec<Item> = items.into_iter().filter(|i| passes(Some(&i.reference), &i.tests)).collect();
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
                let raw = ask(key, system, effort, &[("user", format!("{}\n\n{PLAIN_RULES}", item.prompt))], &mut plain);
                let raw_pass = raw.as_ref().is_ok_and(|r| passes(verify::extract_python(r).as_deref(), &item.tests));
                let looped = solve_task(key, persona, effort, tries, &item.prompt);
                let row = match (&raw, looped) {
                    (Ok(_), Ok((outcome, spent))) => json!({
                        "id": item.id, "raw_pass": raw_pass, "loop_pass": passes(outcome.code.as_deref(), &item.tests),
                        "verified": outcome.verified, "tries": outcome.tries,
                        "raw_tokens": plain.tokens, "loop_tokens": spent.tokens, "loop_calls": spent.calls,
                    }),
                    (raw, looped) => json!({"id": item.id, "error": raw.as_ref().err().cloned().or_else(|| looped.err())}),
                };
                eprintln!("{row}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unverified_answer_is_said_to_be_so() {
        let mut outcome = Outcome { code: Some("x = 1\n".into()), verified: false, tries: 3, problem: "checks failed".into() };
        assert!(describe(&outcome).contains("NOT verified after 3 tries. checks failed"));
        outcome.verified = true;
        assert!(describe(&outcome).contains("Checked:") && !describe(&outcome).contains("NOT verified"));
    }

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

    #[test]
    fn hidden_tests_score_only_what_really_runs() {
        assert!(passes(Some("def f():\n    return 1\n"), "assert f() == 1"));
        assert!(!passes(Some("def f():\n    return 2\n"), "assert f() == 1"));
        assert!(!passes(None, "assert True"));
    }
}
