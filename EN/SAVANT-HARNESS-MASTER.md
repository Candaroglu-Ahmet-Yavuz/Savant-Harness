> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

# Savant-Harness Project — Master Architecture Specification

**Scope:** **CODE and CLI** only.
**Core Brain (Subconscious):** `SubQ Savant 1.4` (`Savant-AI`, 4M context)
**Frontal Lobes (Forebrain):** 4 thinking disciplines · 4 flagship models + 8 supporting specialists = **12 base AI models (internal personas)** · 3 working profiles (`Stark`, `Grand`, `Flash`) × 4 layers = **12 reasoning models** · 3 dynamic orchestrators.

---

## 1. Working Characters, Reasoning Effort, and the 12-Model Table

Working character (thinking style) and **Reasoning Effort** (reasoning budget/intensity) are managed independently:

| Character | Function | Reasoning Effort Options |
|---|---|---|
| `Stark` (Max) | Strategic orchestration | `Light` / `Medium` / `High` |
| `Grand` (High) | Systematic reasoning | `Light` / `Medium` / `High` |
| `Flash` (Low) | Speed-focused execution | `Light` / `Medium` / `High` |

- **Light:** Fast, low reasoning budget
- **Medium:** Balanced reasoning budget
- **High:** Intensive, comprehensive reasoning budget

This yields **12 reasoning models × 3 effort levels = 36 working configurations** (not 36 separate AI models). Example active configuration: `SUB-Q6.4-Stark` · `Effort: High`.

| # | Model | Tier | Context | System Layer | Internal Personas (Flagship`*` + 2 Specialists) |
|---|---|---|---|---|---|
| 1 | `SUB-Q6.4-Stark` | Max | 4M | Chaotic System (`Reflectical`) | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 2 | `SUB-Q6.4-Grand` | High | 4M | Chaotic System (`Reflectical`) | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 3 | `SUB-Q6.4-Flash` | Low | 4M | Chaotic System (`Reflectical`) | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 4 | `SUB-Q6.3-Stark` | Max | 3M | Complex System (`Synthetical`) | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 5 | `SUB-Q6.3-Grand` | High | 3M | Complex System (`Synthetical`) | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 6 | `SUB-Q6.3-Flash` | Low | 3M | Complex System (`Synthetical`) | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 7 | `SUB-Q6.2-Stark` | Max | 2M | Complicated System (`Dialectical`) | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 8 | `SUB-Q6.2-Grand` | High | 2M | Complicated System (`Dialectical`) | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 9 | `SUB-Q6.2-Flash` | Low | 2M | Complicated System (`Dialectical`) | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 10 | `SUB-Q6.1-Stark` | Max | 1M | Clear System (`Analytical`) | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |
| 11 | `SUB-Q6.1-Grand` | High | 1M | Clear System (`Analytical`) | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |
| 12 | `SUB-Q6.1-Flash` | Low | 1M | Clear System (`Analytical`) | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |

**Special Thinking Protocols (for the 12 Base Models):** `Light`, `Might`, `Tight`, `Sight`, `Fight`, `Right`.

---

## 2. 4×3 Core Model Matrix and Intentional Exclusion Rules

Each name appears in the matrix exactly **3 times**: **1 time as flagship**, **2 times as supporting specialist**.

| Generation | Discipline | Context | Flagship (`*`) | Specialist I | Specialist II | Intentionally Absent | Rationale |
|---|---|---|---|---|---|---|---|
| **6.4** | Reflectical | 4M | `Robust` | `Zenith` | `Savant` | `Vertex` | Requires chaotic state, crisis, and resource management rather than defined synthesis. |
| **6.3** | Synthetical | 3M | `Vertex` | `Zenith` | `Savant` | `Robust` | Process is defined; focus is complex-system alignment and synthesis. |
| **6.2** | Dialectical | 2M | `Zenith` | `Robust` | `Vertex` | `Savant` | Research is complete; work has moved to comparison and decision-making. |
| **6.1** | Analytical | 1M | `Savant` | `Robust` | `Vertex` | `Zenith` | Open discovery/research phase; no final decision is made yet. |

---

## 3. Triple Identity of the 12 Base Models (Thinking Capability · Functional Responsibility · System Role)

