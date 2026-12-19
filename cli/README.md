# subq — Savant-Harness CLI

A full-screen TUI and command line interface for Savant-Harness that shares
the same harness as the desktop console: the Rust `harness-core` crate (path
dependency on `../konsol-app/harness-core`) and the console's profile catalog.

When connected (`subq connect`, `/connect`, or `SUBQ_API_KEY`), `subq` sends
live chat completions to `subq-savant-1.4` at `https://api.subq.ai` and
reports real token usage, duration, and cost. When disconnected, it falls back
to `harness-core`'s local mock chain (`Engine not connected (mock)`).

All 24 profile names are harness profiles on the single real engine
`subq-savant-1.4` — not 24 separately trained models. Names and ordering are
read at build time from `konsol-app/src-tauri/src/catalog.rs`, the single
source of truth, so the CLI can never drift from the console.

## Build

```sh
cd ~/Desktop/Savant-Harness/cli
CARGO_BUILD_JOBS=2 nice -n 10 cargo build --release --offline
```

## Connecting to SubQ Savant 1.4

```sh
subq connect          # hidden prompt -> verifies /v1/models -> stores in system keyring
subq status           # shows connection status, masked key (sk-proj…xyz), and models
subq disconnect       # removes API key from system keyring
```

- You can also pipe a key with `subq connect --stdin` or set `SUBQ_API_KEY` in
  your environment (env keys are never written to the keyring).
- Keys are stored in the Linux system keyring via `secret-tool`
  (`service savant-harness account subq`).
- HTTP calls use `curl` with headers piped over STDIN (`-H @-`) and temporary
  `0600` request files deleted immediately after the call — the API key never
  appears in process arguments, logs, or unmasked output.

## Interactive TUI / Shell (Default)

Running `subq` with no arguments opens the full-screen alternate-buffer TUI
when attached to a TTY (or a plain line REPL when piped), exiting with code `0`.

### Interactive Commands

| Input | What it does |
|---|---|
| `/connect` | Prompts for SubQ API key (hidden input), verifies `/v1/models`, and stores in keyring |
| `/disconnect` | Removes the stored SubQ API key from the system keyring |
| `/status` | Shows connection status, masked key, key source, and available models |
| `/models` | Numbered list of the 12 Work AI models (opens 12-model selector in TUI; bare `1-12` selects directly) |
| `/models-live` | Queries `GET /v1/models` to list all live models enabled on your SubQ account |
| `2` or `/orchestrator [model]` | Lists only the three `6.4` orchestrators and their default sub-agent teams; selecting one makes it active |
| `3` or `/subagents` | Lists `6.3`, `6.2`, and `6.1` sub-agents grouped by their `6.4` orchestrator |
| `/sub [1\|2\|3 <model\|off>]` | Shows or configures the 3 sub-agent slots for the active `6.4` orchestrator (`1-12`, model ID, or `off`) |
| `/sub-effort <1\|2\|3> <low\|high\|max>` | Sets an individual reasoning effort (`Low`, `High`, `Max`) for sub-agent slot 1, 2, or 3 |
| `/team [on\|off\|reset]` | Enables/disables real 6.4 multi-agent orchestration (default: `on`) or resets the 3 slots to the MASTER team |
| `/do <task>` | SubQ Savant 1.4 works in the current folder with tools; every write and command asks `[y/N]` first (see below) |
| `/crew` | Runs `hc ls` and shows live `herdr` terminals (address, agent, status) |
| `/peek <t>` | Runs `hc read --lines 40 <t>` to inspect a terminal screen (read-only) |
| `/ask <t> <message>` | Sends a message via `hc send <t> <message>` after explicit `Send to <t>? [y/N]` confirmation |
| `/howto agents` | Interactive guide explaining sub-agents, 6.4 orchestrators, handoff steps, and token/cost limits |
| `/howto terminals` | Interactive guide explaining `hc` terminal management, crew roles, and safety rules |
| `/use [model\|1-12]` | Opens the 12-model selector in TUI or switches the active model directly |
| `/effort <low\|high\|max>` | Sets `reasoning_effort` (`Low`, `High`, `Max`; default `Max`; legacy `light`/`medium` accepted) |
| `/info [model]` | Shows thinking capability, expertise, context budget, role, and orchestration eligibility |
| `/usage` | Shows session totals: requests, input/cache/output/reasoning/total tokens, elapsed duration (s and min), and cost |
| `/clear` | Clears the TUI conversation area and session chat history |
| `/help` | Shows interactive command reference |
| `/exit` | Exits with code `0` |
| `<plain text>` | Sends a live request to `subq-savant-1.4` when connected, or runs `harness-core`'s mock chain when disconnected. If a `6.4` orchestrator is active, displays the delegation trace (`planned delegation` in live mode) above the single call. |

