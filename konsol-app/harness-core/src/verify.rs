//! Run what the model wrote and only call it checked when the checks pass.
//! Code runs in a bubblewrap sandbox: no network, no home folder, time and
//! memory limits. Without a sandbox nothing is run.
//!
//! The checks come from the task itself (the solver's own, and a second set
//! written without seeing the solution). Tests that score an answer must never
//! be fed back through this loop.

#[cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::process::Command;
#[cfg(target_os = "linux")]
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::LayerState;

/// True only on Linux, where bubblewrap and seccomp isolate untrusted Python.
pub const fn python_available() -> bool {
    cfg!(target_os = "linux")
}

#[cfg(not(target_os = "linux"))]
const LINUX_ONLY_MSG: &str = "Python sandbox is available on Linux only (requires bubblewrap and seccomp).";

pub fn status() -> LayerState {
    if python_available() {
        LayerState::Ready
    } else {
        LayerState::Unimplemented
    }
}

/// Check the mock label, not a model result or a terminal operation.
pub(crate) fn check_mock(response: String) -> Result<String, &'static str> {
    if !response.starts_with("Engine not connected (mock).") {
        return Err("Mock reply tag is missing.");
    }
    Ok(response)
}

#[cfg(target_os = "linux")]
const SECONDS: u32 = 10;
#[cfg(target_os = "linux")]
const SHOWN: usize = 1_500;

#[derive(Debug, Clone)]
pub struct Run {
    pub passed: bool,
    /// The end of what the program printed.
    pub output: String,
}

#[cfg(target_os = "linux")]
fn scratch() -> Result<PathBuf, String> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("harness-run-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut builder = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(&dir).map_err(|e| format!("Could not make a scratch folder: {e}"))?;
    Ok(dir)
}

#[cfg(target_os = "linux")]
fn tail(text: &str) -> String {
    let skip = text.chars().count().saturating_sub(SHOWN);
    text.chars().skip(skip).collect()
}

/// bwrap stays visible inside as a process, so it must not carry the host's
/// environment: a program could read keys from /proc/<pid>/environ.
#[cfg(target_os = "linux")]
fn clean_env(command: &mut Command) {
    command.env_clear().env("PATH", "/usr/bin:/bin");
}

#[cfg(target_os = "linux")]
fn sandbox() -> Command {
    let mut command = Command::new("bwrap");
    clean_env(&mut command);
    command
        .args(["--unshare-all", "--die-with-parent", "--new-session", "--ro-bind", "/usr", "/usr"])
        .args(["--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib"]);
    if Path::new("/usr/lib64").exists() {
        // Debian/Ubuntu keep ld-linux in /usr/lib64; Arch symlinks /usr/lib64 -> lib.
        command.args(["--symlink", "usr/lib64", "/lib64"]);
    } else if Path::new("/lib64").is_dir() {
        command.args(["--ro-bind", "/lib64", "/lib64"]);
    } else {
        command.args(["--symlink", "usr/lib", "/lib64"]);
    }
    command.args(["--proc", "/proc", "--dev", "/dev"]);
    command
}

#[cfg(target_os = "linux")]
fn in_sandbox(dir: &Path, script: &str) -> Result<Run, String> {
    let shell = format!(
        "prlimit --as=1000000000 --fsize=1000000 timeout -s KILL {SECONDS} python3 -B {script} >out 2>&1; echo $? >code"
    );
    let done = sandbox()
        .args(["--tmpfs", "/tmp", "--bind"])
        .arg(dir)
        .args(["/work", "--chdir", "/work", "--clearenv", "--setenv", "PATH", "/usr/bin", "/usr/bin/sh", "-c", &shell])
        .output()
        .map_err(|_| "No sandbox (bubblewrap) on this computer, so the code was not run.".to_string())?;
    // The program can write here: a link it left behind would be followed on
    // the host, outside the sandbox. Read plain files only.
    let read = |name: &str| {
        let path = dir.join(name);
        if !std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return String::new();
        }
        std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
    };
    let code = read("code");
    if code.is_empty() {
        return Err(format!("The sandbox did not start: {}", tail(&String::from_utf8_lossy(&done.stderr))));
    }
    let mut output = tail(&read("out"));
    if matches!(code.trim(), "124" | "137") {
        output.push_str("\n[stopped: time limit]");
    } else if code.trim() != "0" && output.trim().is_empty() {
        output.push_str(&format!("[exit {}]", code.trim()));
    }
    Ok(Run { passed: code.trim() == "0", output })
}

