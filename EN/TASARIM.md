> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

# Savant-Harness — Application Design (M1: Empty Console)

Author: Savant-Harness · December 18, 2026 · Implementation follows this specification. Nothing outside this document is added; if a gap or contradiction is spotted, ask the project owner before writing code.

**Sources:** The user's planning documents: `SAVANT-HARNESS-MASTER.md` (master specification), `SAVANT-HARNESS.md`, `SUB-Q-MIMARI.md`, `SUB-Q-YETKINLIKLER.md`, `SUB-Q-DUSUNME-YETILERI.md`, `SUB-Q-6.4-SAVANT-ORKESTRATOR.md`. Also `ORTAK-BAGLAM.md`, `EKIP/NEON/ARAYUZ-TASARIMI.md` (color and layout), and team/Savant notes (`KAPTAN/OKUMA-NOTLARI.md`).

**No other application or CLI is used as a template or copied.** This application derives solely from Savant-Harness's own plan.

---

## 1. What the Product Is

- Savant-Harness is a personal **desktop console application** for SubQ Savant 1.4 and the **harness** behind it.
- **Consciousness = AI agents** (future phase). **Subconscious = SubQ Savant 1.4.** The harness is a **teacher**: agents will later be trained inside it.
- **M1 is an empty console only:** No API key, no model calls, no network. Personas and agents appear **by name only**, with no behavior or content.
- App first (this document). The CLI comes after the app is complete.

## 2. Window and Layout (User Decision, Dec 18)

Window size 1366×768, title "Savant-Harness".

```text
+--------------------------------------------------------------------------------------------+
| Savant-Harness                       [ Chat | Work ]                 [Light|Night] [Settings]| 40px
+---------------------+------------------------------------------------+---------------------+
| [+ New chat]        |                                                | HARNESS             |
| Search              |        Conversation / task stream              | (6 layers, empty)   |
| PROJECTS            |                                                |                     |
|  ▸ Project A        |                                                | Handoff card (empty)|
| CHATS               |  +------------------------------------------+  | Context meter       |
|  · Today ...        |  | Type a message...                        |  |                     |
|  · Yesterday ...    |  | [SUB-Q6.4-Stark ▾] [Effort: Medium ▾] ⏎  |  |                     |
|                     |  +------------------------------------------+  |                     |
+---------------------+------------------------------------------------+---------------------+
```

- **Chat | Work switch sits centered at the top** as a two-part toggle.
- **Model selection lives inside the composer.** The bottom row of the composer has a model button (selected name + `▾`). Clicking it opens a popover list above the composer:
  - The list displays 12 models for the active area grouped into 4 disciplines (§3).
  - Includes inline search (`Ctrl+K`).
  - The Effort selector sits on the same row next to the model button (§4).
- **Left sidebar (260 px): chat history and projects.**
  - "+ New chat" button and search box.
  - "Projects" section: empty in M1, displays "No projects".
  - "Chats" section: sessions from the current run, ordered by date.
  - Collapsible.
- **Right panel (370 px):** Harness panel (§5), collapsible.
- **Fluid center area:** Conversation stream above, composer below.

## 3. Two Areas and Two Model Lists

**User decision (Dec 18, binding):** Only **model names** are shown in the frontend UI. Discipline names (Analytical, Dialectical, Synthetical, Reflectical), roles, characters, flagship tags, budgets (1M–4M), effort API mappings, and explanatory notes remain in the **backend** (Rust `list_profiles` data) and are not displayed on the frontend. The tables below describe the backend data.

The top-center two-part toggle switches between **Chat** and **Work**. Changing the area switches the model list inside the composer. The selected model is remembered separately per area.

**Chat list (12):** 4 discipline groups × Stark / Grand / Flash.

| Group | Names | Budget Label |
|---|---|---|
| 6.4 Reflectical · Chaotic System | SUB-Q6.4-Stark, SUB-Q6.4-Grand, SUB-Q6.4-Flash | 4M |
| 6.3 Synthetical · Complex System | SUB-Q6.3-Stark, SUB-Q6.3-Grand, SUB-Q6.3-Flash | 3M |
| 6.2 Dialectical · Complicated System | SUB-Q6.2-Stark, SUB-Q6.2-Grand, SUB-Q6.2-Flash | 2M |
| 6.1 Analytical · Clear System | SUB-Q6.1-Stark, SUB-Q6.1-Grand, SUB-Q6.1-Flash | 1M |

Row subtitle metadata: Stark = Strategic, Grand = Systematic, Flash = Fast.

**Work list (12):** 4 discipline groups × 3 personas (MASTER §2). Order within each group: flagship first, followed by two specialists.

| Group | Flagship | Specialist I | Specialist II |
|---|---|---|---|
| 6.4 Reflectical 4M | SUB-Q6.4-Robust | SUB-Q6.4-Zenith | SUB-Q6.4-Savant |
| 6.3 Synthetical 3M | SUB-Q6.3-Vertex | SUB-Q6.3-Zenith | SUB-Q6.3-Savant |
| 6.2 Dialectical 2M | SUB-Q6.2-Zenith | SUB-Q6.2-Robust | SUB-Q6.2-Vertex |
| 6.1 Analytical 1M | SUB-Q6.1-Savant | SUB-Q6.1-Robust | SUB-Q6.1-Vertex |