Terminal styling uses only default terminal colors with bold/dim/reverse
emphasis, and automatically disables ANSI escapes when `NO_COLOR` is set or
output is not a TTY.

## Working in a folder: /do

`/do <task>` gives SubQ Savant 1.4 four tools (`list_dir`, `read_file`,
`write_file`, `run_command`) to work in the folder where `subq` was started.

- It reads on its own; each write and each command is displayed first and needs `y`.
- It cannot reach paths outside the folder.
- Files that look secret and dangerous commands are rejected.
- Commands execute in a cleaned environment, without API keys or tokens.
- One task ends after 16 model calls.

## Subcommands

| Command | What it does |
|---|---|
| `subq` | Starts the interactive Savant-Harness TUI / shell |
| `subq connect [--stdin]` | Verifies and stores a SubQ API key in the system keyring |
| `subq disconnect` | Removes the stored SubQ API key from the system keyring |
| `subq status [--json]` | Reports connection state, masked key, and models |
| `subq models [--area chat\|work] [--details] [--json]` | Lists the 12 Work models (or 12 Chat profiles with `--area chat`) |
| `subq orchestrator [NAME] [--tier 6.4\|6.3\|6.2\|6.1] [--json]` | Lists the three `6.4` orchestrators (or details for one); non-6.4 tiers print `Only 6.4 models can orchestrate` |
| `subq subagents [NAME] [--orchestrator NAME] [--json]` | Lists `6.3` / `6.2` / `6.1` sub-agents grouped by orchestrator |
| `subq --version`, `subq --help` | Version and help |

## Multi-Agent Orchestration & Sub-Agents

Run `/howto agents` inside `subq` anytime for the built-in guide.

1. **What are sub-agents?**
   Savant-Harness defines 12 core Work agents across four generations (`6.1`
   Analytical, `6.2` Dialectical, `6.3` Synthetical, `6.4` Reflectical), all
   running on the single real engine `subq-savant-1.4`. Each agent carries its
   embedded identity, working style (`SAVANT-12-AGENTS.md` / `SAVANT-HARNESS-MASTER.md`),
   and discipline rules.
2. **Who can orchestrate? (`6.4` only)**
   - `SUB-Q6.4-Robust` → `SUB-Q6.3-Vertex` → `SUB-Q6.3-Zenith` → `SUB-Q6.3-Savant` (chaotic systems & synthesis)
   - `SUB-Q6.4-Zenith` → `SUB-Q6.1-Savant` → `SUB-Q6.1-Robust` → `SUB-Q6.1-Vertex` (crisis & rapid research)
   - `SUB-Q6.4-Savant` → `SUB-Q6.2-Vertex` → `SUB-Q6.2-Robust` → `SUB-Q6.2-Zenith` (evidence-based loop)
   - `6.3`, `6.2`, and `6.1` profiles cannot orchestrate; selecting one always executes a single direct call with its own identity.
3. **Live execution steps (when connected & `/team on`)**
   - **Step 1 (Planning):** Active `6.4` orchestrator divides the prompt into JSON `[{"agent","task"}]` (≤ 600 tokens).
   - **Step 2 (Sub-agents):** Up to 3 sub-agents run sequentially with their own system prompts, receiving the user task, assigned subtask, and prior handoff notes, and returning concise 7-field handoff notes (`source`, `target`, `problem`, `evidence`, `alternatives`, `uncertainties`, `requested_action`; ≤ 600 tokens each).
   - **Step 3 (Final synthesis):** The `6.4` orchestrator produces the final answer plus an `Evidence & Uncertainties` summary (≤ 1200 tokens).
   - Each step renders live (`▸ SUB-Q6.3-Vertex … working` → duration & tokens) followed by the aggregated team summary.