#[cfg(target_os = "linux")]
fn marker() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    format!("harness-finished-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed))
}

#[cfg(target_os = "linux")]
fn with_scratch<T>(files: &[(&str, &str)], then: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let dir = scratch()?;
    let result = files
        .iter()
        .try_for_each(|(name, text)| std::fs::write(dir.join(name), text).map_err(|e| e.to_string()))
        .and_then(|()| then(&dir));
    let _ = std::fs::remove_dir_all(&dir);
    result
}

/// Run `solution` as a program; with `checks`, run them after it with its names
/// imported. Passing means the run got to the end, not only that it exited 0.
#[cfg(target_os = "linux")]
pub fn run_python(solution: &str, checks: Option<&str>) -> Result<Run, String> {
    let done = marker();
    let runner = match checks {
        None => format!("import runpy\nrunpy.run_path('solution.py', run_name='__main__')\nprint('{done}')\n"),
        // Checks that drive the program themselves (stdin in, stdout out).
        Some(checks) if checks.starts_with("# stdin-program") => format!("{checks}\nprint('{done}')\n"),
        Some(checks) => format!("from solution import *\n{checks}\nprint('{done}')\n"),
    };
    with_scratch(&[("solution.py", solution), ("run.py", &runner)], |dir| {
        let mut run = in_sandbox(dir, "run.py")?;
        run.passed = run.passed && run.output.contains(&done);
        run.output = run.output.replace(&done, "").trim_end().to_string();
        Ok(run)
    })
}

#[cfg(not(target_os = "linux"))]
pub fn run_python(_solution: &str, _checks: Option<&str>) -> Result<Run, String> {
    Err(LINUX_ONLY_MSG.into())
}

/// Chat programs are untrusted. Refuse process creation (including threads)
/// before executing any model code. The filter survives exec and cannot be
/// removed. Failure to load libseccomp or the filter stops the program.
#[cfg(target_os = "linux")]
const CHAT_LAUNCHER: &str = r#"
import ctypes as c
import errno
import runpy
lib = c.CDLL("libseccomp.so.2")
lib.seccomp_init.argtypes = [c.c_uint32]
lib.seccomp_init.restype = c.c_void_p
lib.seccomp_syscall_resolve_name.argtypes = [c.c_char_p]
lib.seccomp_syscall_resolve_name.restype = c.c_int
lib.seccomp_rule_add.argtypes = [c.c_void_p, c.c_uint32, c.c_int, c.c_uint]
lib.seccomp_load.argtypes = [c.c_void_p]
lib.seccomp_release.argtypes = [c.c_void_p]
ctx = lib.seccomp_init(0x7fff0000)
if not ctx:
    raise RuntimeError("Cannot initialize the sandbox process filter")
for name in ("clone", "clone3", "fork", "vfork", "execve", "execveat",
             "unshare", "setns", "ptrace", "process_vm_writev", "pidfd_send_signal",
             "kill", "tkill", "tgkill", "io_uring_setup"):
    nr = lib.seccomp_syscall_resolve_name(name.encode())
    if nr != -1 and lib.seccomp_rule_add(ctx, 0x00050000 | errno.EPERM, nr, 0) != 0:
        raise RuntimeError("Cannot block " + name)
if lib.seccomp_load(ctx) != 0:
    raise RuntimeError("Cannot load the sandbox process filter")
lib.seccomp_release(ctx)
runpy.run_path("/work/solution.py", run_name="__main__")
"#;

