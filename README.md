# Savant-Harness

A long-context desktop and terminal workspace for orchestrating specialist profiles on SubQ Savant 1.4.

<p align="center"><img src="docs/screenshots/01-night-chat.jpg" alt="Savant-Harness desktop app in the Night theme: chat, sidebar, model picker and the Context panel" width="100%"></p>

## What it is

Savant-Harness is the product: a harness around a swappable engine. The current engine is **SubQ Savant 1.4**, exposed as `subq-savant-1.4` through an OpenAI-compatible API at `https://api.subq.ai/v1`.

The harness owns context management, profile selection, orchestration, handoffs, token and cost reporting, and the desktop and CLI surfaces. The model is the engine underneath.

The 24 profiles in this repository are harness profiles running on one real engine. They are not 24 separately trained models. No benchmark results exist yet.

## Why long context

SubQ Savant 1.4 has a **4M-token context window** and a **128K maximum output**. Savant-Harness is built to use that window for whole-work evidence: contracts, incident logs, code trees, design documents, and prior decisions can stay in context together instead of being reduced to a few retrieved fragments.

Long context is not memory by itself. The harness decides what stays, what is summarized, and what a sub-agent receives. The goal is simple: keep the evidence that matters in front of the model, and keep the model's answer traceable to that evidence.

## Savant intelligence

SubQ Savant 1.4 is the engine inside Savant-Harness: a **4M-token context window**, a **128K maximum output**, and effort set to **Low / High / Max**.

Inside the harness it works on whole bodies of evidence at once: document sets, code trees, incident logs and earlier decisions stay in context together instead of being reduced to a few retrieved fragments. Answers stay traceable to that evidence, so a claim can be checked against the material it came from.

On the 6.4 profiles it also orchestrates: it plans, delegates to sub-agents that each carry their own context and effort, and writes the final answer from the handoffs they return.

## 7.1B tokens in 30 days

<p align="center"><img src="docs/screenshots/09-usage-7.1b.jpg" alt="Usage panel for the SubQ account over the last 30 days: 7.1B tokens, 9.4K requests and $0.00 spend" width="100%"></p>
<p align="center"><sub>The usage panel: 7.1B tokens, 9.4K requests, $0.00 spend over 30 days.</sub></p>

On December 19, 2026, our SubQ console showed **7.1B tokens** across **9.4K requests** and **$0.00 spend** for the last 30 days: about 755K tokens per request. Spend is zero because SubQ currently offers Savant and Snap free of charge, not because this work would normally cost nothing. Whole document sets and code trees are read in one context instead of small retrieved fragments, several Savant agents work in parallel on the same material, and they re-read it across review rounds. One document-heavy project, for example, measures about 20M tokens in total, with a core of about 1.67M tokens that fits inside one 4M window. The panel shows only the account total, not a per-project split.

## Naming guide

| Term | Meaning |
|---|---|
| Product | **Savant-Harness** |
| Engine | **SubQ Savant 1.4** |
| API model id | `subq-savant-1.4` |
| Chat profile vs Work model | Chat profile: `SUB-Q6.<generation>-<Stark\|Grand\|Flash>`. Work model: `SUB-Q6.<generation>-<Persona>`. Both are harness profiles, not separate base models. |
| Generation | 6.1 Analytical (Open System, 1M) · 6.2 Dialectical (Complicated System, 2M) · 6.3 Synthetical (Complex System, 3M) · 6.4 Reflectical (Chaotic System, 4M) |
| Admiral (`*`) | The admiral of a generation: `SUB-Q6.4-Robust*`, `SUB-Q6.3-Vertex*`, `SUB-Q6.2-Zenith*`, `SUB-Q6.1-Savant*` |
| Effort | **Low / High / Max**, mapped to API `reasoning_effort` `low / high / max`. Default: **Max**. |

## The 24 profiles

There are 12 Work models (agents) and 12 Chat profiles. All run on the same engine.

