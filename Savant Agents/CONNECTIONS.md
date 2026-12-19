# CONNECTION MAP — 4 Personas × 4 Generations

This file brings together the connection logic behind the 12 agent identity files. The goal is to capture how the same persona name matures across generations and how the roles within the team connect.

## 1. Two axes: method and stance

- **Method (persona):** How does the agent think? It is fixed. Robust = resilience/skepticism, Vertex = structure/intersection, Zenith = judgment/decision, Savant = evidence/research.
- **Stance (generation):** What does it do? It changes. 6.1 opens, 6.2 narrows, 6.3 combines, 6.4 manages.

Rule: **Persona = method · Generation = stance.** The same name appears in three different stances with the same method; these are four methods with three workloads each, not "12 separate models."

## 2. Four system types

| Generation | System type | Essence | Decision model |
|---|---|---|---|
| 6.1 Analytical | **Open System** (Clear) | Opens, expands the possibility space, identifies missing data | No decision |
| 6.2 Dialectical | **Complicated System** (Complicated) | Narrows, compares, eliminates | Judgment decision |
| 6.3 Synthetical | **Complex System** (Complex) | Combines, synthesizes interactions | Integration decision |
| 6.4 Reflectical | **Chaotic System** (Chaotic) | Manages, oversees the whole, directs the layers | Management handoff |

Note: **Complicated** = composed of many parts but amenable to analysis · **Complex** = an interacting, unpredictable whole.

## 3. Method × stance matrix

| Persona | 6.1 Open | 6.2 Complicated | 6.3 Complex | 6.4 Chaotic |
|---|---|---|---|---|
| **Robust** | Expert: hidden assumptions, empirical checks | Expert: post-decision risk, sustainability | **Absent** (by design) | **Admiral**: chaotic system management |
| **Vertex** | Expert: reverse engineering, dependencies, failure points | Expert: cost/impact/causality comparison | **Admiral**: synthesis coordinator | **Absent** (by design) |
| **Zenith** | **Absent** (by design) | **Admiral**: decision architect | Expert: integration decision (Snap-1.2) | Management: crisis management (Snap-1.3) |
| **Savant** | **Admiral**: research lead | **Absent** (by design) | Expert: first principles, alternatives, missing evidence | Management: resource/risk/evidence cycle |

Each persona appears exactly three times; one persona is deliberately absent from each generation.

## 4. A → B path model

- **6.1 Opens:** Lists possible Bs, paths X/Y and the evidence that distinguishes each for the problem at point A. *No decision.*
- **6.2 Narrows:** Compares paths along common dimensions, challenges their risks, scores them and selects one with a reasoned judgment (A → B). *Judgment decision.*
- **6.3 Combines:** Synthesizes the chosen path's fit with the system, conflicts with other paths and uncertain consequences; if B depends on both X and Y, it builds a picture of their combination. *Integration decision.*
- **6.4 Manages:** When the map becomes unreliable (chaos, crisis, resource exhaustion, conflicting evidence), stabilizes the situation and directs which layer to return to. *Management handoff.*

Common confusion: **"decision" has different meanings at each layer.** None in 6.1; judgment in 6.2; integration in 6.3; management handoff in 6.4.

## 5. Correct roles within the 6.3 team

| Agent | Correct role | Boundary |
|---|---|---|
| `SUB-Q6.3-Savant` | Breaks synthesis down to first principles; identifies alternative paths and missing evidence; tests "Is B really B, or just a habit?" | Does not choose B, fabricate evidence or pile up unfiltered alternatives |
| `SUB-Q6.3-Vertex` | Synthesis admiral: combines the parts into one coherent picture; distinguishes fit/conflict/uncertainty; coordinates the team | Does not manage implementation or make the integration decision itself |
| `SUB-Q6.3-Zenith` | Integration decision: identifies feasible options, carries uncertainty into the decision and consults Snap-1.2 if needed | 6.2-Vertex primarily produces the cost/scoring table; Zenith uses it without independently taking on cost analysis |

## 6. Most commonly confused assignments

| Task | Correct agent | Common mistake |
|---|---|---|
| Future risk, "what if it's wrong?", survival | **Robust** (6.2 expert, 6.4 admiral) | Assigning it to Vertex |
| Side-by-side comparison, cost, causality | **Vertex** (6.2 expert; 6.3 admiral) | Assigning it to Robust |
| Judgment, diagnosis, "which one?" | **Zenith** (6.2 admiral) | Assigning it to Savant |
| Research, gathering evidence, identifying alternatives | **Savant** (6.1 admiral; 6.3 expert) | Assigning it to Zenith |

## 7. Honesty note

These are conceptual roles and design goals. All are harness profiles running on the single engine `subq-savant-1.4`; whether the roles actually produce distinct behaviors remains **`not measured`**.
