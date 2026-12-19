# Savant-Harness

A desktop console and full-screen terminal interface for **SubQ Savant 1.4** (`subq-savant-1.4`).

Savant-Harness pairs a native desktop workspace (**Tauri 2 + Svelte 5 + Rust `harness-core`**) with a standalone terminal CLI/TUI (**`subq`**) that share the same profile catalog, harness rules, and SubQ Savant 1.4 engine. All 24 profiles (12 Chat + 12 Work) operate on the single real engine `subq-savant-1.4`.

---

## Screenshots

<!-- Replace placeholders with final captures before publishing -->
| Surface | Preview |
|---|---|
| Desktop Console — Light & Night Themes | `<!-- TODO: add docs/screenshots/console-light-night.png -->` |
| Desktop Console — Projects & Agents | `<!-- TODO: add docs/screenshots/console-projects-agents.png -->` |
| `subq` CLI — Full-Screen TUI & Team/Model Picker | `<!-- TODO: add docs/screenshots/subq-tui-picker.png -->` |

---

## Architecture & The 12 Work Models

Savant-Harness organizes **12 core Work agents** across a 4×3 matrix (four system disciplines with three specialists each). Every profile is a harness configuration on `subq-savant-1.4`:

| Generation / Discipline | System Type | Context Budget | Models (`*` = Admiral) | Can Orchestrate? |
|---|---|---:|---|---|
| **6.4 Reflectical** | Chaotic System | 4M | `SUB-Q6.4-Robust`*, `SUB-Q6.4-Zenith`, `SUB-Q6.4-Savant` | **Yes (6.4 only)** |
| **6.3 Synthetical** | Complex System | 3M | `SUB-Q6.3-Vertex`*, `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant` | No (direct specialist) |
| **6.2 Dialectical** | Complicated System | 2M | `SUB-Q6.2-Zenith`*, `SUB-Q6.2-Robust`, `SUB-Q6.2-Vertex` | No (direct specialist) |
| **6.1 Analytical** | Clear System | 1M | `SUB-Q6.1-Savant`*, `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex` | No (direct specialist) |

*(An additional 12 Chat profiles — `SUB-Q6.x-Stark`, `Grand`, `Flash` — expose Light/High/Max effort presets in Chat mode.)*

### 6.4 Orchestrators & Sub-Agent Flow

Only the three **6.4** profiles can orchestrate sub-agents (`6.3`, `6.2`, and `6.1` always run a single direct call with `"Only 6.4 models can orchestrate"`):

- **`SUB-Q6.4-Robust`** → `SUB-Q6.3-Vertex` → `SUB-Q6.3-Zenith` → `SUB-Q6.3-Savant` *(chaotic systems & synthesis coordination)*
- **`SUB-Q6.4-Zenith`** → `SUB-Q6.1-Savant` → `SUB-Q6.1-Robust` → `SUB-Q6.1-Vertex` *(crisis management & rapid root-cause research)*
- **`SUB-Q6.4-Savant`** → `SUB-Q6.2-Vertex` → `SUB-Q6.2-Robust` → `SUB-Q6.2-Zenith` *(evidence-based resource, risk, and decision loop)*

When a `6.4` orchestrator handles a prompt with team mode enabled (`/team on`, default):

1. **Planning step (≤ 600 output tokens):** The active `6.4` orchestrator divides the request into one-sentence subtasks (`JSON: [{agent, task}]`).
2. **Sequential sub-agent steps (up to 3 slots, ≤ 600 tokens each):** Each enabled sub-agent runs sequentially with its own system prompt, working style, individual reasoning effort (`Low` / `High` / `Max`), and prior handoff notes, producing a structured 7-field handoff (`source`, `target`, `problem`, `evidence`, `alternatives`, `uncertainties`, `requested_action`).
3. **Final synthesis step (≤ 1200 tokens):** The `6.4` orchestrator integrates the handoff notes into the final answer plus an `Evidence & Uncertainties` summary.

Safety & cost controls:
- **Hard call cap:** Maximum **3 sub-agents** and **5 total API calls** per turn.
- **Resilient execution:** If any step fails, it is marked `failed` and the orchestrator continues with available handoff notes.
- **Customizable team slots:** Use the TUI Team & Model picker (`/models` or `/use`) or CLI commands (`/sub 1|2|3 <model|off>`, `/sub-effort 1|2|3 low|high|max`, `/team reset`, `/team on|off`). Any of the 12 Work models may fill a sub-agent slot except the active orchestrator's own model or a duplicate slot; setting all 3 slots to `Off` runs a single orchestrator call.
- **Live token & cost tracking:** Reports real `usage` tokens (`prompt_tokens`, `cached_tokens`, `completion_tokens`, `reasoning_tokens`), elapsed seconds, and USD cost when connected, or local estimates in offline mock mode.

---

## Build & Installation

### Prerequisites (Linux)

- Node.js + `pnpm`
- Rust toolchain (`rustc` & `cargo`)
- System libraries required by Tauri 2 / WebKitGTK (GTK3, WebKitGTK 4.1, libappindicator, openssl)
- `curl` and `secret-tool` (`libsecret-tools`) for SubQ API calls and system keyring storage

### 1. Desktop Application (`konsol-app`)

```sh
cd konsol-app
pnpm install --offline
pnpm build
cd src-tauri
CARGO_BUILD_JOBS=2 cargo build --release --offline
cd ..
bash packaging/install-user.sh
```

This installs the desktop binary and launcher entry into `~/.local/bin/savant-harness` and `~/.local/share/applications/`.

### 2. Terminal CLI & TUI (`cli` / `subq`)

```sh
cd cli
CARGO_BUILD_JOBS=2 cargo build --release --offline
cargo test --offline
install -Dm755 target/release/subq ~/.local/bin/subq
```

Run `subq` with no arguments to launch the full-screen TUI in a terminal (or line REPL when piped). See [cli/README.md](cli/README.md) for the full command reference.

---

## Connecting Your SubQ API Key

Savant-Harness stores your API key in the **Linux system keyring** (`service=savant-harness account=subq` via `secret-tool`) and never writes raw keys to plain config files, `localStorage`, process arguments, or logs.

- **Via CLI:**
  ```sh
  subq connect      # hidden prompt -> verifies GET /v1/models -> saves to keyring
  subq status       # shows connected state, masked key (e.g. sk-proj…xyz), and models
  subq disconnect   # removes the stored key from the keyring
  ```
  You can also connect interactively inside the TUI using `/connect`, or provide a session-only key via `SUBQ_API_KEY` (never written to the keyring).
- **Via Desktop App:**
  Open **Settings → Engine** (or the welcome prompt on first launch) and enter your SubQ API key.

When no API key is configured, both the desktop console and `subq` run locally in **mock mode** (`Engine not connected (mock)`) with zero network calls.

---

## Repository Layout

| Path | Description |
|---|---|
| `konsol-app/` | Desktop application (Svelte 5 frontend, Rust Tauri backend, and `harness-core`) |
| `cli/` | Standalone Rust CLI & full-screen TUI (`subq`), sharing `harness-core` and catalog definitions |
| `EN/` | English architecture, design, agent catalog, and specification documents |

---

## License

`<!-- TODO: Choose and add a LICENSE file (e.g. MIT or Apache-2.0) before publishing. -->`
License TBD — a `LICENSE` file has not yet been added to this repository.