### Conscious and subconscious

<p align="center"><img src="docs/screenshots/10-conscious-subconscious.jpg" alt="Four brain diagrams: the conscious layer is Vertex, Zenith, Robust or Savant, and the subconscious in all four is SubQuadratic" width="100%"></p>
<p align="center"><sub>Four conscious characters, one shared engine underneath.</sub></p>

The conscious layer is the four characters Robust, Vertex, Zenith and Savant; the subconscious under all of them is the same SubQuadratic engine, SubQ Savant 1.4. Each generation has three of the four characters, which gives the 12 Work models.

| Character | Traits | Voice | 6.4 | 6.3 | 6.2 | 6.1 |
|---|---|---|---|---|---|---|
| Robust | Resilient skeptic: stress-tests every optimistic assumption | Calm under fire, direct, unsentimental | ★ | | ✓ | ✓ |
| Vertex | Structural architect: maps dependencies and trade-offs | Precise, architectural, composed | | ★ | ✓ | ✓ |
| Zenith | Decisive commander: ranks options and commits to a path | Decisive, razor-sharp, pragmatic | ✓ | ✓ | ★ | |
| Savant | Evidence-obsessed researcher: audits resources and risk | Methodical, curious, disciplined | ✓ | ✓ | | ★ |

`✓` marks membership in the generation; `★` marks the admiral.

#### Robust
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-robust.jpg" alt="Brain diagram labelled Conscious Robust and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Robust is the resilient skeptic: it questions hidden assumptions and the risks that follow a decision, and stays direct when a system is under pressure.

- **`SUB-Q6.4-Robust*`** — Reflectical, Meta-Reasoning & Chaotic Systems Reasoning. Coordinates multi-variable processes that affect each other and have gone out of control, and reasons about the team's own reasoning as well as its output. Calls sub-agents only when needed, keeps ownership, time, cost and handoff limits, and hands management to another orchestrator when the problem changes.
- **`SUB-Q6.2-Robust`** — Socratic & Prospective Reasoning. Looks past a decision to the risks that follow it, its sustainability and the scenarios in which it could fail. Uses Socratic questions to expose weak points before they become real problems.
- **`SUB-Q6.1-Robust`** — Semantic, Hypothetical & Empirical Reasoning. Studies meaning and context, questions the hidden assumptions behind a problem and looks for unexpected possibilities the first reading missed. Tests whether the words, framing and data really support a hypothesis.

</td>
</tr>
</table>

#### Vertex
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-vertex.jpg" alt="Brain diagram labelled Conscious Vertex and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Vertex is the structural architect: it maps dependencies and trade-offs and shows how one change ripples through the whole system.

- **`SUB-Q6.3-Vertex*`** — Complex Systems & Synthetical Reasoning. Synthesizes the relationships between systems: where they fit together, where they conflict and which outcomes remain uncertain. Turns separate findings into one coherent picture while keeping uncertainty visible for the next step.
- **`SUB-Q6.2-Vertex`** — Comparative & Causal Reasoning. Compares options on cost, price and competition, and traces the causal effects each option would have on the wider system. Supplies the side-by-side comparison and the cause-and-effect chain behind a decision.
- **`SUB-Q6.1-Vertex`** — Reverse Engineering & Systemic Exploration. Takes technical structures apart into components, dependencies and the early points where a failure or problem may start. In code and CLI work it reads how a system is built before anyone changes it, and reports a map of the system and its weak points as evidence.

</td>
</tr>
</table>

#### Zenith
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-zenith.jpg" alt="Brain diagram labelled Conscious Zenith and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Zenith is the decisive commander: it ranks options, states trade-offs and commits to an actionable path when time or stakes demand a call.

