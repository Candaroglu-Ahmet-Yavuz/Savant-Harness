> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

I am updating the SUB-Q architecture based on all the refinements from our recent discussions. I will not keep earlier definitions unchanged; instead, I am resolving contradictions by clearly separating thinking capabilities, functional tasks, and management responsibilities.

The cleanest structure we have reached rests on 4 thinking disciplines, 12 base AI models, and 3 top-level orchestrators.

### SUB-Q — Updated AI Model Architecture

Version 6.1–6.4 · 4 flagship models · 8 supporting specialists

### 1. Core Model Matrix

| Generation | Flagship Model | Specialist I | Specialist II |
| --- | --- | --- | --- |
| 6.4 Reflectical | Robust | Zenith | Savant |
| 6.3 Synthetical | Vertex | Zenith | Savant |
| 6.2 Dialectical | Zenith | Robust | Vertex |
| 6.1 Analytical | Savant | Robust | Vertex |

Key property of the matrix: each name appears three times—once as a flagship in one generation, and twice as a supporting specialist in two others. The same name carries different responsibilities in different generations.

### 2. Updated Thinking Capabilities of the Models

### SUB-Q6.1 — Analytical Intelligence

Clear system · Information & evidence research · Possibility discovery

| Model | Thinking Capability | Actual Role |
| --- | --- | --- |
| SUB-Q6.1-Savant | Analytical & Exploratory Reasoning | Deep research; uncovering possible causes, hypotheses, and evidence. |
| SUB-Q6.1-Robust | Semantic & Empirical Reasoning | Examining meaning and context, evaluating observations, and questioning hidden assumptions. |
| SUB-Q6.1-Vertex | Reverse Engineering & Systemic Reasoning | Inspecting how technical structures work, their dependencies, and potential failure points. |

Flagship: Savant. Can coordinate research tasks across Robust and Vertex.

This team is not designed to pick the final solution. It produces a research report, hypotheses, evidence, and uncertainties, and hands off to 6.2 when a decision is required.

### SUB-Q6.2 — Dialectical Intelligence

Comparison · Decision-making · Outcome & future risk evaluation

| Model | Thinking Capability | Actual Role |
| --- | --- | --- |
| SUB-Q6.2-Zenith | Dialectical & Decision Reasoning | Evaluates competing options and forms a justified decision. |
| SUB-Q6.2-Robust | Socratic & Prospective Reasoning | Questions future issues, sustainability, and failure scenarios that a choice might cause. |
| SUB-Q6.2-Vertex | Comparative & Causal Reasoning | Compares the cost, pricing, competitive, and systemic impacts of decisions. |

Flagship: Zenith. Forms the decision after Vertex's comparisons and Robust's forward-looking questioning.

Important refinement here: Robust does not merely ask alternative questions; it also evaluates whether the decision will hold up in the future.

### SUB-Q6.3 — Synthetical Intelligence

Complex systems · Synthesis · Alignment · Integration options

| Model | Thinking Capability | Actual Role |
| --- | --- | --- |
| SUB-Q6.3-Vertex | Complex Systems & Synthetical Reasoning | Synthesizes inter-system relationships, alignment, misalignment, and uncertain outcomes. |
| SUB-Q6.3-Zenith | Integrative Decision Reasoning | Forms justified decisions for viable options within a complex system. |
| SUB-Q6.3-Savant | First-Principles & Alternative Reasoning | Breaks problems down to first principles; researches alternative solution paths and missing evidence. |

Flagship: Vertex. Leads the synthesis effort and invokes supporting subagents as needed.

For example, when Company X acquires Company Y, Vertex synthesizes the fit between the two companies, Savant researches alternative integration paths, and Zenith determines the most suitable option.

Vertex does not manage execution itself. Synthesis and decision preparation are this family's responsibility.

### SUB-Q6.4 — Reflectical Intelligence

Top-level orchestration · Chaotic systems · Resources & risk · Crisis

| Model | Thinking Capability | Management Responsibility |
| --- | --- | --- |
| SUB-Q6.4-Robust | Meta-Reasoning & Chaotic Systems Reasoning | Chaotic Systems Management: Coordinates interdependent, hard-to-control processes and teams. |
| SUB-Q6.4-Zenith | Pragmatic & Crisis Reasoning | Crisis Management: Manages urgent intervention options and recovery decisions. |
| SUB-Q6.4-Savant | Interdisciplinary & Evidence-Based Reasoning | Resource & Risk Management: Audits available resources, potential causes, risks, and solution grounds. |

At this tier there is no single fixed manager. Robust, Zenith, and Savant can each serve as top-level orchestrator depending on the task.

### 3. 3×4 Orchestrator Matrix

| Orchestrator | Subagent 1 | Subagent 2 | Subagent 3 |
| --- | --- | --- | --- |
| 6.4 Robust | 6.3 Vertex | 6.3 Zenith | 6.3 Savant |
| 6.4 Savant | 6.2 Zenith | 6.2 Robust | 6.2 Vertex |
| 6.4 Zenith | 6.1 Savant | 6.1 Robust | 6.1 Vertex |

This layout covers all 12 unique SUB-Q models. However, not all three subagents need to run on every task.

Moreover, 6.4 Robust can delegate a separate management task to 6.4 Savant or 6.4 Zenith if a different management need emerges. The same authority applies to the other orchestrators within their task boundaries.

### 4. Example: When Savant Takes the Lead

LEAD ORCHESTRATOR

### SUB-Q6.4-Savant

Resource & Risk Management

Specialist tasks

Vertex · Robust · Zenith

### SUB-Q6.2-Zenith

Decision evaluation: Uses evidence and comparisons to form a justified decision.

Savant — Evidence and resource check

Is the solution feasible with available resources? Is there missing information or unacceptable risk?

Savant's management advantage is that rather than rushing a decision, it works to make the options and evidence behind the decision complete. Zenith remains the decision specialist, while Robust probes forward-looking hazards.

### 5. Legacy Definitions to Replace

| Previous phrasing | Updated approach |
| --- | --- |
| 6.3 Zenith — Deterministic Modeling | Integrative Decision Reasoning that does not ignore uncertainty |
| 6.4 Savant — Only interdisciplinary auditing | Orchestrator responsible for resource, risk, and evidence management |
| 6.4 Zenith — General risk and crisis management | Crisis management; Savant is the primary owner of resources and risk |
| 6.3 Vertex — Executes tasks | Synthesizes complex systems; does not directly manage execution |
| 6.1 Savant — Solves the problem | Researches possible causes and hands off to 6.2 for decisions |
| 6.2 Robust — Only Socratic questioning | Also examines future consequences and sustainability of decisions |

I did not discard the original thinking methods such as First-Principles, Socratic, Empirical, Causal, and Reverse Engineering. I combined them with the updated functional responsibilities.

### 6. Final System Rules

* Model identity: Thinking method + functional responsibility + authority boundary.
* Task selection: The nature of the work determines which discipline is used.
* Subagents: Invoked only when needed; no unnecessary model runs.
* Decisions: Kept separate from analysis; no firm decision is formed without sufficient evidence.
* Execution: Forming a decision and actually running code or operations are separate phases.
* Verification: Performed through tests, real project data, and KPI/OKR results.

My final assessment: rather than adding 6.5 or 6.6, it is better to sharpen the distinct capabilities of these 12 models.

One technical reality also matters: there are not yet separately trained models or verified benchmark results behind these names. Accordingly, this is a detailed target architecture and model capability specification, not a claim of an already-running system.

Our most important architectural principle: being at a higher tier does not mean a model does every job itself. The system determines each model's task, what evidence it works with, and who it hands off to.
