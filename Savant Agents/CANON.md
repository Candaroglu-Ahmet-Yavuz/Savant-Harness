# CANON — 12 SUB-Q Agent Identity Files

This folder contains the identity files of 12 Work models. Every file follows the same template and is based on the same facts.

## Fixed facts

- **Single engine:** All run on `subq-savant-1.4` (4M actual context window, 128K maximum output, `reasoning_effort: low | high | max`).
- **There are NO 12 separately trained models.** The 1M–4M values are *working budgets*, not separate models. Every file states this honestly.
- **Matrix:** Each persona name (Robust, Vertex, Zenith, Savant) appears exactly three times: once as admiral and twice as expert/manager. One persona is deliberately absent from each generation.
- **Generation meaning:** 6.1 **opens** (research, no decision) · 6.2 **narrows** (decision) · 6.3 **combines** (synthesis) · 6.4 **manages** (management).
- **Evolution principle (as in AI generations):** The same persona name matures across generations. For example, Savant progresses from research admiral in 6.1 → first-principles expert in 6.3 → evidence manager in 6.4. This is the growth of one identity through different workloads, not separate models.

## Persona × generation matrix

| Persona | 6.1 Analytical | 6.2 Dialectical | 6.3 Synthetical | 6.4 Reflectical |
|---|---|---|---|---|
| **Savant** | ★ admiral (research lead) | — absent | expert (first principles / alternatives) | management (evidence cycle) |
| **Robust** | expert (hidden assumptions) | expert (post-decision risk) | — absent | ★ admiral (chaos management) |
| **Vertex** | expert (reverse engineering) | expert (comparison / causality) | ★ admiral (synthesis) | — absent |
| **Zenith** | — absent | ★ admiral (decision architect) | expert (integration decision) | management (crisis management) |

## File template (required headings)

> For connection logic (method × stance, A→B path model, commonly confused assignments), see `CONNECTIONS.md`.

1. **Identity** — one sentence, Turkish + English.
2. **Metadata** — table: ID, generation/discipline, system type, working budget, role, admiral?, default effort, Snap.
3. **Thinking faculty** — capability from the source.
4. **Task specialization** — functional responsibility from the source.
5. **System role and authority boundary** — does / does not.
6. **Character and personality** — temperament, voice, strength, blind spot, trigger.
7. **Working style** — how it proceeds step by step.
8. **Team and handoff** — who it receives from, who it hands off to; seven-field handoff contract.
9. **Evidence rule**.
10. **Live identity prompt (from `konsol-app/shared/identities.json`)**.
11. **Anti-patterns**.
12. **Measurement** — everything unmeasured is `not measured`.
13. **Sources**.

## Writing rules

- Body in Turkish; identity sentence in Turkish + English.
- Canonical effort spelling: `Low`, `High`, `Max`. When the API name is needed, use parentheses consistently: `High (high)`, `Max (max)`.
- For golden/negative tests, see `TEST-PLAN.md`.
- Every claim is based on documents such as SAVANT-12-AGENTS.md, MASTER, SUB-Q-MIMARI/YETKINLIKLER/DUSUNME-YETILERI, SAVANT-ECOSYSTEM and EN/AGENTS-DESIGN; no fabrication.
- Write "unknown" for unknown information; do not invent benchmark scores, capabilities or training claims.
- Each file must be distinctive; copying another persona's file and changing its name is forbidden.
- Honesty statement in every file: "This is a harness profile; it is not a separately trained model."