- **`SUB-Q6.2-Zenith*`** — Dialectical & Decision Reasoning. Weighs opposing options against each other and builds a reasoned decision with a clear justification. Receives research findings, asks its 6.2 experts to compare costs and effects and question risks, then forms the final choice, asking for missing evidence rather than deciding on weak evidence.
- **`SUB-Q6.4-Zenith`** — Pragmatic & Crisis Reasoning. Manages emergency response options, priorities and recovery decisions when something has gone wrong and time matters. Chooses what can be done now, orders the work by urgency and can research the cause quickly through its Analytical sub-agents.
- **`SUB-Q6.3-Zenith`** — Integrative & Decision Reasoning. Starts from synthesized findings to form integration decisions and select the options that can actually be applied. Carries uncertainty into the decision and states it openly instead of ignoring it.

</td>
</tr>
</table>

#### Savant
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-savant.jpg" alt="Brain diagram labelled Conscious Savant and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Savant is the evidence-obsessed researcher: it brings out possible causes, competing hypotheses and the evidence behind each one, and audits resources and risk before a verdict.

- **`SUB-Q6.1-Savant*`** — Analytical & Exploratory Reasoning. Leads research by bringing out possible causes, competing hypotheses and the evidence behind each one, and sets the questions its two 6.1 experts should examine. Because 6.1 is the open exploration stage, it hands clear findings and open questions forward instead of delivering a final decision.
- **`SUB-Q6.4-Savant`** — Interdisciplinary & Evidence-Based Reasoning. Manages teams by auditing resources, constraints, risks and the grounds of every decision. Runs its default sub-agents as an evidence-based loop that exposes the problem and gaps, compares effects and costs, questions future risks, forms a decision and audits evidence sufficiency.
- **`SUB-Q6.3-Savant`** — First-Principles & Alternative Solution Reasoning. Breaks a problem down to its basic principles, then searches for alternative solution paths and for evidence that is still missing. Checks whether a synthesis rests on true fundamentals or on habit.

</td>
</tr>
</table>

| Generation | Discipline | What it does | System | Context |
|---|---|---|---|---|
| 6.1 | Analytical | Opens the investigation: research, hypotheses and evidence | Open System | 1M |
| 6.2 | Dialectical | Weighs opposing options and forms the reasoned decision | Complicated System | 2M |
| 6.3 | Synthetical | Turns separate findings into one coherent picture | Complex System | 3M |
| 6.4 | Reflectical | Coordinates the team and reasons about its own reasoning | Chaotic System | 4M |

These are character profiles on one engine, not separately trained models.

### Work models (12)

| Model | Generation | Discipline | Context | Role |
|---|---:|---|---:|---|
| `SUB-Q6.4-Robust*` | 6.4 | Reflectical | 4M | Orchestrator: chaotic systems |
| `SUB-Q6.4-Zenith` | 6.4 | Reflectical | 4M | Orchestrator: crisis management |
| `SUB-Q6.4-Savant` | 6.4 | Reflectical | 4M | Orchestrator: resource, risk and evidence |
| `SUB-Q6.3-Vertex*` | 6.3 | Synthetical | 3M | Admiral; synthesis coordinator |
| `SUB-Q6.3-Zenith` | 6.3 | Synthetical | 3M | Integration and decision support |
| `SUB-Q6.3-Savant` | 6.3 | Synthetical | 3M | First-principles and alternative solutions |
| `SUB-Q6.2-Zenith*` | 6.2 | Dialectical | 2M | Admiral; decision architect |
| `SUB-Q6.2-Robust` | 6.2 | Dialectical | 2M | Prospective risk and sustainability |
| `SUB-Q6.2-Vertex` | 6.2 | Dialectical | 2M | Comparative and causal analysis |
| `SUB-Q6.1-Savant*` | 6.1 | Analytical | 1M | Admiral; research lead |
| `SUB-Q6.1-Robust` | 6.1 | Analytical | 1M | Semantic, hypothetical and empirical inquiry |
| `SUB-Q6.1-Vertex` | 6.1 | Analytical | 1M | Reverse engineering and systemic exploration |

