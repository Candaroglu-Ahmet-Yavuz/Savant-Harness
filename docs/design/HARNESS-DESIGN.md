> **Note:** an early design document. The app has changed since: no automatic orchestrator, and effort is Low / High / Max.

# HARNESS DESIGN (SUB-Q)

**Model-agnostic harness + multi-model cross-verification** · v1 · December 17, 2026

## 1. Core Idea

The harness is the execution layer around the model: context management, tool budget, verification gates, memory, output contract, logging, and traceability. The model is a pluggable engine.

> **Principle:** Harness = product · Model = replaceable engine.

Rough quality relationship: `output ≈ model × harness × task`.

- If the harness is weak, even a strong model goes to waste (wrong context, lost rules).
- If the harness is strong, a weak model produces acceptable results.
- The harness cannot exceed the model's knowledge boundary: it cannot fabricate missing facts; it can only catch gaps (source checking, verification pass).

## 2. Multi-Model Cross-Verification

The same task, with the same source, is given to N **independent** models (no model sees another's output). The synthesizer splits findings into three sets:

| Set | Definition | Behavior |
|---|---|---|
| **Shared** | 2+ models reported the same finding | High confidence; still one final check against the source |
| **Single** | Only one model reported it | Checked line-by-line against the source; no acceptance without verification |
| **Conflicting** | Models gave contradicting verdicts | The relevant line is opened; the arbiter (decision model) or the owner decides |

Rule: **"All three models passed" ≠ "correct".** Cross-verification does not catch bugs in the harness; the harness must be audited separately.

## 3. Risks to Avoid

1. **Common source of error:** A bug in the harness corrupts all models in the same direction. If a gate is wrong, all three pass erroneously. Solution: gates themselves are tested; golden fixtures; negative examples.
2. **Traceability (lineage):** Which line was produced by which model is recorded (model name, session, timestamp, source). Otherwise, when an error occurs, its origin cannot be found.
3. **Cost and latency:** Each model is a separate execution; budget and duration multiply. Threshold: 1–3 models depending on the value of the work.
4. **Identity confusion:** The same field name can carry different meanings across different models' outputs; enforce normalization and a single-glossary rule.
5. **Self-approval:** The synthesizer cannot approve its own summary; require external audit or approval from the owner.

## 4. Components the Harness Must Carry

| Component | Role |
|---|---|
| Context manager | Indentation/summarization/retrieval; efficient use of the 4M window |
| Tool budget | Which model can call which tools and how many times |
| Verification gates | Schema, identity, ownership, boundary, language, and losslessness checks |
| Memory | Persistent notes (md), date + source; audit loop |
| Output contract | Closed field list; rejection of unknown fields |
| Logging/lineage | Trace of every execution: model, session, output hash |
| Mock mode | Keyless / judge-runnable execution; sample fixtures |

## 5. Relationship to Effort and Model Selection

- Effort (Light … Right) is the budget: output token limit + expected reasoning depth.
- Model selection (persona/layer) depends on the type of task; effort is separate from it: the same model can run at low or high effort.
- In cross-verification, not every model is given the same effort; it is distributed by task complexity (high for main work, medium for auditor, low for quick pre-scan).

## 6. Invariant Rules

1. One model's output never substitutes for another's; each execution is recorded with its own identity.
2. Even a shared finding is not considered final without passing source verification.
3. Conflicting verdicts are never hidden; both sides are preserved, and the arbiter's ruling is written with its rationale.
4. The harness's own gates are also tested (including negative examples).
5. Regardless of model name, actual limits (context, output, tools) are reported accurately; a name does not add capability.
6. No model approves its own work.
