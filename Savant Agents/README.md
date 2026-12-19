# Savant Agents

One markdown file per core Work agent of Savant-Harness (12 files). Each file has an identity table and a short description in English, followed by a detailed English profile: thinking faculty, authority boundary, character, way of working, handoff, evidence rule, the live identity prompt, anti-patterns and how it will be measured.

| Also here | What it holds |
|---|---|
| [CANON.md](CANON.md) | Fixed facts and the file template all 12 profiles follow |
| [CONNECTIONS.md](CONNECTIONS.md) | Persona (how it thinks) × generation (what it does), and commonly confused assignments |
| [TEST-PLAN.md](TEST-PLAN.md) | 2 golden and 2 negative tests per agent, with a blind scoring rubric. Four negative tests run once; the rest not run. |

Robust, Vertex, Zenith and Savant are the four characters of the conscious layer. Below all of them sits the same subconscious, the SubQuadratic engine SubQ Savant 1.4. The main README explains this in [Conscious and subconscious](../README.md#conscious-and-subconscious).

<p align="center"><img src="../docs/screenshots/10-conscious-subconscious.jpg" alt="Four brain diagrams: the conscious layer is Vertex, Zenith, Robust or Savant, and the subconscious in all four is SubQuadratic" width="100%"></p>

| Agent | Generation | Discipline | Context | Role |
|---|---|---|---|---|
| [SUB-Q6.4-Robust](SUB-Q6.4-Robust.md) | 6.4 | Reflectical | 4M | Admiral |
| [SUB-Q6.4-Savant](SUB-Q6.4-Savant.md) | 6.4 | Reflectical | 4M | Specialist |
| [SUB-Q6.4-Zenith](SUB-Q6.4-Zenith.md) | 6.4 | Reflectical | 4M | Specialist |
| [SUB-Q6.3-Vertex](SUB-Q6.3-Vertex.md) | 6.3 | Synthetical | 3M | Admiral |
| [SUB-Q6.3-Savant](SUB-Q6.3-Savant.md) | 6.3 | Synthetical | 3M | Specialist |
| [SUB-Q6.3-Zenith](SUB-Q6.3-Zenith.md) | 6.3 | Synthetical | 3M | Specialist |
| [SUB-Q6.2-Zenith](SUB-Q6.2-Zenith.md) | 6.2 | Dialectical | 2M | Admiral |
| [SUB-Q6.2-Robust](SUB-Q6.2-Robust.md) | 6.2 | Dialectical | 2M | Specialist |
| [SUB-Q6.2-Vertex](SUB-Q6.2-Vertex.md) | 6.2 | Dialectical | 2M | Specialist |
| [SUB-Q6.1-Savant](SUB-Q6.1-Savant.md) | 6.1 | Analytical | 1M | Admiral |
| [SUB-Q6.1-Robust](SUB-Q6.1-Robust.md) | 6.1 | Analytical | 1M | Specialist |
| [SUB-Q6.1-Vertex](SUB-Q6.1-Vertex.md) | 6.1 | Analytical | 1M | Specialist |

Rules: each generation omits one persona by design (6.4 Vertex, 6.3 Robust, 6.2 Savant, 6.1 Zenith). One agent answers one message; the app and the CLI do not call sub-agents on their own.