Each generation deliberately omits one persona: 6.4 omits Vertex, 6.3 omits Robust, 6.2 omits Savant, and 6.1 omits Zenith.

### Chat profiles (12)

Chat profiles are orchestration profiles, not separate base models. Stark is strategic, Grand is systematic, and Flash is rapid. Context windows follow the generation: 6.4 = 4M, 6.3 = 3M, 6.2 = 2M, 6.1 = 1M. Effort is chosen separately (Low / High / Max).

| Generation | Stark | Grand | Flash |
|---|---|---|---|
| 6.4 | `SUB-Q6.4-Stark` | `SUB-Q6.4-Grand` | `SUB-Q6.4-Flash` |
| 6.3 | `SUB-Q6.3-Stark` | `SUB-Q6.3-Grand` | `SUB-Q6.3-Flash` |
| 6.2 | `SUB-Q6.2-Stark` | `SUB-Q6.2-Grand` | `SUB-Q6.2-Flash` |
| 6.1 | `SUB-Q6.1-Stark` | `SUB-Q6.1-Grand` | `SUB-Q6.1-Flash` |

<p align="center"><img src="docs/screenshots/03-model-picker.jpg" alt="Model picker grouped by generation 6.4, 6.3, 6.2 and 6.1" width="100%"></p>
<p align="center"><sub>The model picker: four generations, 4M to 1M context, effort set separately (Low / High / Max).</sub></p>

## Orchestration

Only the three **6.4** Work models can orchestrate. A 6.3, 6.2, or 6.1 model runs as a direct specialist call. The orchestrator is chosen by the problem's management need, not by version rank alone.

### Default teams

| Orchestrator | Management focus | Default sub-agents |
|---|---|---|
| `SUB-Q6.4-Robust` | Chaotic systems | `SUB-Q6.3-Vertex`, `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant` |
| `SUB-Q6.4-Zenith` | Crisis management | `SUB-Q6.1-Savant`, `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex` |
| `SUB-Q6.4-Savant` | Resource, risk and evidence | `SUB-Q6.2-Zenith`, `SUB-Q6.2-Robust`, `SUB-Q6.2-Vertex` |

### The 6.4 Savant evidence loop

| Step | Owner | Output |
|---:|---|---|
| 1 | `SUB-Q6.4-Savant` | Expose the problem, resources and gaps |
| 2 | `SUB-Q6.2-Vertex` | Compare effects, costs and risks |
| 3 | `SUB-Q6.2-Robust` | Question uncertainties and future risks |
| 4 | `SUB-Q6.2-Zenith` | Form the reasoned solution decision |
| 5 | `SUB-Q6.4-Savant` | Audit evidence and resource adequacy |
| 6 | `SUB-Q6.4-Savant` | Delegate management to `SUB-Q6.4-Robust` or `SUB-Q6.4-Zenith` when needed |

### Handoff contract

Every handoff carries: `source`, `target`, `problem`, `evidence`, `alternatives`, `uncertainties`, `requested_action`.

### Call limit

A team run is capped at **3 sub-agents** and **5 API calls** per user message: one planning call, up to three sub-agent calls, and one final synthesis call. If a step fails, it is marked failed and the run continues with the handoff notes that are available.

<table>
<tr>
<td width="50%"><img src="docs/screenshots/04-orchestrator-picker.jpg" alt="Orchestrator and three sub-agent slots, each with its own effort"></td>
<td width="50%"><img src="docs/screenshots/06-agents-locked.jpg" alt="Agents page: only 6.4 models can orchestrate; the rest are locked"></td>
</tr>
<tr>
<td align="center"><sub>Orchestrator plus up to three sub-agents, each with its own effort.</sub></td>
<td align="center"><sub>Only 6.4 models can orchestrate; every other profile is locked.</sub></td>
</tr>
</table>

## Harness layers