### SUB-Q6.1 — Analytical Intelligence (Clear System · 1M)
| Model | Thinking Capability | Functional Responsibility | System Role |
|---|---|---|---|
| `SUB-Q6.1-Savant*` | Analytical & Exploratory Reasoning | Deep research; uncovering possible causes, hypotheses, and evidence. | Flagship / Research Lead |
| `SUB-Q6.1-Robust` | Semantic, Hypothetical & Empirical Reasoning | Examining meaning and context; questioning hidden assumptions and unexpected possibilities. | Supporting Specialist |
| `SUB-Q6.1-Vertex` | Reverse Engineering & Systemic Exploration | Inspecting technical structures, dependencies, and initial failure/risk points. | Supporting Specialist |

*Boundary:* Does not make final decisions. Produces a structured research report (evidence, hypotheses, uncertainties) and hands off to `6.2` when a decision is required.

### SUB-Q6.2 — Dialectical Intelligence (Complicated System · 2M)
| Model | Thinking Capability | Functional Responsibility | System Role |
|---|---|---|---|
| `SUB-Q6.2-Zenith*` | Dialectical & Decision Reasoning | Evaluates competing options and forms a justified decision. | Flagship / Decision Architect |
| `SUB-Q6.2-Robust` | Socratic & Prospective Reasoning | Questions post-decision risks, sustainability, and failure scenarios. | Supporting Specialist |
| `SUB-Q6.2-Vertex` | Comparative & Causal Reasoning | Compares cost, pricing, competition, and causal system impacts. | Supporting Specialist |

*Flow:* `Vertex` compares → `Robust` questions forward-looking risks → `Zenith` forms the justified decision.

### SUB-Q6.3 — Synthetical Intelligence (Complex System · 3M)
| Model | Thinking Capability | Functional Responsibility | System Role |
|---|---|---|---|
| `SUB-Q6.3-Vertex*` | Complex Systems & Synthetical Reasoning | Synthesizes inter-system relationships, alignment, conflicts, and uncertain outcomes. | Flagship / Synthesis Coordinator |
| `SUB-Q6.3-Zenith` | Integrative & Decision Reasoning | Forms integration and viable option decisions from synthesized findings (without ignoring uncertainty). | Supporting Specialist |
| `SUB-Q6.3-Savant` | First-Principles & Alternative Solution Reasoning | Breaks problems down to first principles; researches alternative solution paths and missing evidence. | Supporting Specialist |

*Boundary:* `6.3 Vertex` does not manage execution itself; it is responsible for synthesis, alignment analysis, and decision preparation.

### SUB-Q6.4 — Reflectical Intelligence (Chaotic System · 4M)
| Model | Thinking Capability | Management Responsibility | System Role |
|---|---|---|---|
| `SUB-Q6.4-Robust*` | Reflectical, Meta-Reasoning & Chaotic Systems Reasoning | **Chaotic Systems Management:** Coordinates multi-variable, interdependent, and spiraling processes. | Dynamic Orchestrator |
| `SUB-Q6.4-Zenith` | Pragmatic & Crisis Reasoning | **Crisis Management:** Manages urgent response options, priorities, and recovery decisions. | Dynamic Orchestrator |
| `SUB-Q6.4-Savant` | Interdisciplinary & Evidence-Based Reasoning | **Resource, Risk & Evidence Management:** Directs teams by auditing resources, constraints, risks, and decision grounds. | Dynamic Orchestrator |

*Principle:* The orchestrator is chosen by the problem's management need, not by version hierarchy. The three leaders may hand off tasks to one another when needed.

---

## 4. 3×4 Dynamic Orchestrator Matrix

| Orchestrator (6.4) | Management Domain | Default Subagent 1 | Default Subagent 2 | Default Subagent 3 |
|---|---|---|---|---|
| `SUB-Q6.4-Robust` | Chaotic Systems Management | `SUB-Q6.3-Vertex` | `SUB-Q6.3-Zenith` | `SUB-Q6.3-Savant` |
| `SUB-Q6.4-Savant` | Resource, Risk & Evidence Management | `SUB-Q6.2-Zenith` | `SUB-Q6.2-Robust` | `SUB-Q6.2-Vertex` |
| `SUB-Q6.4-Zenith` | Crisis Management | `SUB-Q6.1-Savant` | `SUB-Q6.1-Robust` | `SUB-Q6.1-Vertex` |

