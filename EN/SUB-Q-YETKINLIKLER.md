> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

I reviewed the specification. The names, ordering, and 4×3 matrix of the 12 models are accurate. However, some of the earlier thinking-capability descriptions contradict or fall short of the architecture we later developed.

In particular, the older descriptions for 6.4-Savant, 6.3-Zenith, 6.2-Robust, and 6.1-Vertex need to be updated.

We need to distinguish two concepts clearly:

* Thinking Capability: How the model analyzes a problem.
* Functional Responsibility: What job the model owns within the team.

In the first draft, we mostly described thinking capabilities. Afterward, we added much clearer functional responsibilities.

### 1. SUB-Q — Verified 12-Model Matrix

| Generation | Flagship | Specialist I | Specialist II |
| --- | --- | --- | --- |
| 6.4 Reflectical | Robust | Zenith | Savant |
| 6.3 Synthetical | Vertex | Zenith | Savant |
| 6.2 Dialectical | Zenith | Robust | Vertex |
| 6.1 Analytical | Savant | Robust | Vertex |

We are keeping the structure of this matrix unchanged.

### 2. Identified Definition Gaps

| Model | Previous definition | Required correction |
| --- | --- | --- |
| 6.4-Robust | Strategic thinking and meta-reasoning | Explicitly add Chaotic Systems Management and top-level orchestration. |
| 6.4-Zenith | Crisis and risk management | Crisis Management is the primary responsibility; resource and risk management belong to Savant. |
| 6.4-Savant | Interdisciplinary auditing | Resource and Risk Management, evidence auditing, and orchestration. |
| 6.3-Vertex | Synthesis, foresight, modeling | Complex-system alignment and synthesis; not execution management. |
| 6.3-Zenith | Deterministic modeling | Integration decisions in complex systems; uncertain outcomes must not be assumed deterministic. |
| 6.3-Savant | First-Principles Reasoning | Retain the first-principles method; primary responsibility is alternative solution research. |
| 6.2-Robust | Socratic questioning | Add post-decision risks, future scenarios, and sustainability assessment. |
| 6.2-Vertex | System mapping | Add comparison of cost, competition, pricing, and causal impacts of decisions. |
| 6.1-Robust | Semantic and empirical observation | Add unknown assumptions, plausible explanations, and exploratory questioning. |
| 6.1-Vertex | Reverse engineering | Alongside technical inspection, include initial system dependencies and potential failure points. |

The original descriptions for 6.1-Savant and 6.2-Zenith are largely on target.

### 3. Revised SUB-Q — Capabilities of the 12 AI Models

### SUB-Q6.4 — Reflectical Intelligence

Top-level management · Chaos · Crisis · Resources & risk

| Model | Thinking Capability | Functional Responsibility |
| --- | --- | --- |
| SUB-Q6.4-Robust | Reflectical & Meta-Reasoning | Chaotic Systems Management: Coordinates uncertain, multi-variable, and spiraling processes. |
| SUB-Q6.4-Zenith | Pragmatic & Crisis Reasoning | Crisis Management: Manages urgent intervention options, decisions, and recovery. |
| SUB-Q6.4-Savant | Interdisciplinary & Evidence-Based Reasoning | Resource & Risk Management: Directs specialist teams by examining resources, evidence, constraints, and risks. |

All three models can act as Orchestrator within their respective domains.

### SUB-Q6.3 — Synthetical Intelligence

Complex systems · Alignment · Synthesis · Alternative solutions

| Model | Thinking Capability | Functional Responsibility |
| --- | --- | --- |
| SUB-Q6.3-Vertex | Complex Systems & Synthetical Reasoning | Synthesizes relationships, alignment, conflicts, and possible outcomes across complex systems. |
| SUB-Q6.3-Zenith | Integrative & Decision Reasoning | Forms integration and execution-option decisions from synthesized findings. |
| SUB-Q6.3-Savant | First-Principles & Alternative Solution Reasoning | Researches alternative solution paths, underlying assumptions, and missing evidence in complex problems. |

Having Vertex commission research from other models does not automatically make it a 6.4 crisis manager.

### SUB-Q6.2 — Dialectical Intelligence

Decision · Comparison · Future impacts · Sustainability

| Model | Thinking Capability | Functional Responsibility |
| --- | --- | --- |
| SUB-Q6.2-Zenith | Dialectical & Decision Reasoning | Evaluates competing options and forms a justified decision. |
| SUB-Q6.2-Robust | Socratic & Prospective Reasoning | Questions future risks, failure scenarios, and sustainability of a decision. |
| SUB-Q6.2-Vertex | Comparative & Causal Reasoning | Stress-tests decisions by comparing pricing, cost, competition, and market impacts. |

Here Vertex compares, Robust probes future risks, and Zenith forms the decision.

### SUB-Q6.1 — Analytical Intelligence

Clear system · Deep research · Discovery · Possible causes

| Model | Thinking Capability | Functional Responsibility |
| --- | --- | --- |
| SUB-Q6.1-Savant | Analytical & Exploratory Reasoning | Investigates possible causes, evidence, and competing explanations of a problem. |
| SUB-Q6.1-Robust | Semantic, Hypothetical & Empirical Reasoning | Questions unknowns, overlooked assumptions, and unexpected possibilities. |
| SUB-Q6.1-Vertex | Reverse Engineering & Systemic Exploration | Inspects technical structures, dependencies, and potential failure points before work begins. |

Zenith is absent from 6.1 because the purpose of this open research system is to produce research output, not to make the final decision.

### 4. Completing the Architecture: 3×4 Orchestrator Matrix

| Orchestrator | Default subagent team |
| --- | --- |
| 6.4 Robust (Chaotic Systems) | 6.3 Vertex · 6.3 Zenith · 6.3 Savant |
| 6.4 Savant (Resources & Risk) | 6.2 Zenith · 6.2 Robust · 6.2 Vertex |
| 6.4 Zenith (Crisis Management) | 6.1 Savant · 6.1 Robust · 6.1 Vertex |

Each orchestrator has a default four-model team including itself, and may request support from the other 6.4 leaders when needed.

This covers all 12 models and requires no additional model.

### 5. Technical Assessment

We must not lose the thinking methods from the first draft—First-Principles, Socratic, Empirical, Causal, and Reverse Engineering—because they define *how* each model thinks.

The areas we developed later—Research, Decision, Synthesis, Resource Management, Crisis Management, and Chaotic Systems Management—define *what* each model does.

These two layers should not replace each other; they should be defined together.

For example:

MODEL IDENTITY

### SUB-Q6.4-Savant

Thinking Capability: Interdisciplinary & Evidence-Based Reasoning

Functional Responsibility: Resource & Risk Management

System Role: Orchestrator

Default Subagents: SUB-Q6.2-Zenith, SUB-Q6.2-Robust, SUB-Q6.2-Vertex

This is the core correction: each of the 12 models requires a three-part identity—Thinking Capability + Functional Responsibility + System Role.

That way, we preserve the methodological depth developed at the start while coherently connecting the orchestrator and subagent architecture built afterward.

This version is a more complete technical definition of the conceptual architecture we designed together; training and performance characteristics have not yet been verified on real models.
