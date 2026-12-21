use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("SUBQ_FORCE_MOCK", "1")
        .args(args)
        .output()
        .expect("run subq")
}

fn test_config_dir(home: &std::path::Path) -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    return home.join("Library/Application Support/savant-harness");
    #[cfg(target_os = "windows")]
    return home.join("AppData/Roaming/savant-harness");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return home.join(".config/savant-harness");
}

fn test_data_dir(home: &std::path::Path) -> std::path::PathBuf {
    #[cfg(target_os = "macos")]
    return home.join("Library/Application Support/savant-harness");
    #[cfg(target_os = "windows")]
    return home.join("AppData/Local/savant-harness");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    return home.join(".local/share/savant-harness");
}

fn run_home(args: &[&str], home: &std::path::Path) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_subq"));
    cmd.args(args)
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("SUBQ_FORCE_MOCK", "1");
    #[cfg(windows)]
    cmd.env("APPDATA", home.join("AppData/Roaming"))
        .env("LOCALAPPDATA", home.join("AppData/Local"));
    cmd.output().expect("run subq with HOME")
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
    assert!(!text.contains("SUB-Q6.4-Robust  ·"));
}

#[test]
fn agents_show_agent_and_bot_and_unknown() {
    let out = run(&["agents", "show", "SUB-Q6.4-Savant"]);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Evidence-Based Reasoning") && !text.contains("Orchestrator"), "{text}");

    let out = run(&["agents", "show", "Robust"]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("flagship bot"));

    let out = run(&["agents", "show", "SUB-Q9.9-Nope"]);
    assert_eq!(out.status.code(), Some(3));
}


#[test]
fn chat_one_shot_uses_mock_chain() {
    let home = std::env::temp_dir().join(format!("subq-test-{}", std::process::id()));
    let out = run_home(&["chat", "-m", "SUB-Q6.2-Grand", "-e", "high", "hello"], &home);
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Engine not connected (mock). Selection: SUB-Q6.2-Grand · Effort: High"), "{text}");
    // Usage was logged into the CLI's own file under the temp HOME.
    let log = test_data_dir(&home).join("cli-usage.jsonl");
    assert!(log.exists(), "usage log written at {}", log.display());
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
    // Stark is a router: its effort cannot be changed.
    assert!(text.contains("SUB-Q6.4-Stark is a router with a fixed effort (Max)."), "{text}");
    assert!(text.contains("Engine not connected (mock). Selection: SUB-Q6.4-Stark · Effort: Max"), "{text}");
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
    assert!(!text.contains("orchestrator") && !text.contains("subagents"), "{text}");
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
fn interactive_repl_info_effort_and_usage() {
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
            b"1\n3\n/info SUB-Q6.3-Vertex\n/effort max\n/use SUB-Q6.2-Zenith\ncheck risks\n/usage\n/help\n/exit\n",
        )
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = stdout(&out);
    assert!(!text.to_lowercase().contains("orchestrat"), "{text}");
    assert!(text.contains("Complex Systems & Synthetical Reasoning"), "{text}");
    assert!(text.contains("Effort -> Max"), "{text}");
    assert!(text.contains("SUB-Q6.2-Zenith ›"), "{text}");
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
    let cfg_dir = test_config_dir(&home);
    std::fs::create_dir_all(&cfg_dir).unwrap();
    std::fs::write(
        cfg_dir.join("pricing.toml"),
        "input = 2.0\ncache = 0.5\noutput = 8.0\n",
    )
    .unwrap();

    // Legacy names are still accepted, but Flash is a router: always Low.
    let out_low = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "light", "ping"], &home);
    assert!(out_low.status.success());
    assert!(stdout(&out_low).contains("Effort: Low"));

    let out_med = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "medium", "ping"], &home);
    assert!(out_med.status.success());
    assert!(stdout(&out_med).contains("Effort: Low"));

    let out_max = run_home(&["chat", "-m", "SUB-Q6.1-Flash", "-e", "max", "ping"], &home);
    assert!(out_max.status.success());
    let text_max = stdout(&out_max);
    assert!(text_max.contains("Effort: Low"), "{text_max}");
    assert!(!text_max.contains("price not set"), "pricing.toml should be active: {text_max}");

    let usage_out = run_home(&["usage", "--json"], &home);
    assert!(usage_out.status.success());
    let v: serde_json::Value = serde_json::from_str(&stdout(&usage_out)).unwrap();
    assert_eq!(v["requests"], 3);
    assert!(v["totalTokens"].as_u64().unwrap() > 0);
    assert_eq!(v["priceConfigured"], true);
    assert!(v["totalCostUsd"].as_f64().unwrap() > 0.0);
}

#[cfg(unix)]
fn write_executable(path: &std::path::Path, content: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, content).unwrap();
    let mut perms = std::fs::metadata(path).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms).unwrap();
}

#[cfg(target_os = "linux")]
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
        .write_all(b"/use SUB-Q6.4-Savant\n/effort max\nrun live test\n/usage\n/exit\n")
        .unwrap();
    let repl_out = repl.wait_with_output().unwrap();
    assert_eq!(repl_out.status.code(), Some(0));
    let rtxt = stdout(&repl_out);
    assert!(rtxt.contains("Engine connected · subq-savant-1.4"), "{rtxt}");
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

#[cfg(unix)]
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


#[cfg(unix)]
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
fn python_switch_is_session_local_and_off_by_default() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_subq"))
        .env("SUBQ_FORCE_MOCK", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().unwrap();
    child.stdin.as_mut().unwrap().write_all(b"/python on\n/python invalid\n/python off\n/exit\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("Usage: /python on|off"), "{text}");
    #[cfg(target_os = "linux")]
    {
        let off = text.find("[Python off]").unwrap();
        let on = text.find("[Python on]").unwrap();
        assert!(off < on && text[on..].contains("[Python off]"), "{text}");
    }
    #[cfg(not(target_os = "linux"))]
    {
        assert!(text.contains("Linux only"), "{text}");
        assert!(!text.contains("[Python on]"), "{text}");
    }
}