**`6.4 Savant` Evidence-Driven Decision Loop:**
1. Surface the problem, resources, and gaps (`6.4 Savant`)
2. Compare impacts, costs, and risks (`6.2 Vertex`)
3. Question uncertainties and future risks (`6.2 Robust`)
4. Form a justified solution decision (`6.2 Zenith`)
5. Audit evidence and resource sufficiency (`6.4 Savant`)
6. Hand off management responsibility to `6.4 Robust` or `6.4 Zenith` when required.

---

## 5. Harness Software Layers (CODE / CLI / Terminal-Bench)

Rather than adding new models (`6.5` / `6.6`), verification and optimization operate as an **infrastructure layer**:

| Layer | Responsibility |
|---|---|
| **Task Router** | Classifies incoming tasks; automatically selects the right discipline (`6.1–6.4`), profile (`Stark/Grand/Flash`), and orchestrator. |
| **Agent Orchestrator** | Invokes the flagship and required subagents; enforces single ownership and time/cost/handoff limits (no unnecessary model calls). |
| **Shared State** | Stores file findings, errors, decisions, KPI/OKR targets, and test results. |
| **Terminal Executor** | Runs approved commands and code changes in an isolated environment (a controlled tool layer, not a separate AI model). |
| **Verification Engine** | Verifies whether the solution succeeds using real terminal outputs and independent tests. |
| **Optimization Engine** | Improves routing rules through feedback based on KPI, OKR, and benchmark results. |

### Inter-Agent Handoff Contract (Agent Handoff)
Every handoff carries these mandatory fields:
- `source` (Source model) · `target` (Target model)
- `problem` (Identified problem) · `evidence` (Evidence, logs, test outputs)
- `alternatives` (Evaluated options, filtered by evidence strength)
- `uncertainties` (Missing information and uncertainties) · `requested_action` (Requested action)

### Core Architectural Rules
1. **Model identity:** Thinking capability + functional responsibility + authority boundary.
2. **Separation of concerns:** Research (`6.1`) ≠ Decision (`6.2`) ≠ Synthesis (`6.3`) ≠ Orchestration (`6.4`) ≠ Execution (`Terminal Executor`).
3. **No unnecessary calls:** Subagents are invoked only when needed.
4. **Evidence requirement:** Without sufficient evidence, a model does not fabricate; it requests missing data from the relevant specialist.
5. **Independent verification:** A model claiming "it works" is not enough; real terminal and test output are authoritative.
6. **User surface:** Chat/CLI users select `Stark / Grand / Flash` (3 profiles) or `6.1–6.4` (4 disciplines); advanced CODE/CLI users can access the 12 base models directly.

---

## 6. SUB-Q — 12 Reasoning Systems and Character Profiles

**Architecture:** 12 `SUB-Q` base AI models → 12 `SUB-Q` reasoning systems.
`Stark`, `Grand`, and `Flash` are not separate base models; they are distinct orchestration profiles running on top of the base models.

### STARK — Strategic Reasoning
1. `SUB-Q6.4-Stark` — **Reflectical:** Strategy and multi-agent orchestration.
2. `SUB-Q6.3-Stark` — **Synthetical:** Strategic synthesis and foresight.
3. `SUB-Q6.2-Stark` — **Dialectical:** Critical decisions and risk management.
4. `SUB-Q6.1-Stark` — **Analytical:** Deep research and multi-hypothesis analysis.

### GRAND — Systematic Reasoning
5. `SUB-Q6.4-Grand` — **Reflectical:** Systematic strategy and self-auditing.
6. `SUB-Q6.3-Grand` — **Synthetical:** Detailed modeling and scenario analysis.
7. `SUB-Q6.2-Grand` — **Dialectical:** Comparison and contradiction resolution.
8. `SUB-Q6.1-Grand` — **Analytical:** Evidence-based systematic research.

### FLASH — Rapid Reasoning
9. `SUB-Q6.4-Flash` — **Reflectical:** Rapid strategic assessment.
10. `SUB-Q6.3-Flash` — **Synthetical:** Rapid data synthesis and trend analysis.
11. `SUB-Q6.2-Flash` — **Dialectical:** Rapid decision support.
12. `SUB-Q6.1-Flash` — **Analytical:** Rapid research and information extraction.

### Model Character Comparison

| Stark | Grand | Flash |
|---|---|---|
| Strategic | Systematic | Fast |
| Multi-stage tasks | Detailed analysis | Everyday tasks |
| Multi-agent coordination | Structured reasoning | Low-latency target |