/// Added to the system prompt when the run_python tool is offered.
pub const PYTHON_RULE: &str = "## Using run_python\nUse it for exact arithmetic, equations, unit conversions, real-versus-ideal comparisons, counting, grid transformations (test your rule on every example before predicting) and checking numeric options against the question. Do not use it for recall, reading, literary or legal judgement, or opinion. Before trusting output, check that every constant, sign, unit and boundary matches the question, and test a known or small case; for \"first\" or \"smallest\" scan from the start; never hard-code an option just to print it. Each call is a fresh process. If a run fails, fix the cause once and rerun; after two failures solve without it and say the calculation was not verified by code.";

pub const MAX_CHAT_CODE_BYTES: usize = 32_000;
#[cfg(target_os = "linux")]
const CHAT_OUTPUT_BYTES: u64 = 1_000_000;

/// One fresh, isolated Python process for a chat tool call. No open project
/// folder is mounted, even when the caller has one. Output is combined.
#[cfg(target_os = "linux")]
pub fn run_chat_python(code: &str) -> Result<Run, String> {
    use std::io::Read;
    use std::process::Stdio;
    if code.len() > MAX_CHAT_CODE_BYTES {
        return Err("Python code exceeds 32 KB.".into());
    }
    with_scratch(&[("solution.py", code), ("launch.py", CHAT_LAUNCHER)], |dir| {
        let out = std::fs::File::create(dir.join("out")).map_err(|e| e.to_string())?;
        let error = out.try_clone().map_err(|e| e.to_string())?;
        let mut command = sandbox();
        command.args(["--unshare-user", "--disable-userns", "--cap-drop", "ALL", "--size", "16000000",
            "--tmpfs", "/tmp", "--remount-ro", "/dev", "--ro-bind"]).arg(dir)
            .args(["/work", "--chdir", "/work", "--remount-ro", "/", "--clearenv",
                "--setenv", "PATH", "/usr/bin", "--setenv", "OPENBLAS_NUM_THREADS", "1",
                "/usr/bin/prlimit", "--as=1000000000", "--fsize=1000000", "--nofile=64",
                "--core=0", "--cpu=10", "/usr/bin/python3", "-I", "-B", "-u", "/work/launch.py"]);
        // A host-side deadline also covers sandbox startup and native code.
        let mut child = Command::new("timeout");
        clean_env(&mut child);
        child.args(["-s", "KILL", "12", "bwrap"]).args(command.get_args())
            .stdin(Stdio::null()).stdout(out).stderr(error);
        let status = child.status().map_err(|e| format!("No sandbox run: {e}"))?;
        let mut bytes = Vec::new();
        std::fs::File::open(dir.join("out")).map_err(|e| e.to_string())?
            .take(CHAT_OUTPUT_BYTES).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        let raw = String::from_utf8_lossy(&bytes);
        let mut output = tail(&raw);
        if raw.chars().count() > SHOWN || bytes.len() as u64 >= CHAT_OUTPUT_BYTES {
            output.insert_str(0, "[output truncated]\n");
        }
        use std::os::unix::process::ExitStatusExt;
        if matches!(status.code(), Some(124 | 137 | 152)) || matches!(status.signal(), Some(9 | 24)) {
            output.push_str("\n[stopped: time or resource limit]");
        }
        Ok(Run { passed: status.success(), output })
    })
}

#[cfg(not(target_os = "linux"))]
pub fn run_chat_python(_code: &str) -> Result<Run, String> {
    Err(LINUX_ONLY_MSG.into())
}

/// Tool definition with an import probe performed in the same sandbox, once
/// per process. A failed probe is reported honestly, never guessed.
pub fn chat_python_tool() -> serde_json::Value {
    let description = if python_available() {
        static LIBRARIES: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let libraries = LIBRARIES.get_or_init(|| {
            let probe = "import importlib\nfor m in ('math','cmath','fractions','decimal','statistics','numpy','sympy','scipy','mpmath'):\n try:\n  importlib.import_module(m)\n except Exception:\n  continue\n print(m)";
            match run_chat_python(probe) {
                Ok(run) if run.passed => format!("Available math libraries (import checked): {}.", run.output.lines().collect::<Vec<_>>().join(", ")),
                _ => "Math library availability could not be verified in the sandbox.".into(),
            }
        });
        format!("Run Python for calculations and checks. Each call is a fresh process; no saved state, network, home or project files. 12 second deadline, 1 GB address space, bounded output. {libraries} Print the result.")
    } else {
        "Unavailable on this OS (Linux only; requires bubblewrap and seccomp).".into()
    };
    serde_json::json!({"type":"function","function":{"name":"run_python",
        "description":description,
        "parameters":{"type":"object","properties":{"code":{"type":"string","description":"Complete Python code to execute."}},"required":["code"],"additionalProperties":false}}})
}