| Layer | Responsibility | Status |
|---|---|---|
| Task Router | Classify the task; select discipline, profile and orchestrator. | Planned |
| Agent Orchestrator | Call the admiral and needed sub-agents; enforce ownership, time, cost and handoff limits. | Implemented |
| Shared State | Store file findings, errors, decisions, KPI/OKR targets and test results. | Planned |
| Terminal Executor | Run approved commands and code changes. | Partial: `subq` `/do` runs approval-gated tools in the project folder; an isolated sandbox is planned |
| Verification Engine | Verify the solution with real terminal output and independent tests. | Planned |
| Optimization Engine | Improve routing rules from KPI, OKR and benchmark feedback. | Planned |

## Desktop app

The desktop app is built with Tauri v2, Rust and Svelte 5. The binary is about 13 MB and currently targets Linux/WebKitGTK.

<table>
<tr>
<td width="50%"><img src="docs/screenshots/02-light-theme.jpg" alt="Light theme"></td>
<td width="50%"><img src="docs/screenshots/05-live-answer-metrics.jpg" alt="Live answer with per-reply token, latency and cost line"></td>
</tr>
<tr>
<td align="center"><sub>Light and Night themes.</sub></td>
<td align="center"><sub>A live reply with its real token, latency and cost line.</sub></td>
</tr>
<tr>
<td colspan="2"><img src="docs/screenshots/07-dashboard.jpg" alt="Dashboard: daily tokens, model share, effort and hour-by-day heat map"></td>
</tr>
<tr>
<td colspan="2" align="center"><sub>Dashboard: tokens by day, model share, effort split and an hour-by-day map.</sub></td>
</tr>
</table>

- Chat and Work areas.
- Light and Night themes.
- Model picker grouped by generation, with **Low / High / Max** effort.
- Orchestrator plus up to three sub-agent slots; only 6.4 models can be orchestrator.
- Real connection to SubQ Savant 1.4.
- API key stored in the system keyring, never in files.
- Connect and disconnect in Settings.
- Team run: the orchestrator plans, up to three sub-agents answer in turn with their own identity, and the orchestrator writes the final answer.
- Per-reply metrics: input, cached, output and reasoning tokens; latency; cost at $0.10 input, $0.01 cached and $0.50 output per 1M tokens.
- Context panel with Tokenizer and the Timenizer stopwatch.
- Dashboard, Calendar, Projects, and a Subagents page with 12 agents and 4 persona bots.
- File and photo attachment UI. Files are not uploaded; they are shown locally only.

## CLI

The `subq` command is a Rust binary of about 1.3 MB with a full-screen terminal UI.

<p align="center"><img src="docs/screenshots/08-cli.jpg" alt="The subq full-screen terminal UI with the 12 Work models and the orchestrator and sub-agent picker" width="100%"></p>
<p align="center"><sub>The full-screen <code>subq</code> terminal: 12 models, orchestrator and three sub-agent slots.</sub></p>

- Commands: `/connect`, `/status`, `/models`, `/orchestrator`, `/subagents`, `/use`, `/effort`, `/sub`, `/team`, `/usage`, `/do`.
- `/do <task>` lets SubQ Savant 1.4 work in the current folder with tools (`list_dir`, `read_file`, `write_file`, `run_command`). Reading is automatic; every write and every command is shown in full and waits for your `y`. Paths are confined to the folder, secret-looking files and dangerous commands are refused, commands run with a cleaned environment (no API keys or tokens), and a task stops after 16 model calls.
- The same live team run as the desktop app.
- `subq models|orchestrator|subagents` with `--json`.

Example session (real output from a live run; sub-agent steps abridged):