Row subtitle metadata (MASTER §3): Flagship / Research Lead, Flagship / Decision Architect, Flagship / Synthesis Coordinator, Dynamic Orchestrator, Supporting Specialist.

**Honesty rules (joint warning from both Savants):**
- All 24 names are profiles on a single engine: `subq-savant-1.4`.
- 1M/2M/3M/4M labels represent working budgets; the real context window is always 4M.

## 4. Effort Selector

- Three buttons: **Light / Medium / High** (MASTER §1). Default: Medium.
- Draft API mapping: Light → `low`, Medium → `high`, High → `max`.
- Selection is live:
  - Recorded on every sent message.
  - Persisted per area.

## 5. Harness Panel (Right)

In M1 all slots remain empty. No fake work is fabricated; the Savants' rule that "traces only show real events" applies.

1. **Six layers** (MASTER §5), each one row, status "empty":
   - Task Router
   - Agent Orchestrator
   - Shared State
   - Terminal Executor
   - Verification Engine
   - Optimization Engine

   Clicking a row expands its single-sentence responsibility from MASTER.
2. **Handoff card:** Empty with seven field labels: `source`, `target`, `problem`, `evidence`, `alternatives`, `uncertainties`, `requested_action`. Each value is "—".
3. **Context meter:**
   - Usage displays "not measured"; never displays 0 as a fake measurement.
   - Displays the selected model's working budget (1M–4M) and output cap (128K).
4. **Snap decision models:** Single line: "Snap-1.1 / 1.2 / 1.3 · not configured (endpoint unknown)". Not selectable.

## 6. Center Workspace

**Chat:**
- Submitting a message appends the user message followed by a local mock reply: `"Engine not connected (mock). Selection: <model> · Effort: <effort>"`.
- Chat does not write files or execute commands.

**Work:**
- Project folder slot, approval queue, verification result, and agent slots (reserved for M2+).
- Submitting a task returns a mock reply; nothing is executed.

## 7. Theme (User Decision, Dec 18)

- Exactly two themes: **Night** (black/gray) and **Light** (white/gray). **No color tint; no blue or other hue tint is used.**
- Accent color is the text color: light gray/white in Night, black in Light. Disciplines are distinguished by their `6.x` code, not by color.
- Muted green (pass), yellow (warning), and red (error) are used strictly for status indicators.
- Theme tokens live at the top of `konsol-app/src/app.css`. The chosen theme is persisted.
- Minimalist UI: no ornament, clutter, or visual noise.

## 8. Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+1` / `Ctrl+2` | Switch Chat / Work |
| `Ctrl+K` | Open model selector with search focus |
| `Ctrl+Shift+L` | Toggle theme |
| `Enter` | Send (`Shift+Enter` for newline) |
| `Esc` | Close active popover or dialog; no other side effect |

## 9. Technical Architecture

- **Stack:** Tauri v2 (Rust) + Svelte 5 (runes) + TypeScript + Vite.
- **Project root:** `~/Desktop/Savant-Harness/konsol-app/`.
- **Rust side:**
  - `src-tauri/`: window and Tauri commands.
  - **`harness-core`:** Separate library crate containing empty stub modules for the six layers: `router`, `orchestrator`, `state`, `executor`, `verify`, `optimize`. Modules hold only types and "unimplemented" states.
  - The harness stays decoupled from the UI.
- **Contract:** `shared/contract.ts` ↔ Rust `serde` types. M1 commands:
  - `app_info` → name, version, engine name, `"not connected"`.
  - `list_profiles(area)` → the 24 names, group, budget, role/character. **Rust is the single source of truth for the list;** the frontend never duplicates it.
  - `send_mock(area, model, effort, text)` → mock reply.
- **Security:**
  - CSP `default-src 'self'`.
  - Zero outbound network requests, zero `fetch`.
  - No API key storage in M1.
- **Persistence:** Theme and per-area selections are saved locally. Message history stays in memory in M1; persistence is a user decision.
- **Installation:** User-space only:
  - `~/.local/bin/savant-harness`
  - `~/.local/share/applications/savant-harness.desktop`
  - Application icon

  No `sudo` is used.

## 10. Acceptance Criteria (for M1 Completion)

1. The app launches from the desktop menu as "Savant-Harness".
2. No overflow at 1366×768. Both themes work and persist across restarts.
3. Chat and Work model lists switch cleanly. **24/24 names** match the tables in this document verbatim.
4. Effort selection appears in message records and mock replies.
5. The harness panel displays the layers/telemetry without fabricating fake work.
6. Zero network requests.
7. Idle RAM is measured and reported.

## 11. Out of Scope for M1

- Live SubQ connection, API key management, Snap integration.
- Router decisions, persona chains, approval and execution, verification, persistent memory.
- Persona, agent, or teacher content.
- These follow in M2+ after the user approves the proposal list (`KAPTAN/ONERI-LISTESI.md`).