4. **Cost & safety limits**
   - Hard cap of **3 sub-agents** and **5 total API calls** per turn.
   - If any step errors, it is marked `failed` and the orchestrator continues with the remaining notes rather than aborting.
   - Toggle multi-agent orchestration anytime with `/team off` (single call) or `/team on` (default).
   - When disconnected, the same steps preview locally in mock mode with zero network calls.

### Customizing the team

- **TUI Team & Model picker (`/models` or `/use`):**
  - 6 rows: `Orchestrator`, `Sub-agent 1`, `Sub-agent 2`, `Sub-agent 3`, `Model` (active when Orchestrator is `Off`), and `Reset team`.
  - Keys: `Tab` / `Shift+Tab` switch rows, `↑`/`↓` cycle models or `Off`, `←`/`→` adjust per-row effort (`Low` / `High` / `Max`), `Enter` applies (or resets to MASTER on `Reset team`), `Esc` cancels.
- **MASTER defaults & rules:**
  - Switching to a `6.4` orchestrator loads its MASTER 3-slot team at `Max` effort in execution order.
  - Each slot can use any of the 12 Work models (including another `6.4` model) or `Off`, **except** the orchestrator's own model and duplicate slots.
  - Each active sub-agent runs with its own configured effort (`Low` / `High` / `Max`).
  - Turning all 3 slots `Off` runs a single orchestrator call (`All sub-agents are Off — single orchestrator call.`).
  - The hard cap of **≤ 5 API calls** per turn (`1` plan + up to `3` sub-agents + `1` final) always holds.
  - `/team reset` restores the active orchestrator's MASTER team.
- **Status bar format:**
  - Orchestrated mode: `Orch 6.4-Savant(Max) · Subs 6.2-Vertex(M) 6.2-Robust(M) 6.2-Zenith(M)` (`off` for disabled slots).
  - Single-model mode: `Model 6.2-Zenith(Max)`.

## Team & Terminals

Run `/howto terminals` inside `subq` anytime for the built-in guide.

- **Environment awareness:** Every agent's system prompt embeds the Savant-Harness
  agents (12 Work models, 12 Chat profiles, 4 bots, 6.4-only orchestration), the
  connected SubQ account models and the harness rules. Terminal addresses are
  dynamic and never hard-coded.
- **Safe `hc` commands inside `subq`:**
  - `/crew` — runs `hc ls` and displays live terminals in a table card.
  - `/peek <t>` — runs `hc read --lines 40 <t>` to view recent terminal output.
  - `/ask <t> <message>` — asks `Send to <t>? [y/N]` and only runs `hc send <t> <message>` after explicit `y` confirmation.
  - `/models-live` — queries `GET /v1/models` to list all live models on the connected SubQ account.
- **Strict safety boundaries:** `subq` never invokes `hc kill`, `hc rm`, or `hc run`.
  If an agent suggests terminal work in a reply, it only suggests the command —
  shell commands run only inside `/do`, after you type `y`.

## Pricing & Usage

- Default SubQ Savant 1.4 list pricing: `$0.10` input, `$0.01` cached input,
  `$0.50` output & reasoning per 1M tokens.
- Optional override: `~/.config/savant-harness/pricing.toml` (`input`, `cache`,
  `output`, `reasoning` in USD per 1M tokens; never auto-created).
- When connected, token counts come directly from the API `usage` response
  (`prompt_tokens`, `cached_tokens`, `completion_tokens`, `reasoning_tokens`).
  When disconnected, tokens are estimated locally (`~4 chars = 1 token`).
- Usage is logged locally to `~/.local/share/savant-harness/cli-usage.jsonl`.
  The desktop console's storage is never read or modified.

## Exit Codes

| Code | Meaning |
|---|---|
| `0` | Success (including interactive shell exit) |
| `1` | Runtime error (empty input, API/network failure, I/O failure) |
| `2` | Usage error (invalid CLI arguments, reported by `clap`) |
| `3` | Unknown model, agent, or effort selection |

## Tests

```sh
cargo test --offline
```