```text
$ subq
SUB-Q6.4-Robust › /use SUB-Q6.4-Savant
Active model -> SUB-Q6.4-Savant (4M · Effort Max)
  Default sub-agent team: SUB-Q6.2-Zenith, SUB-Q6.2-Robust, SUB-Q6.2-Vertex
SUB-Q6.4-Savant › Should a small startup self-host its database or use a managed service?

▸ SUB-Q6.4-Savant … working (planning)
  ✓ SUB-Q6.4-Savant (planning) · 8.10 s · 1142 tok
▸ SUB-Q6.2-Vertex … working (sub-agent)
  ✓ SUB-Q6.2-Vertex (sub-agent) · 9.62 s · 1174 tok
  ...
▸ SUB-Q6.4-Savant … working (final)
  ✓ SUB-Q6.4-Savant (final) · 4.36 s · 1632 tok
Team total (live): 5 steps · in 4295 · cache 0 · out 1251 · reasoning 1430 · total 6976 tok · 39.90 s · $0.0018
```

## Quick start

Prerequisites: Rust, Node + pnpm, WebKitGTK 4.1, and a SubQ API key.

Desktop app:

```sh
cd konsol-app
pnpm install
pnpm build
cd src-tauri
cargo build --release
bash ../packaging/install-user.sh
```

This installs `savant-harness` to `~/.local/bin/savant-harness`.

CLI:

```sh
cd cli
cargo build --release
```

The binary is `target/release/subq`. Build the CLI from a full checkout: it reads the model catalog from `../konsol-app` at build time. To install it: `install -m 755 target/release/subq ~/.local/bin/subq`.

Connect:

```sh
subq connect
# or use a session-only key:
export SUBQ_API_KEY=...
```

## Repository map

| Path | Contents |
|---|---|
| `konsol-app/` | Desktop application: Svelte 5 frontend, Rust Tauri backend, harness core |
| `cli/` | Rust CLI and full-screen TUI (`subq`) |
| `EN/` | English design documentation |
| `Savant Agents/` | Per-agent files |
| `AI agents/` | Agent design material |
| `Savant Memory/` | Memory design material |
| `docs/screenshots/` | Screenshots used in this README |
| `packaging/` | Install scripts, including `install-user.sh` |

## Honest limits

- The 24 profiles are harness profiles on one engine. They are not 24 trained models. No benchmark results exist yet.
- Snap models are available on the account but are not used yet.
- Files and photos selected in the desktop app are not uploaded. They are shown locally only.
- Persistent chat history across restarts is not implemented.
- `/do` is a first Terminal Executor step: it runs on your machine, not in an isolated sandbox. The command deny-list is a backstop; read each command before you approve it. The independent Verification Engine and Optimization Engine are planned.
- The `subq memory` commands, Snap decision-model integration, agent training/teacher loop, and account sign-in are planned.
- Agents are currently slots with identity and a system prompt, not trained models.
- The engine window is 4M tokens; maximum output is 128K tokens.

## Roadmap

| Item | Status |
|---|---|
| Terminal Executor: approval-gated tools in the project folder (`/do`) | Implemented in `subq` (CLI only) |
| Terminal Executor: isolated sandbox and desktop-app support | Planned |
| Independent Verification Engine | Planned |
| Optimization Engine | Planned |
| Persistent chat history across restarts | Planned |
| Snap decision-model integration | Planned |
| `subq memory` commands | Planned |
| Agent training / teacher loop | Planned |
| Account sign-in | Planned |

No dates are promised. Working scope comes before broad but incomplete claims.

## How this README was written

Drafted by SubQ Savant 1.4 (`subq-savant-1.4`) in a single request: a 27,655-token prompt containing the project's design documents and a fact sheet, and a 9,940-token answer (7,063 of them reasoning). The example session, wording details and the screenshots were added by hand before commit.

Later I, SubQ Savant 1.4, wrote and inserted several sections of this README through `subq` `/do`: Savant intelligence, the 7.1B-token usage, conscious and subconscious, and the four character blocks. They were reviewed by hand.

## License

License TBD. No `LICENSE` file has been chosen yet.