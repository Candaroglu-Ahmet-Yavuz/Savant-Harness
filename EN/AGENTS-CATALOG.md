> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

# Savant-Harness — Complete Agent Catalog (24 Profiles + 4 Core Bots + 1 Orchestrator)

**Author:** Savant-Harness · **Date:** December 19, 2026
**Single Source of Truth (Code):** `konsol-app/src/lib/agents-data.ts`
**Underlying Engine:** `subq-savant-1.4` (single real model · 4,000,000 decimal context window · 128,000 max output · `reasoning_effort: low | high | max`).
**Honesty Rule:** All 24 model names are harness profiles on `subq-savant-1.4`, not separately trained model weights (`ORTAK-BAGLAM.md:38`). Training status starts at `not started`, lessons start empty (`[]`), and scores display `not measured` (never fabricated `0`).

---

## 1. The 6.4-Only Orchestrator Invariant (Code-Enforced)

- **Rule:** **Only `6.4` models can orchestrate** (`canOrchestrate = true` strictly when `tier === "6.4"`).
- **Eligible Orchestrators (6 profiles):**
  - Work: `SUB-Q6.4-Robust`, `SUB-Q6.4-Zenith`, `SUB-Q6.4-Savant` (`SAVANT-HARNESS-MASTER.md:89-93`)
  - Chat: `SUB-Q6.4-Stark`, `SUB-Q6.4-Grand`, `SUB-Q6.4-Flash` (`SAVANT-HARNESS-MASTER.md:27-29`)
- **Locked Tiers (18 profiles):** All `6.3`, `6.2`, and `6.1` profiles have `canOrchestrate = false` and `orchestrationLockReason = "Only 6.4 models can orchestrate"`. In `agents-data.ts`, `assertCanOrchestrate()` rejects any non-6.4 selection and the UI locks them from orchestrator assignment.

---

## 2. Chat Model Profiles (12 Records · Exact `catalog.rs` Order)

Sources: `SAVANT-HARNESS-MASTER.md:13-38, 150-174`, `ORTAK-BAGLAM.md:64-71`, `EKIP/OPENCODE-2/PROFILLER.md:19-103`.

| # | `id` / `displayName` | `tier` | `discipline` | `contextBudget` | `character` | `persona` (internal) | `canOrchestrate` | `effortDefault` | `delegatesTo` |
|---:|---|---|---|---:|---|---|---|---|---|
| 1 | `SUB-Q6.4-Stark` | 6.4 | Reflectical | 4,000,000 | Stark | Robust* · Zenith · Savant | **true** | High | `SUB-Q6.4-Robust`, `SUB-Q6.4-Zenith`, `SUB-Q6.4-Savant` |
| 2 | `SUB-Q6.4-Grand` | 6.4 | Reflectical | 4,000,000 | Grand | Robust* · Zenith · Savant | **true** | Medium | `SUB-Q6.4-Robust`, `SUB-Q6.4-Zenith`, `SUB-Q6.4-Savant` |
| 3 | `SUB-Q6.4-Flash` | 6.4 | Reflectical | 4,000,000 | Flash | Robust* · Zenith · Savant | **true** | Light | *(none — single-call envelope)* |
| 4 | `SUB-Q6.3-Stark` | 6.3 | Synthetical | 3,000,000 | Stark | Vertex* · Zenith · Savant | false (locked) | High | `SUB-Q6.3-Vertex`, `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant` |
| 5 | `SUB-Q6.3-Grand` | 6.3 | Synthetical | 3,000,000 | Grand | Vertex* · Zenith · Savant | false (locked) | Medium | `SUB-Q6.3-Vertex`, `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant` |
| 6 | `SUB-Q6.3-Flash` | 6.3 | Synthetical | 3,000,000 | Flash | Vertex* · Zenith · Savant | false (locked) | Light | *(none — single-call envelope)* |
| 7 | `SUB-Q6.2-Stark` | 6.2 | Dialectical | 2,000,000 | Stark | Zenith* · Robust · Vertex | false (locked) | High | `SUB-Q6.2-Zenith`, `SUB-Q6.2-Robust`, `SUB-Q6.2-Vertex` |
| 8 | `SUB-Q6.2-Grand` | 6.2 | Dialectical | 2,000,000 | Grand | Zenith* · Robust · Vertex | false (locked) | Medium | `SUB-Q6.2-Zenith`, `SUB-Q6.2-Robust`, `SUB-Q6.2-Vertex` |
| 9 | `SUB-Q6.2-Flash` | 6.2 | Dialectical | 2,000,000 | Flash | Zenith* · Robust · Vertex | false (locked) | Light | *(none — single-call envelope)* |
| 10 | `SUB-Q6.1-Stark` | 6.1 | Analytical | 1,000,000 | Stark | Savant* · Robust · Vertex | false (locked) | High | `SUB-Q6.1-Savant`, `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex` |
| 11 | `SUB-Q6.1-Grand` | 6.1 | Analytical | 1,000,000 | Grand | Savant* · Robust · Vertex | false (locked) | Medium | `SUB-Q6.1-Savant`, `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex` |
| 12 | `SUB-Q6.1-Flash` | 6.1 | Analytical | 1,000,000 | Flash | Savant* · Robust · Vertex | false (locked) | Light | *(none — single-call envelope)* |