/// One check that did not hold: the lines it spans and what happened.
struct Failed {
    first: usize,
    last: usize,
    error: String,
}

/// Run the checks one statement at a time. `None`: they never got through.
#[cfg(target_os = "linux")]
fn failing_checks(solution: &str, checks: &str) -> Result<Option<Vec<Failed>>, String> {
    let done = marker();
    let runner = format!(
        "import ast\nns = {{'__name__': 'solution'}}\nexec(compile(open('solution.py').read(), 'solution.py', 'exec'), ns)\nfor node in ast.parse(open('checks.py').read()).body:\n    try:\n        exec(compile(ast.Module(body=[node], type_ignores=[]), 'checks.py', 'exec'), ns)\n    except BaseException as e:\n        print('{done} FAIL', node.lineno, node.end_lineno, type(e).__name__, str(e)[:150].replace(chr(10), ' '))\nprint('{done} END')\n"
    );
    with_scratch(&[("solution.py", solution), ("checks.py", checks), ("run.py", &runner)], |dir| {
        let run = in_sandbox(dir, "run.py")?;
        if !run.output.contains(&format!("{done} END")) {
            return Ok(None);
        }
        let prefix = format!("{done} FAIL ");
        let failed = run.output.lines().filter_map(|line| {
            let mut parts = line.split_once(&prefix)?.1.splitn(3, ' ');
            let first = parts.next()?.parse().ok()?;
            let last = parts.next()?.parse().ok()?;
            Some(Failed { first, last, error: parts.next().unwrap_or("").to_string() })
        });
        Ok(Some(failed.collect()))
    })
}

#[cfg(not(target_os = "linux"))]
fn failing_checks(_solution: &str, _checks: &str) -> Result<Option<Vec<Failed>>, String> {
    Err(LINUX_ONLY_MSG.into())
}

fn lines_of(text: &str, first: usize, last: usize) -> String {
    text.lines().skip(first - 1).take(last + 1 - first).collect::<Vec<_>>().join("\n")
}

/// Drop the lines of the checks judged wrong, keeping the rest runnable.
fn without(checks: &str, spans: &[(usize, usize)]) -> String {
    let kept = checks.lines().enumerate().filter(|(n, _)| !spans.iter().any(|(a, b)| (*a..=*b).contains(&(n + 1))));
    kept.map(|(_, line)| format!("{line}\n")).collect()
}

/// The last fenced code block of a reply (Python or untagged).
pub fn extract_python(reply: &str) -> Option<String> {
    let (mut found, mut with_code) = (None, None);
    let mut block: Option<(bool, String)> = None;
    for line in reply.lines() {
        match (line.trim_start().strip_prefix("```"), block.as_mut()) {
            (Some(tag), None) => block = Some((matches!(tag.trim(), "" | "python" | "py"), String::new())),
            (Some(_), Some(_)) => {
                if let Some((true, code)) = block.take() {
                    if code.contains("def ") || code.contains("class ") {
                        with_code = Some(code.clone());
                    }
                    found = Some(code);
                }
            }
            (None, Some((_, code))) => {
                code.push_str(line);
                code.push('\n');
            }
            (None, None) => {}
        }
    }
    with_code.or(found)
}

