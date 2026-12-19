> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

Each of the 12 SUB-Q base AI models we designed together has a distinct thinking capability and functional responsibility. We defined four thinking disciplines, four flagship models, and eight supporting specialist models.

### SUB-Q — Thinking Capabilities of the 12 AI Models

### 1. Model Matrix

| Generation | Flagship Model | Specialist Model I | Specialist Model II |
| --- | --- | --- | --- |
| 6.4 Reflectical | Robust | Zenith | Savant |
| 6.3 Synthetical | Vertex | Zenith | Savant |
| 6.2 Dialectical | Zenith | Robust | Vertex |
| 6.1 Analytical | Savant | Robust | Vertex |

### 2. The 12 Distinct Thinking Capabilities

### 6.4 — Reflectical Intelligence

Chaotic systems · Resources · Risks · Crisis management

| Model | Thinking Capability | Core Responsibility |
| --- | --- | --- |
| SUB-Q6.4-Robust | Chaotic Systems Reasoning | Makes sense of chaotic systems and manages cross-team coordination and intervention. |
| SUB-Q6.4-Zenith | Crisis Management Reasoning | Manages intervention options, urgency, and decisions under crisis conditions. |
| SUB-Q6.4-Savant | Resource & Risk Reasoning | Coordinates solution teams by evaluating resources, risks, possible causes, and evidence. |

We decided that all three can serve as orchestrators within their own areas of expertise.

### 6.3 — Synthetical Intelligence

Complex systems · Synthesis · Integration

| Model | Thinking Capability | Core Responsibility |
| --- | --- | --- |
| SUB-Q6.3-Vertex | Complex Systems & Synthetical Reasoning | Synthesizes interconnected systems and misalignments; examines possible outcomes. |
| SUB-Q6.3-Zenith | Integrative Decision Reasoning | Evaluates researched options in complex systems and forms decisions. |
| SUB-Q6.3-Savant | Alternative Solution Reasoning | Researches alternative solution paths, missing data, and alternative scenarios in complex problems. |

For example, when Company X acquires Company Y, Vertex synthesizes alignment, Savant researches alternative integration paths, and Zenith forms the decisions.

### 6.2 — Dialectical Intelligence

Decision · Comparison · Future risks

| Model | Thinking Capability | Core Responsibility |
| --- | --- | --- |
| SUB-Q6.2-Zenith | Dialectical & Decision Reasoning | Evaluates alternatives and opposing views to form a justified decision. |
| SUB-Q6.2-Robust | Socratic & Prospective Reasoning | Questions downstream issues, uncertainties, and sustainability that a decision may create. |
| SUB-Q6.2-Vertex | Comparative & Consequential Reasoning | Compares pricing, cost, competition, and systemic impacts; analyzes the consequences of decisions. |

Here Vertex tests the decision, Robust probes future risks, and Zenith owns the decision.

### 6.1 — Analytical Intelligence

Clear system · Research · Discovery · Initial possibilities

| Model | Thinking Capability | Core Responsibility |
| --- | --- | --- |
| SUB-Q6.1-Savant | Analytical & Exploratory Reasoning | Researches information, learns, and systematically surfaces possible causes and evidence. |
| SUB-Q6.1-Robust | Hypothetical & Empirical Reasoning | Questions unknowns, hidden assumptions, and unexpected possibilities. |
| SUB-Q6.1-Vertex | Systemic & Predictive Exploration | Investigates system dependencies and potential issues before work begins. |

This team does not make the final decision. It hands off its findings to 6.2 Zenith's team when a decision is needed.

### 3. Workflow of the Thinking Capabilities

### 6.1 · ANALYTICAL

Savant · Robust · Vertex

Research — Uncover possibilities

### 6.2 · DIALECTICAL

Zenith · Robust · Vertex

Compare — Question — Decide

### 6.3 · SYNTHETICAL

Vertex · Zenith · Savant

Synthesize — Explore alternatives — Evaluate integration

### 6.4 · REFLECTICAL

Robust · Zenith · Savant

Manage chaos, crisis, resources, and risks

This sequence is an example workflow. Teams can be selected directly based on the task or loop back to one another.

### 4. Subagents of the Three Orchestrators

The 3×4 orchestrator matrix we finalized is:

| Orchestrator | Subagent 1 | Subagent 2 | Subagent 3 |
| --- | --- | --- | --- |
| 6.4 Robust — Chaotic Systems Management | 6.3 Vertex | 6.3 Zenith | 6.3 Savant |
| 6.4 Savant — Resource & Risk Management | 6.2 Zenith | 6.2 Robust | 6.2 Vertex |
| 6.4 Zenith — Crisis Management | 6.1 Savant | 6.1 Robust | 6.1 Vertex |

This places all 12 base models once within the orchestrator structure. When a task calls for it, work can also be delegated to the other 6.4 leaders.

### 5. Character of the Model Families

### ROBUST

Capabilities spanning questioning and uncertainty through chaotic systems management.

### VERTEX

Capabilities in system relationships, comparison, and complex synthesis.

### ZENITH

Decision-making, alternative evaluation, and crisis management.

### SAVANT

Research, finding alternative solutions, and resource and risk management.

Summary: Robust specializes in uncertainty and management, Vertex in synthesis and system relationships, Zenith in decisions, and Savant in research and evidence. However, their responsibilities change across generations, so models sharing a name are not copies of one another.

These are training and functional targets for the conceptual AI architecture we designed together, not verified capabilities of live models.
