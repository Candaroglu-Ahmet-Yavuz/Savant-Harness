# Savant-Harness Project

## General Architecture

- **Brain / subconscious of the system:** SubQ Savant 1.4 (`Savant-AI`)
- **Frontal lobes (forebrain) of the system:** AI Agents / AI models (each with its own style)
- **Target use:** CODE and CLI AI models
- **Routing by the user:** you pick the agent for each message; the app and `subq` do not route automatically (the automatic orchestrator of the original design was removed).

---

## Internal Personas (4 Styles · 4 System Layers · 12 Total)

| # | Internal Persona | System Layer | Context | Lead | Style / Description |
|---|---|---|---|---|---|
| 1 | `SUB-Q6.4-Robust*` | Chaotic System | 4M | ⭐ | Resilient (noisy/long input, fault tolerance) |
| 2 | `SUB-Q6.4-Zenith` | Chaotic System | 4M | | Peak (deepest reasoning) |
| 3 | `SUB-Q6.4-Savant` | Chaotic System | 4M | | Specialist (domain knowledge, nuance) |
| 4 | `SUB-Q6.3-Vertex*` | Complex System | 3M | ⭐ | Intersection (multi-domain, precise synthesis) |
| 5 | `SUB-Q6.3-Zenith` | Complex System | 3M | | Peak |
| 6 | `SUB-Q6.3-Savant` | Complex System | 3M | | Specialist |
| 7 | `SUB-Q6.2-Zenith*` | Complicated System | 2M | ⭐ | Peak (narrowing/decision) |
| 8 | `SUB-Q6.2-Robust` | Complicated System | 2M | | Resilient |
| 9 | `SUB-Q6.2-Vertex` | Complicated System | 2M | | Intersection |
| 10 | `SUB-Q6.1-Savant*` | Clear System | 1M | ⭐ | Specialist (expanding the possibility space) |
| 11 | `SUB-Q6.1-Robust` | Clear System | 1M | | Resilient |
| 12 | `SUB-Q6.1-Vertex` | Clear System | 1M | | Intersection |

---

## Effort Levels and 12 Models

3 effort levels:
- **Max** = `Stark`
- **High** = `Grand`
- **Low** = `Flash`

| # | MODEL | TIER | CONTEXT | INTERNAL PERSONAS (full names) |
|---|---|---|---|---|
| 1 | `SUB-Q6.4-Stark` | Max | 4M | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 2 | `SUB-Q6.4-Grand` | High | 4M | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 3 | `SUB-Q6.4-Flash` | Low | 4M | `SUB-Q6.4-Robust*` · `SUB-Q6.4-Zenith` · `SUB-Q6.4-Savant` |
| 4 | `SUB-Q6.3-Stark` | Max | 3M | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 5 | `SUB-Q6.3-Grand` | High | 3M | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 6 | `SUB-Q6.3-Flash` | Low | 3M | `SUB-Q6.3-Vertex*` · `SUB-Q6.3-Zenith` · `SUB-Q6.3-Savant` |
| 7 | `SUB-Q6.2-Stark` | Max | 2M | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 8 | `SUB-Q6.2-Grand` | High | 2M | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 9 | `SUB-Q6.2-Flash` | Low | 2M | `SUB-Q6.2-Zenith*` · `SUB-Q6.2-Robust` · `SUB-Q6.2-Vertex` |
| 10 | `SUB-Q6.1-Stark` | Max | 1M | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |
| 11 | `SUB-Q6.1-Grand` | High | 1M | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |
| 12 | `SUB-Q6.1-Flash` | Low | 1M | `SUB-Q6.1-Savant*` · `SUB-Q6.1-Robust` · `SUB-Q6.1-Vertex` |