---

## 3. Work Model Profiles (12 Records · Exact `catalog.rs` Order)

Sources: `SAVANT-HARNESS-MASTER.md:48-112`, `SUB-Q-MIMARI.md:11-90`, `SUB-Q-YETKINLIKLER.md:40-100`, `SUB-Q-6.4-SAVANT-ORKESTRATOR.md:1-74`, `src-tauri/src/catalog.rs:11-64`.

| # | `id` / `displayName` | `tier` | `discipline` | `contextBudget` | `role` | `persona` | `canOrchestrate` | `effortDefault` | `delegatesTo` |
|---:|---|---|---|---:|---|---|---|---|---|
| 13 | `SUB-Q6.4-Robust` | 6.4 | Reflectical | 4,000,000 | admiral | Robust | **true** | High | `SUB-Q6.3-Vertex`, `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant`, `SUB-Q6.4-Zenith`, `SUB-Q6.4-Savant` |
| 14 | `SUB-Q6.4-Zenith` | 6.4 | Reflectical | 4,000,000 | persona | Zenith | **true** | High | `SUB-Q6.1-Savant`, `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex`, `SUB-Q6.4-Robust`, `SUB-Q6.4-Savant` |
| 15 | `SUB-Q6.4-Savant` | 6.4 | Reflectical | 4,000,000 | persona | Savant | **true** | High | `SUB-Q6.2-Zenith`, `SUB-Q6.2-Robust`, `SUB-Q6.2-Vertex`, `SUB-Q6.4-Robust`, `SUB-Q6.4-Zenith` |
| 16 | `SUB-Q6.3-Vertex` | 6.3 | Synthetical | 3,000,000 | admiral | Vertex | false (locked) | Medium | `SUB-Q6.3-Zenith`, `SUB-Q6.3-Savant` |
| 17 | `SUB-Q6.3-Zenith` | 6.3 | Synthetical | 3,000,000 | persona | Zenith | false (locked) | Medium | *(none — returns handoff)* |
| 18 | `SUB-Q6.3-Savant` | 6.3 | Synthetical | 3,000,000 | persona | Savant | false (locked) | Medium | *(none — returns handoff)* |
| 19 | `SUB-Q6.2-Zenith` | 6.2 | Dialectical | 2,000,000 | admiral | Zenith | false (locked) | Medium | `SUB-Q6.2-Vertex`, `SUB-Q6.2-Robust` |
| 20 | `SUB-Q6.2-Robust` | 6.2 | Dialectical | 2,000,000 | persona | Robust | false (locked) | Medium | *(none — returns handoff)* |
| 21 | `SUB-Q6.2-Vertex` | 6.2 | Dialectical | 2,000,000 | persona | Vertex | false (locked) | Medium | *(none — returns handoff)* |
| 22 | `SUB-Q6.1-Savant` | 6.1 | Analytical | 1,000,000 | admiral | Savant | false (locked) | Medium | `SUB-Q6.1-Robust`, `SUB-Q6.1-Vertex`, `SUB-Q6.2-Zenith` |
| 23 | `SUB-Q6.1-Robust` | 6.1 | Analytical | 1,000,000 | persona | Robust | false (locked) | Light | *(none — returns handoff)* |
| 24 | `SUB-Q6.1-Vertex` | 6.1 | Analytical | 1,000,000 | persona | Vertex | false (locked) | Light | *(none — returns handoff)* |