/// One message of the exchange with the model: (role, text).
pub type Turn = (&'static str, String);

#[derive(Debug, Clone)]
pub struct Outcome {
    /// The last program the model wrote, if it wrote one.
    pub code: Option<String>,
    /// True only when every check passed.
    pub verified: bool,
    pub tries: usize,
    /// What failed, when `verified` is false.
    pub problem: String,
}

pub const SOLVE_RULES: &str = "Answer with one ```python block: the complete solution, then `if __name__ == \"__main__\":` with at least 8 assert checks you derived from the task, including edge cases. Use only the standard library.";

const CHECK_RULES: &str = "You are reviewing a task before anyone solves it. Reply with one ```python block holding only 6 to 10 assert statements that any correct solution must pass, using the exact function names of the task. Read the rules closely; write only asserts you are certain of.";

/// Most disputed checks judged in one round.
const JUDGED: usize = 4;

/// Ask, without the solution in sight, whether the task really requires what a
/// failing check asserts. True means the check is wrong.
fn check_is_wrong(task: &str, check: &str, error: &str, ask: &mut dyn FnMut(&[Turn]) -> Result<String, String>) -> Result<bool, String> {
    let question = format!(
        "A solution and one check disagree. Decide from the task text alone.\n\nTask:\n{task}\n\nCheck:\n{check}\n\nRunning it gives: {error}\n\nDoes the task require what this check asserts? Quote the deciding rule, work out the expected value step by step, then end with a line that is exactly CHECK-IS-WRONG or CODE-IS-WRONG."
    );
    let reply = ask(&[("user", question)])?;
    Ok(reply.lines().rev().find(|l| !l.trim().is_empty()).is_some_and(|l| l.contains("CHECK-IS-WRONG")))
}

/// Solve `task`: write, run the checks, feed failures back, at most `tries`
/// rounds. `ask` sends the exchange to the model and returns its reply.
pub fn solve(task: &str, tries: usize, ask: &mut dyn FnMut(&[Turn]) -> Result<String, String>) -> Result<Outcome, String> {
    // A second set of checks, written without seeing any solution, so that a
    // misreading in the solution does not also pass its own checks.
    let second = extract_python(&ask(&[("user", format!("{CHECK_RULES}\n\nTask:\n{task}"))])?);
    let mut second = second.filter(|c| c.contains("assert"));
    let mut turns: Vec<Turn> = vec![("user", format!("{task}\n\n{SOLVE_RULES}"))];
    let mut outcome = Outcome { code: None, verified: false, tries: 0, problem: String::new() };
    // How many independent checks the kept attempt fails.
    let mut best = usize::MAX;
    while outcome.tries < tries {
        outcome.tries += 1;
        let reply = ask(&turns)?;
        let Some(code) = extract_python(&reply) else {
            outcome.problem = "The reply had no Python block.".into();
            turns.push(("assistant", reply));
            turns.push(("user", format!("{} {SOLVE_RULES}", outcome.problem)));
            continue;
        };
        let own = run_python(&code, None)?;
        let mut failures = usize::MAX - 1;
        let problem = if !code.contains("assert") {
            Some("The program has no assert checks.".to_string())
        } else if !own.passed {
            Some(format!("Your program failed its own run:\n{}", own.output))
        } else if let Some(checks) = second.clone() {
            match failing_checks(&code, &checks)? {
                None => Some("The independent checks could not run against your code: check the names the task asks for.".to_string()),
                Some(failed) => {
                    let (mut wrong, mut real) = (Vec::new(), Vec::new());
                    for (n, f) in failed.iter().enumerate() {
                        let check = lines_of(&checks, f.first, f.last);
                        if n < JUDGED && check_is_wrong(task, &check, &f.error, ask)? {
                            wrong.push((f.first, f.last));
                        } else {
                            real.push(format!("{check}\n  -> {}", f.error));
                        }
                    }
                    if !wrong.is_empty() {
                        second = Some(without(&checks, &wrong));
                    }
                    failures = real.len();
                    (!real.is_empty()).then(|| {
                        format!(
                            "An independent check of the task fails on your code:\n{}\nFix the cause, then re-check every rule of the task.",
                            real.join("\n")
                        )
                    })
                }
            }
        } else {
            // Own checks alone are not verification.
            outcome.code = Some(code);
            outcome.problem = "No independent checks were produced, so only its own checks ran.".into();
            break;
        };
        if problem.is_none() || failures <= best {
            best = failures;
            outcome.code = Some(code);
        }
        match problem {
            None => {
                outcome.verified = true;
                outcome.problem.clear();
                break;
            }
            Some(problem) => {
                turns.push(("assistant", reply));
                turns.push(("user", format!("{problem}\n\n{SOLVE_RULES}")));
                outcome.problem = problem;
            }
        }
    }
    Ok(outcome)
}

/// What the screen says about an outcome.
pub fn describe(outcome: &Outcome) -> String {
    let code = outcome.code.as_deref().unwrap_or("(no code)").trim_end();
    if outcome.verified {
        format!("```python\n{code}\n```\nChecked: it ran and passed its own checks and a second set written without seeing it (try {}). Checks can miss things.", outcome.tries)
    } else {
        format!("```python\n{code}\n```\nNOT verified after {} tries. {}", outcome.tries, outcome.problem)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn refuses_python_without_linux_sandbox() {
        assert!(!python_available());
        assert!(run_python("print(1)", None).unwrap_err().contains("Linux only"));
        assert!(run_chat_python("print(1)").unwrap_err().contains("Linux only"));
        let tool = chat_python_tool();
        assert!(tool["function"]["description"].as_str().unwrap().contains("Linux only"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_reports_import_checked_math_libraries() {
        let tool = chat_python_tool();
        let description = tool["function"]["description"].as_str().unwrap();
        println!("{description}");
        assert!(description.contains("Available math libraries (import checked):") && description.contains("fractions"), "{description}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_computes_fresh_and_returns_traceback() {
        let good = run_chat_python("import math, fractions; print(math.isqrt(144), fractions.Fraction(1, 3))").unwrap();
        assert!(good.passed && good.output.contains("12 1/3"), "{good:?}");
        assert!(run_chat_python("open('/tmp/marker', 'w').write('x')").unwrap().passed);
        let fresh = run_chat_python("import os; assert not os.path.exists('/tmp/marker')").unwrap();
        assert!(fresh.passed, "{fresh:?}");
        let bad = run_chat_python("raise ValueError('bad calculation')").unwrap();
        assert!(!bad.passed && bad.output.contains("Traceback") && bad.output.contains("ValueError: bad calculation"), "{bad:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_no_home_or_network() {
        let result = run_chat_python("import os, socket\nassert not os.path.exists('/home') and 'HOME' not in os.environ\ntry:\n socket.create_connection(('1.1.1.1', 53), 2)\nexcept OSError:\n pass\nelse:\n raise RuntimeError('network open')").unwrap();
        assert!(result.passed, "{result:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_time_and_output_limits() {
        let loud = run_chat_python("print('x' * 2000000)").unwrap();
        assert!(loud.output.contains("output truncated") && loud.output.chars().count() < 1600, "{loud:?}");
        let started = std::time::Instant::now();
        let slow = run_chat_python("while True: pass").unwrap();
        assert!(!slow.passed && slow.output.contains("limit") && started.elapsed().as_secs() < 16, "{slow:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_blocks_process_bomb_and_caps_memory() {
        let result = run_chat_python("import os, errno\ntry:\n while True: os.fork()\nexcept OSError as e:\n assert e.errno == errno.EPERM\n print('fork blocked')").unwrap();
        assert!(result.passed && result.output.contains("fork blocked"), "{result:?}");
        let memory = run_chat_python("try:\n x = bytearray(2_000_000_000)\nexcept MemoryError:\n print('memory blocked')").unwrap();
        assert!(memory.passed && memory.output.contains("memory blocked"), "{memory:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_passes_or_fails_by_really_running() {
        assert!(run_python("print(1)", None).unwrap().passed);
        let bad = run_python("assert 1 == 2, 'nope'", None).unwrap();
        assert!(!bad.passed && bad.output.contains("nope"), "{bad:?}");
        let checked = run_python("def f(x):\n    return x + 1\n", Some("assert f(1) == 2")).unwrap();
        assert!(checked.passed, "{checked:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_sandbox_has_no_network_no_home_and_a_time_limit() {
        let probe = "import os, socket\nassert not os.path.exists('/home')\nassert 'HOME' not in os.environ\ntry:\n    socket.create_connection(('1.1.1.1', 53), 2)\n    raise SystemExit('network is open')\nexcept OSError:\n    pass\n";
        let run = run_python(probe, None).unwrap();
        assert!(run.passed, "{run:?}");
        let slow = run_python("while True:\n    pass\n", None).unwrap();
        assert!(!slow.passed && slow.output.contains("time limit"), "{slow:?}");
        let loud = run_python("while True:\n    print('x' * 1000)\n", None).unwrap();
        assert!(!loud.passed && loud.output.chars().count() <= SHOWN + 40);
    }

    #[test]
    fn takes_the_last_python_block() {
        let reply = "```text\nno\n```\n```python\na = 1\n```\nthen\n```\nb = 2\n```";
        assert_eq!(extract_python(reply).unwrap(), "b = 2\n");
        assert_eq!(extract_python("no code here"), None);
    }

    #[cfg(target_os = "linux")]
    fn block(code: &str) -> String {
        format!("```python\n{code}\n```")
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn leaving_early_is_not_passing() {
        assert!(!run_python("import sys\nsys.exit(0)\n", Some("assert False")).unwrap().passed);
        assert!(!run_python("import sys\nif __name__ == '__main__':\n    sys.exit(0)\n", None).unwrap().passed);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_wrong_independent_check_is_judged_and_dropped() {
        let mut replies = vec![
            block("assert double(2) == 4\nassert double(3) == 7"),
            block("def double(x):\n    return 2 * x\nif __name__ == '__main__':\n    assert double(1) == 2"),
            "The task says double, so 6.\nCHECK-IS-WRONG".to_string(),
        ]
        .into_iter();
        let out = solve("Write double(x).", 3, &mut |_| Ok(replies.next().unwrap())).unwrap();
        assert!(out.verified && out.tries == 1, "{out:?}");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_right_independent_check_is_fed_back() {
        let mut replies = vec![
            block("assert double(3) == 6"),
            block("def double(x):\n    return x + x + 1\nif __name__ == '__main__':\n    assert double(0) == 1"),
            "CODE-IS-WRONG".to_string(),
            block("def double(x):\n    return 2 * x\nif __name__ == '__main__':\n    assert double(1) == 2"),
        ]
        .into_iter();
        let mut seen = Vec::new();
        let out = solve("Write double(x).", 3, &mut |turns| {
            seen.push(turns.last().unwrap().1.clone());
            Ok(replies.next().unwrap())
        })
        .unwrap();
        assert!(out.verified && out.tries == 2, "{out:?}");
        assert!(seen[3].contains("independent check") && seen[3].contains("assert double(3) == 6"), "{}", seen[3]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn what_never_passes_is_not_called_verified() {
        let mut calls = 0;
        let out = solve("Write f().", 2, &mut |_| {
            calls += 1;
            Ok(if calls == 1 { "no checks".into() } else { block("assert False") })
        })
        .unwrap();
        assert!(!out.verified && out.tries == 2 && out.code.is_some() && out.problem.contains("failed"), "{out:?}");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod host_secrets {
    use super::*;

    const PROBE: &str = "import os\ndata = b''\nfor p in os.listdir('/proc'):\n    if p.isdigit():\n        try:\n            data += open(f'/proc/{p}/environ', 'rb').read()\n        except OSError:\n            pass\nprint('LEAK' if b'host-only-value' in data else 'clean')";

    #[test]
    fn neither_sandbox_shows_the_host_environment() {
        // SAFETY: the variable is read by no other test.
        unsafe { std::env::set_var("SAVANT_HOST_PROBE", "host-only-value") };
        let chat = run_chat_python(PROBE).unwrap();
        let check = run_python(PROBE, None).unwrap();
        assert_eq!((chat.output.trim(), check.output.trim()), ("clean", "clean"));
    }

    #[test]
    fn a_link_left_by_the_program_is_not_followed() {
        let secret = std::env::temp_dir().join(format!("savant-secret-{}", std::process::id()));
        std::fs::write(&secret, "host-only-value").unwrap();
        let code = format!("import os\nos.remove('/work/out')\nos.symlink('{}', '/work/out')", secret.display());
        let run = run_python(&code, None);
        std::fs::remove_file(&secret).unwrap();
        assert!(!format!("{run:?}").contains("host-only-value"), "{run:?}");
    }
}
