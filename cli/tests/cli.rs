use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("SUBQ_FORCE_MOCK", "1")
        .args(args)
        .output()
        .expect("run subq")
}

fn run_home(args: &[&str], home: &std::path::Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(args)
        .env("HOME", home)
        .env("SUBQ_FORCE_MOCK", "1")
        .output()
        .expect("run subq with HOME")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn models_lists_12_work_models_in_catalog_order() {
    let out = run(&["models"]);
    assert!(out.status.success());
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().filter(|l| l.contains("SUB-Q")).collect();
    assert_eq!(lines.len(), 12, "12 models expected: {text}");
    assert!(!text.contains("Stark"), "chat profiles hidden by default: {text}");
    let pos = |needle: &str| text.find(needle).unwrap();
    assert!(pos("SUB-Q6.4-Robust") < pos("SUB-Q6.4-Zenith"));
    assert!(pos("SUB-Q6.4-Savant") < pos("SUB-Q6.3-Vertex"));
    assert!(pos("SUB-Q6.2-Vertex") < pos("SUB-Q6.1-Savant"));
}

#[test]
fn subagents_rejects_non_64_orchestrator() {
    let out = run(&["subagents", "--orchestrator", "SUB-Q6.2-Zenith"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("Only 6.4 models can orchestrate"), "{err}");
    let ok = run(&["subagents", "--orchestrator", "SUB-Q6.4-Savant"]);
    assert!(ok.status.success());
    assert!(stdout(&ok).contains("SUB-Q6.2-Zenith"));
}

#[test]
fn models_json_and_area_filter() {
    let out = run(&["models", "--area", "work", "--json"]);
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    let arr = v.as_array().unwrap();
    assert_eq!(arr.len(), 12);
    assert_eq!(arr[0]["id"], "SUB-Q6.4-Robust");
    assert_eq!(arr[0]["context"], "4M");
}

#[test]
fn models_details_shows_context() {
    let out = run(&["models", "--area", "chat", "--details"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("Reflectical"));
}

#[test]
fn agents_lists_12_agents_and_4_bots() {
    let out = run(&["agents"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("SUB-Q6.1-Savant*"));
    assert!(text.contains("Flagship bots (4):"));
    for bot in ["Robust", "Vertex", "Zenith", "Savant"] {
        assert!(text.contains(bot));
    }
}

#[test]
fn agents_tier_filter() {
    let out = run(&["agents", "--tier", "6.2"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("SUB-Q6.2-Zenith"));
    assert!(!text.contains("SUB-Q6.4-Robust  ·"));
}

#[test]
fn agents_show_agent_and_bot_and_unknown() {
    let out = run(&["agents", "show", "SUB-Q6.4-Savant"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Orchestrator : yes"));
    assert!(text.contains("SUB-Q6.2-Zenith"));

    let out = run(&["agents", "show", "Robust"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("flagship bot"));

    let out = run(&["agents", "show", "SUB-Q9.9-Nope"]);
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn orchestrators_only_64_and_tier_message() {
    let out = run(&["orchestrators"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("SUB-Q6.4-Robust"));
    assert!(!text.contains("SUB-Q6.3-Vertex  ·"));

    let out = run(&["orchestrators", "--tier", "6.1"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("Only 6.4 models can orchestrate"));
}

#[test]
fn chat_one_shot_uses_mock_chain() {
    let home = std::env::temp_dir().join(format!("subq-test-{}", std::process::id()));
    let out = run_home(&["chat", "-m", "SUB-Q6.2-Grand", "-e", "high", "hello"], &home);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Engine not connected (mock). Selection: SUB-Q6.2-Grand · Effort: High"), "{text}");
    // Usage was logged into the CLI's own file under the temp HOME.
    let log = home.join(".local/share/savant-harness/cli-usage.jsonl");
    assert!(log.exists(), "usage log written");
}

#[test]
fn chat_rejects_work_model_and_unknown_model() {
    let out = run(&["chat", "-m", "SUB-Q6.4-Robust", "hi"]);
    assert_eq!(out.status.code(), Some(3));
    let out = run(&["chat", "-m", "SUB-Q9.9-Foo", "hi"]);
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn chat_repl_commands() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["chat"])
        .env("SUBQ_FORCE_MOCK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn repl");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"/effort high\nhello repl\n/model SUB-Q6.1-Flash\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("effort -> High"));
    assert!(text.contains("Engine not connected (mock). Selection: SUB-Q6.4-Stark · Effort: High"));
    assert!(text.contains("model -> SUB-Q6.1-Flash"));
}

#[test]
fn work_prints_would_run_plan_and_executes_nothing() {
    let out = run(&["work", "-m", "SUB-Q6.3-Vertex", "add a test file"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Engine not connected (mock)"));
    assert!(text.contains("Would run (mock plan — nothing is executed"));
    assert!(text.contains("approval queue"));
    // Nothing was created in the working directory by the mock plan.
    assert!(!std::path::Path::new("add a test file").exists());
}

#[test]
fn work_requires_task_and_chat_area_model_rejected() {
    let out = run(&["work"]);
    assert_eq!(out.status.code(), Some(1));
    let out = run(&["work", "-m", "SUB-Q6.4-Stark", "x"]);
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn usage_empty_then_counts() {
    let home = std::env::temp_dir().join(format!("subq-usage-{}", std::process::id()));
    let out = run_home(&["usage"], &home);
    assert!(out.status.success());
    assert!(stdout(&out).contains("No recorded usage yet"));
    let out = run_home(&["usage", "--json"], &home);
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["total"], 0);
}

#[test]
fn doctor_reports_not_connected() {
    let out = run(&["doctor"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Engine not connected (mock)"));
    assert!(text.contains("API key         : none"));
    let out = run(&["doctor", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v["engineConnected"], false);
    assert_eq!(v["profiles"]["total"], 24);
}

#[test]
fn version_and_help() {
    let out = run(&["--version"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("subq"));
    let out = run(&["--help"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("connect"), "{text}");
    assert!(text.contains("disconnect"), "{text}");
    assert!(text.contains("status"), "{text}");
    assert!(text.contains("models"), "{text}");
    assert!(text.contains("orchestrator"), "{text}");
    assert!(text.contains("subagents"), "{text}");
}

#[test]
fn no_args_opens_interactive_repl_with_exit_zero() {
    let home = std::env::temp_dir().join(format!("subq-repl-{}", std::process::id()));
    let mut child = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &home)
        .env("NO_COLOR", "1")
        .env("SUBQ_FORCE_MOCK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn subq interactive shell");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"/models\n/use SUB-Q6.4-Savant\nhello\n/exit\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    assert!(text.contains("Savant-Harness CLI"), "{text}");
    assert!(text.contains("Engine not connected (mock)"), "{text}");
    assert!(text.contains("12. SUB-Q6.1-Vertex"), "{text}");
    assert!(text.contains("SUB-Q6.4-Savant ›"), "{text}");
    assert!(text.contains("Delegation trace"), "{text}");
    assert!(text.contains("SUB-Q6.2-Vertex"), "{text}");
    assert!(text.contains("SUB-Q6.2-Zenith"), "{text}");
    assert!(
        text.contains("Engine not connected (mock). Selection: SUB-Q6.4-Savant · Effort: Max"),
        "{text}"
    );
    assert!(text.contains("in "), "{text}");
    assert!(text.contains("cache "), "{text}");
    assert!(text.contains("out "), "{text}");
    assert!(text.contains("reasoning 0"), "{text}");
    assert!(text.contains(" · $0.0000") || text.contains(" · $0.00000"), "{text}");
    assert!(!text.contains("price not set"), "default SubQ pricing applies: {text}");
    assert!(!text.contains("\x1b["), "no ANSI escapes when piped/NO_COLOR: {text}");
}

#[test]
fn interactive_repl_orchestrator_subagents_info_and_non_64_notice() {
    let home = std::env::temp_dir().join(format!("subq-repl2-{}", std::process::id()));
    let mut child = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &home)
        .env("SUBQ_FORCE_MOCK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn subq interactive shell");
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(
            b"2\n3\n3\n/info SUB-Q6.3-Vertex\n/effort max\n/use SUB-Q6.2-Zenith\ncheck risks\n/usage\n/help\n/exit\n",
        )
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    assert!(text.contains("Orchestrators (6.4 only):"), "{text}");
    assert!(text.contains("Subagents (grouped by 6.4 orchestrator):"), "{text}");
    assert!(text.contains("Complex Systems & Synthetical Reasoning"), "{text}");
    assert!(text.contains("Effort -> Max"), "{text}");
    assert!(text.contains("SUB-Q6.2-Zenith ›"), "{text}");
    assert!(text.contains("Only 6.4 models can orchestrate"), "{text}");
    assert!(
        text.contains("Engine not connected (mock). Selection: SUB-Q6.2-Zenith · Effort: Max"),
        "{text}"
    );
    assert!(text.contains("Session usage"), "{text}");
    assert!(text.contains("Requests   : 1"), "{text}");
    assert!(text.contains("Savant-Harness CLI commands:"), "{text}");
}

#[test]
fn effort_names_and_pricing_toml_and_usage_json() {
    let home = std::env::temp_dir().join(format!("subq-price-{}", std::process::id()));
    let cfg_dir = home.join(".config/savant-harness");
    std::fs::create_dir_all(&cfg_dir).unwrap();
    std::fs::write(
        cfg_dir.join("pricing.toml"),
        "input = 2.0\ncache = 0.5\noutput = 8.0\n",
    )
    .unwrap();

    // Legacy light -> Low, medium -> High, max -> Max
    let out_low = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "light", "ping"], &home);
    assert!(out_low.status.success());
    assert!(stdout(&out_low).contains("Effort: Low"));

    let out_med = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "medium", "ping"], &home);
    assert!(out_med.status.success());
    assert!(stdout(&out_med).contains("Effort: High"));

    let out_max = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "max", "ping"], &home);
    assert!(out_max.status.success());
    let text_max = stdout(&out_max);
    assert!(text_max.contains("Effort: Max"), "{text_max}");
    assert!(!text_max.contains("price not set"), "pricing.toml should be active: {text_max}");

    let usage_out = run_home(&["usage", "--json"], &home);
    assert!(usage_out.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout(&usage_out)).unwrap();
    assert_eq!(v["requests"], 3);
    assert!(v["totalTokens"].as_u64().unwrap() > 0);
    assert_eq!(v["priceConfigured"], true);
    assert!(v["totalCostUsd"].as_f64().unwrap() > 0.0);
}

fn write_executable(path: &std::path::Path, content: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, content).unwrap();
    let mut perms = std::fs::metadata(path).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).unwrap();
}

#[test]
fn connect_status_live_chat_and_disconnect_with_fake_curl_and_keyring() {
    let dir = std::env::temp_dir().join(format!("subq-connect-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let key_file = dir.join("keyring.txt");
    let fake_secret = dir.join("fake-secret-tool");
    write_executable(
        &fake_secret,
        &format!(
            r#"#!/bin/sh
KEYFILE="{}"
case "$1" in
  store)
    cat > "$KEYFILE"
    exit 0
    ;;
  lookup)
    if [ -f "$KEYFILE" ]; then
      cat "$KEYFILE"
      exit 0
    fi
    exit 1
    ;;
  clear)
    rm -f "$KEYFILE"
    exit 0
    ;;
esac
exit 1
"#,
            key_file.display()
        ),
    );

    let fake_curl = dir.join("fake-curl");
    write_executable(
        &fake_curl,
        r#"#!/bin/sh
# Security invariant: API key must NEVER appear in argv
for arg in "$@"; do
  case "$arg" in
    *sk-proj-*)
      echo "LEAKED_KEY_IN_ARGV" >&2
      exit 99
      ;;
  esac
done

HEADERS=$(cat)
URL=""
for arg in "$@"; do
  URL="$arg"
done

case "$HEADERS" in
  *"Authorization: Bearer sk-proj-valid-secret-789"*)
    ;;
  *)
    printf '{"error":{"message":"invalid api key"}}\n401\n'
    exit 0
    ;;
esac

case "$URL" in
  */v1/models)
    printf '{"data":[{"id":"subq-savant-1.4"}]}\n200\n'
    ;;
  */v1/chat/completions)
    printf '{"choices":[{"message":{"content":"Live reply from fake SubQ engine."}}],"usage":{"prompt_tokens":1200,"completion_tokens":500,"total_tokens":1700,"prompt_tokens_details":{"cached_tokens":200},"completion_tokens_details":{"reasoning_tokens":150}}}\n200\n'
    ;;
  *)
    printf '{"error":"not found"}\n404\n'
    ;;
esac
"#,
    );

    // 1) Invalid key is rejected with 401 and not stored
    let mut bad = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["connect", "--stdin"])
        .env("HOME", &dir)
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    bad.stdin.as_mut().unwrap().write_all(b"sk-proj-bad-key-000\n").unwrap();
    let bad_out = bad.wait_with_output().unwrap();
    assert_eq!(bad_out.status.code(), Some(1));
    let bad_err = String::from_utf8_lossy(&bad_out.stderr);
    assert!(bad_err.contains("Invalid API key (HTTP 401)"), "{bad_err}");
    assert!(!key_file.exists(), "invalid key must not be stored");

    // 2) Valid key connects, stores in keyring, prints masked key only
    let mut good = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["connect", "--stdin"])
        .env("HOME", &dir)
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    good.stdin.as_mut().unwrap().write_all(b"sk-proj-valid-secret-789\n").unwrap();
    let good_out = good.wait_with_output().unwrap();
    assert!(good_out.status.success(), "stderr: {}", String::from_utf8_lossy(&good_out.stderr));
    let good_txt = stdout(&good_out);
    assert!(good_txt.contains("Connected · subq-savant-1.4 (sk-proj…789)"), "{good_txt}");
    assert!(!good_txt.contains("sk-proj-valid-secret-789"), "raw key leaked: {good_txt}");

    // 3) Status shows connected + masked key + model list
    let st = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["status", "--json"])
        .env("HOME", &dir)
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .output()
        .unwrap();
    assert!(st.status.success());
    let st_txt = stdout(&st);
    assert!(!st_txt.contains("sk-proj-valid-secret-789"), "raw key leaked in status: {st_txt}");
    let v: serde_json::Value = serde_json::from_str(&st_txt).unwrap();
    assert_eq!(v["connected"], true);
    assert_eq!(v["maskedKey"], "sk-proj…789");
    assert_eq!(v["models"][0], "subq-savant-1.4");

    // 4) Live REPL call parses real usage + shows planned delegation for 6.4
    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &dir)
        .env("NO_COLOR", "1")
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(b"/use SUB-Q6.4-Savant\n/team off\n/effort max\nrun live test\n/usage\n/exit\n")
        .unwrap();
    let repl_out = repl.wait_with_output().unwrap();
    assert_eq!(repl_out.status.code(), Some(0));
    let rtxt = stdout(&repl_out);
    assert!(rtxt.contains("Engine connected · subq-savant-1.4"), "{rtxt}");
    assert!(rtxt.contains("Team orchestration -> off"), "{rtxt}");
    assert!(rtxt.contains("Live reply from fake SubQ engine."), "{rtxt}");
    assert!(rtxt.contains("in 1000 · cache 200 · out 350 · reasoning 150 · total 1700 tok"), "{rtxt}");
    assert!(rtxt.contains("$0.0004"), "{rtxt}");
    assert!(rtxt.contains("Session usage (live SubQ API usage):"), "{rtxt}");
    assert!(!rtxt.contains("sk-proj-valid-secret-789"), "raw key leaked in repl: {rtxt}");

    // 5) Disconnect clears keyring and status returns to mock
    let disc = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["disconnect"])
        .env("HOME", &dir)
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .output()
        .unwrap();
    assert!(disc.status.success());
    assert!(!key_file.exists());

    let st2 = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["status"])
        .env("HOME", &dir)
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .env_remove("SUBQ_API_KEY")
        .env_remove("SUBQ_SAVANT_API_KEY")
        .output()
        .unwrap();
    assert!(st2.status.success());
    assert!(stdout(&st2).contains("Engine not connected (mock)"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn env_api_key_works_without_writing_to_keyring() {
    let dir = std::env::temp_dir().join(format!("subq-env-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let fake_secret = dir.join("fake-secret-tool");
    write_executable(
        &fake_secret,
        r#"#!/bin/sh
if [ "$1" = "store" ]; then
  echo "MUST_NOT_WRITE_ENV_KEY_TO_KEYRING" >&2
  exit 99
fi
exit 1
"#,
    );

    let fake_curl = dir.join("fake-curl");
    write_executable(
        &fake_curl,
        r#"#!/bin/sh
cat >/dev/null
printf '{"data":[{"id":"subq-savant-1.4"}]}\n200\n'
"#,
    );

    let st = Command::new(env!("CARGO_BIN_EXE_subq"))
        .args(["status"])
        .env("HOME", &dir)
        .env("SUBQ_API_KEY", "sk-proj-env-only-999")
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_SECRET_TOOL_BIN", &fake_secret)
        .env_remove("SUBQ_FORCE_MOCK")
        .output()
        .unwrap();
    assert!(st.status.success());
    let txt = stdout(&st);
    assert!(txt.contains("Engine connected · subq-savant-1.4"), "{txt}");
    assert!(txt.contains("sk-proj…999 (SUBQ_API_KEY)"), "{txt}");
    assert!(!txt.contains("sk-proj-env-only-999"), "raw env key leaked: {txt}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn live_team_orchestration_runs_plan_subagents_final_and_handles_failure() {
    let dir = std::env::temp_dir().join(format!("subq-team-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let fake_curl = dir.join("fake-curl-team");
    write_executable(
        &fake_curl,
        r#"#!/bin/sh
cat >/dev/null
BODY_FILE=""
for arg in "$@"; do
  case "$arg" in
    @*) BODY_FILE="${arg#@}" ;;
  esac
done

BODY=""
if [ -n "$BODY_FILE" ] && [ -f "$BODY_FILE" ]; then
  BODY=$(cat "$BODY_FILE")
fi

case "$BODY" in
  *"ORCHESTRATOR PLANNING MODE"*)
    printf '%s\n200\n' '{"choices":[{"message":{"content":"[{\"agent\":\"SUB-Q6.2-Vertex\",\"task\":\"Compare costs.\"},{\"agent\":\"SUB-Q6.2-Robust\",\"task\":\"Check future risks.\"},{\"agent\":\"SUB-Q6.2-Zenith\",\"task\":\"Form justified decision.\"}]"}}],"usage":{"prompt_tokens":100,"completion_tokens":50,"total_tokens":150}}'
    ;;
  *"SUB-Q6.2-Robust"*"SUB-AGENT HANDOFF CONTRACT"*)
    # Simulate a transient failure on one sub-agent; pipeline must continue!
    printf '%s\n500\n' '{"error":{"message":"temporary upstream error"}}'
    ;;
  *"SUB-Q6.2-Vertex"*"SUB-AGENT HANDOFF CONTRACT"*)
    printf '%s\n200\n' '{"choices":[{"message":{"content":"source: SUB-Q6.2-Vertex\ntarget: SUB-Q6.4-Savant\nproblem: cost\nevidence: low overhead\nalternatives: A vs B\nuncertainties: scale\nrequested_action: pass to Robust"}}],"usage":{"prompt_tokens":200,"completion_tokens":80,"total_tokens":280}}'
    ;;
  *"SUB-Q6.2-Zenith"*"SUB-AGENT HANDOFF CONTRACT"*)
    printf '%s\n200\n' '{"choices":[{"message":{"content":"source: SUB-Q6.2-Zenith\ntarget: SUB-Q6.4-Savant\nproblem: decision\nevidence: Vertex comparison\nalternatives: A\nuncertainties: Robust step failed\nrequested_action: audit"}}],"usage":{"prompt_tokens":250,"completion_tokens":90,"total_tokens":340}}'
    ;;
  *"ORCHESTRATOR FINAL SYNTHESIS"*)
    printf '%s\n200\n' '{"choices":[{"message":{"content":"Final orchestrated answer.\n\nEvidence & Uncertainties:\n- Vertex and Zenith succeeded; Robust failed and was noted."}}],"usage":{"prompt_tokens":400,"completion_tokens":120,"total_tokens":520}}'
    ;;
  *)
    printf '%s\n200\n' '{"choices":[{"message":{"content":"Direct single-agent reply."}}],"usage":{"prompt_tokens":50,"completion_tokens":20,"total_tokens":70}}'
    ;;
esac
"#,
    );

    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &dir)
        .env("NO_COLOR", "1")
        .env("SUBQ_API_KEY", "sk-proj-team-secret-456")
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env_remove("SUBQ_FORCE_MOCK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(
            b"/howto agents\n/use SUB-Q6.4-Savant\nevaluate migration\n/use SUB-Q6.2-Zenith\nquick check\n/exit\n",
        )
        .unwrap();
    let out = repl.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = stdout(&out);

    // /howto agents teaching guide
    assert!(txt.contains("How Sub-Agents & 6.4 Orchestration Work:"), "{txt}");
    assert!(txt.contains("Max 3 sub-agents and max 5 API calls per turn"), "{txt}");

    // Live 5-step team run with 1 resilient failure
    assert!(txt.contains("▸ SUB-Q6.4-Savant … working (planning)"), "{txt}");
    assert!(txt.contains("▸ SUB-Q6.2-Vertex … working (sub-agent)"), "{txt}");
    assert!(txt.contains("✓ SUB-Q6.2-Vertex (sub-agent)"), "{txt}");
    assert!(txt.contains("✗ SUB-Q6.2-Robust (sub-agent) · failed"), "{txt}");
    assert!(txt.contains("✓ SUB-Q6.2-Zenith (sub-agent)"), "{txt}");
    assert!(txt.contains("✓ SUB-Q6.4-Savant (final)"), "{txt}");
    assert!(txt.contains("Final orchestrated answer."), "{txt}");
    assert!(txt.contains("Evidence & Uncertainties"), "{txt}");
    assert!(txt.contains("Team total (live): 5 steps (1 failed)"), "{txt}");
    assert!(txt.contains("total 1290 tok"), "{txt}");

    // Non-6.4 model runs direct single call with lock note
    assert!(txt.contains("Only 6.4 models can orchestrate — direct single call"), "{txt}");
    assert!(txt.contains("Direct single-agent reply."), "{txt}");

    // Secret hygiene
    assert!(!txt.contains("sk-proj-team-secret-456"), "raw key leaked: {txt}");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn crew_peek_ask_confirm_models_live_and_howto_terminals_with_fake_hc() {
    let dir = std::env::temp_dir().join(format!("subq-crew-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let sent_log = dir.join("sent.log");
    let fake_hc = dir.join("fake-hc");
    write_executable(
        &fake_hc,
        &format!(
            r#"#!/bin/sh
SENT_LOG="{}"
case "$1" in
  kill|rm|run)
    echo "FORBIDDEN_HC_CMD:$1" >&2
    exit 99
    ;;
  ls)
    printf 'ID    AGENT        STATUS\n'
    printf 't12p  agent-a      working\n'
    printf 't12q  agent-b      idle\n'
    exit 0
    ;;
  read)
    printf 'screen line 1 from %s\n' "$4"
    printf 'screen line 2 ready\n'
    exit 0
    ;;
  send)
    printf '%s|%s\n' "$2" "$3" >> "$SENT_LOG"
    printf 'delivered\n'
    exit 0
    ;;
esac
exit 1
"#,
            sent_log.display()
        ),
    );

    let fake_curl = dir.join("fake-curl-models");
    write_executable(
        &fake_curl,
        r#"#!/bin/sh
cat >/dev/null
printf '%s\n200\n' '{"data":[{"id":"subq-savant-1.4"},{"id":"subq-savant-latest"},{"id":"subq-snap-1.3"}]}'
"#,
    );

    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &dir)
        .env("NO_COLOR", "1")
        .env("SUBQ_API_KEY", "sk-proj-crew-secret-321")
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env("SUBQ_HC_BIN", &fake_hc)
        .env_remove("SUBQ_FORCE_MOCK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(
            b"/crew\n/peek t12q\n/ask t12q should not send\nn\n/ask t12q please check build\ny\n/models-live\n/howto terminals\n/exit\n",
        )
        .unwrap();

    let out = repl.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = stdout(&out);

    assert!(txt.contains("Live Crew Terminals (hc ls):"), "{txt}");
    assert!(txt.contains("t12p  agent-a      working"), "{txt}");
    assert!(txt.contains("Terminal t12q (last 40 lines):"), "{txt}");
    assert!(txt.contains("screen line 1 from t12q"), "{txt}");
    assert!(txt.contains("Send to t12q? [y/N]"), "{txt}");
    assert!(txt.contains("Cancelled — nothing was sent to t12q."), "{txt}");
    assert!(txt.contains("Sent to t12q: delivered"), "{txt}");
    assert!(txt.contains("Live SubQ Account Models (GET /v1/models):"), "{txt}");
    assert!(txt.contains("subq-savant-latest"), "{txt}");
    assert!(txt.contains("subq-snap-1.3"), "{txt}");
    assert!(txt.contains("How Crew & Terminals (hc) Work:"), "{txt}");
    assert!(!txt.contains("sk-proj-crew-secret-321"), "raw key leaked: {txt}");

    // Verify ONLY the confirmed message was sent to fake hc
    let log_content = std::fs::read_to_string(&sent_log).unwrap();
    assert_eq!(log_content.trim(), "t12q|please check build");

    // Verify missing hc produces a concise English error cleanly
    let mut missing = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &dir)
        .env("NO_COLOR", "1")
        .env("SUBQ_FORCE_MOCK", "1")
        .env("SUBQ_HC_BIN", "/nonexistent-subq-hc-binary")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    missing.stdin.as_mut().unwrap().write_all(b"/crew\n/exit\n").unwrap();
    let m_out = missing.wait_with_output().unwrap();
    assert_eq!(m_out.status.code(), Some(0));
    assert!(stdout(&m_out).contains("hc (herdr-core) is not installed or not found in PATH."));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_sub_team_live_effort_reset_and_all_off_single_call() {
    let dir = std::env::temp_dir().join(format!("subq-subs-live-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();

    let call_log = dir.join("calls.log");
    let fake_curl = dir.join("fake-curl-subs");
    write_executable(
        &fake_curl,
        &format!(
            r#"#!/bin/sh
cat >/dev/null
LOG="{}"
BODY_FILE=""
for arg in "$@"; do
  case "$arg" in
    @*) BODY_FILE="${{arg#@}}" ;;
  esac
done

BODY=""
if [ -n "$BODY_FILE" ] && [ -f "$BODY_FILE" ]; then
  BODY=$(cat "$BODY_FILE")
fi

EFF="unknown"
case "$BODY" in
  *'"reasoning_effort":"max"'*) EFF="max" ;;
  *'"reasoning_effort":"high"'*) EFF="high" ;;
  *'"reasoning_effort":"low"'*) EFF="low" ;;
esac

case "$BODY" in
  *"ORCHESTRATOR PLANNING MODE"*)
    printf 'plan|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"[{{\"agent\":\"SUB-Q6.2-Vertex\",\"task\":\"Compare options.\"}},{{\"agent\":\"SUB-Q6.3-Savant\",\"task\":\"Check first principles.\"}}]"}}}}],"usage":{{"prompt_tokens":100,"completion_tokens":40,"total_tokens":140}}}}'
    ;;
  *"ORCHESTRATOR FINAL SYNTHESIS"*)
    printf 'final|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"Final team answer."}}}}],"usage":{{"prompt_tokens":200,"completion_tokens":60,"total_tokens":260}}}}'
    ;;
  *"Assigned subtask for SUB-Q6.2-Vertex"*)
    printf 'SUB-Q6.2-Vertex|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"source: SUB-Q6.2-Vertex\ntarget: SUB-Q6.4-Savant\nproblem: p\nevidence: e\nalternatives: a\nuncertainties: u\nrequested_action: next"}}}}],"usage":{{"prompt_tokens":120,"completion_tokens":50,"total_tokens":170}}}}'
    ;;
  *"Assigned subtask for SUB-Q6.3-Savant"*)
    printf 'SUB-Q6.3-Savant|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"source: SUB-Q6.3-Savant\ntarget: SUB-Q6.4-Savant\nproblem: p\nevidence: e\nalternatives: a\nuncertainties: u\nrequested_action: audit"}}}}],"usage":{{"prompt_tokens":130,"completion_tokens":55,"total_tokens":185}}}}'
    ;;
  *"Assigned subtask for SUB-Q6.2-Zenith"*)
    printf 'SUB-Q6.2-Zenith|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"source: SUB-Q6.2-Zenith\ntarget: SUB-Q6.4-Savant\nproblem: p\nevidence: e\nalternatives: a\nuncertainties: u\nrequested_action: done"}}}}],"usage":{{"prompt_tokens":140,"completion_tokens":50,"total_tokens":190}}}}'
    ;;
  *)
    printf 'single|%s\n' "$EFF" >> "$LOG"
    printf '%s\n200\n' '{{"choices":[{{"message":{{"content":"Single reply."}}}}],"usage":{{"prompt_tokens":60,"completion_tokens":20,"total_tokens":80}}}}'
    ;;