---

## 4. Four Core Bots + Agent Orchestrator (5 Records)

Sources: `SAVANT-HARNESS-MASTER.md:44-127`, `EN/AGENTS-DESIGN.md:§5`, `EKIP/GROK/ROUTER-ORKESTRATOR.md:§5`.

| # | `id` | `displayName` | `kind` | Flagship Tier | Other Matrix Appearances | `canOrchestrate` | `effortDefault` |
|---:|---|---|---|---|---|---|---|
| 25 | `bot-robust` | `Robust` | bot | `6.4 Reflectical` (4M) | `6.2` (Socratic/Prospective), `6.1` (Empirical); absent `6.3` | **true** | High |
| 26 | `bot-vertex` | `Vertex` | bot | `6.3 Synthetical` (3M) | `6.2` (Comparative/Causal), `6.1` (Reverse Eng.); absent `6.4` | false (locked) | Medium |
| 27 | `bot-zenith` | `Zenith` | bot | `6.2 Dialectical` (2M) | `6.4` Crisis (via `SUB-Q6.4-Zenith`), `6.3` (Integrative); absent `6.1` | false (at 6.2; `SUB-Q6.4-Zenith` is 6.4) | Medium |
| 28 | `bot-savant` | `Savant` | bot | `6.1 Analytical` (1M) | `6.4` Resource/Risk (via `SUB-Q6.4-Savant`), `6.3` (First-Principles); absent `6.2` | false (at 6.1; `SUB-Q6.4-Savant` is 6.4) | Medium |
| 29 | `orchestrator-core` | `Agent Orchestrator` | orchestrator | `6.4 Reflectical` (4M) | Harness controller enforcing 6.4-only orchestration and single ownership | **true** | High |

---

## 5. Delegation Graph & Handoff Evidence Rules

```text
Agent Orchestrator (6.4-only guard)
 ├── SUB-Q6.4-Robust (Chaotic Systems)  ──▶ SUB-Q6.3-Vertex* · SUB-Q6.3-Zenith · SUB-Q6.3-Savant
 │                                      └── peer handoff ↔ SUB-Q6.4-Zenith / SUB-Q6.4-Savant
 ├── SUB-Q6.4-Savant (Resource & Risk)  ──▶ SUB-Q6.2-Vertex → SUB-Q6.2-Robust → SUB-Q6.2-Zenith*
 │                                      └── peer handoff ↔ SUB-Q6.4-Robust / SUB-Q6.4-Zenith
 └── SUB-Q6.4-Zenith (Crisis)           ──▶ SUB-Q6.1-Savant* · SUB-Q6.1-Robust · SUB-Q6.1-Vertex
                                        └── peer handoff ↔ SUB-Q6.4-Robust / SUB-Q6.4-Savant

Research-to-Decision Boundary:
 SUB-Q6.1-Savant* (no final decisions)  ──▶ SUB-Q6.2-Zenith* (when a decision is requested)
```

**Mandatory Handoff Contract (`SAVANT-HARNESS-MASTER.md:128-133`):** Every delegation must carry all 7 fields:
`source` · `target` · `problem` · `evidence` · `alternatives` · `uncertainties` · `requested_action`.

**Items Marked `not specified`:**
- `character` on Work persona profiles and core bots (`not specified` — Stark/Grand/Flash are Chat character profiles; Work selects personas directly, `ORTAK-BAGLAM.md:64-79`).
- Snap-1.1 / 1.2 / 1.3 endpoints and live fine-tuning API (`not specified` / unknown, `ORTAK-BAGLAM.md:36`).