esac
"#,
            call_log.display()
        ),
    );

    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &dir)
        .env("NO_COLOR", "1")
        .env("SUBQ_API_KEY", "sk-proj-subs-secret-111")
        .env("SUBQ_CURL_BIN", &fake_curl)
        .env_remove("SUBQ_FORCE_MOCK")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(
            b"/use SUB-Q6.4-Savant\n/sub 2 SUB-Q6.4-Savant\n/sub 2 SUB-Q6.3-Savant\n/sub-effort 2 max\n/sub 3 off\n/team\nplan it\n/team reset\n/team\n/sub 1 off\n/sub 2 off\n/sub 3 off\nsolo\n/exit\n",
        )
        .unwrap();

    let out = repl.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = stdout(&out);

    assert!(
        txt.contains("is the orchestrator; a sub-agent cannot use the same model"),
        "{txt}"
    );
    assert!(
        txt.contains("Orch 6.4-Savant(Max) · Subs 6.2-Vertex(M) 6.3-Savant(M) off"),
        "{txt}"
    );
    assert!(
        txt.contains("▸ SUB-Q6.3-Savant … working (sub-agent)"),
        "{txt}"
    );
    assert!(
        !txt.contains("▸ SUB-Q6.2-Zenith"),
        "slot 3 is off and must not run: {txt}"
    );
    assert!(txt.contains("Team total (live): 4 steps"), "{txt}");
    assert!(txt.contains("Team reset to MASTER"), "{txt}");
    assert!(
        txt.contains("Orch 6.4-Savant(Max) · Subs 6.2-Vertex(M) 6.2-Robust(M) 6.2-Zenith(M)"),
        "{txt}"
    );
    assert!(
        txt.contains("All sub-agents are Off — single orchestrator call."),
        "{txt}"
    );
    assert!(txt.contains("Single reply."), "{txt}");
    assert!(
        !txt.contains("sk-proj-subs-secret-111"),
        "raw key leaked: {txt}"
    );

    let logged: Vec<String> = std::fs::read_to_string(&call_log)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(
        logged,
        vec![
            "plan|max",
            "SUB-Q6.2-Vertex|max",
            "SUB-Q6.3-Savant|max",
            "final|max",
            "single|max",
        ]
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn custom_sub_team_mock_mode_runs_selected_slots() {
    let home = std::env::temp_dir().join(format!("subq-subs-mock-{}", std::process::id()));
    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &home)
        .env("NO_COLOR", "1")
        .env("SUBQ_FORCE_MOCK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(b"/use SUB-Q6.4-Zenith\n/sub 1 SUB-Q6.2-Robust\ngo\n/exit\n")
        .unwrap();
    let out = repl.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = stdout(&out);
    assert!(
        txt.contains("▸ SUB-Q6.2-Robust … working (sub-agent (mock))"),
        "{txt}"
    );
    assert!(txt.contains("SUB-Q6.1-Robust"), "{txt}");
    assert!(txt.contains("Team total (mock)"), "{txt}");
}

#[test]
fn sub_command_requires_64_orchestrator() {
    let home = std::env::temp_dir().join(format!("subq-subs-non64-{}", std::process::id()));
    let mut repl = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("HOME", &home)
        .env("NO_COLOR", "1")
        .env("SUBQ_FORCE_MOCK", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    repl.stdin
        .as_mut()
        .unwrap()
        .write_all(b"/use SUB-Q6.2-Zenith\n/sub 1 off\n/exit\n")
        .unwrap();
    let out = repl.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let txt = stdout(&out);
    assert!(txt.contains("Select a 6.4 orchestrator first"), "{txt}");
}
