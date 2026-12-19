> **Note:** an early design document. The app has changed since: no automatic orchestrator, and effort is Low / High / Max.

# SAVANT ECOSYSTEM (SUB-Q)

**Version:** v1 · December 17, 2026 · Designed by the owner
**Foundation:** orchestration profiles configured over a single base model `SubQ-Savant-1.4`.
**Naming:** `SUB-Q6.<layer>-<Effort>` (Chat/Work) · `SUB-Q6.<layer>-<Persona>` (Code/CLI)

> **Honesty note:** This document is a conceptual system design. The 12/24 profiles are NOT independently retrained base models; they are task-specialization profiles running on top of a single model. The actual product listed on the API today is `subq/subq-savant-1.4` and its variants (low/high/max). Profiles are customized at the harness level (prompt, tool budget, context configuration); this does not mean the base model has been retrained.

---

## 1. Layers (6.1 → 6.4): Closure Ladder

| Layer | Name | Context | Flagship | Essence | Does it decide? |
|---|---|---|---|---|---|
| **6.1** | Open System | 1M | **Savant** | Opens up, expands, maps out the possibility space, names missing data | **No** |
| **6.2** | Complicated System (complicated) | 2M | **Zenith** | Narrows down: compares candidates, eliminates, ranks | **Yes** (decision layer) |
| **6.3** | Complex System (complex) | 3M | **Vertex** | Synthesizes: combines interactions and multiple scenarios | No (synthesis) |
| **6.4** | Chaotic System | 4M | **Robust** | Audits the whole, orchestrates, directs which layer to return to | No (governance) |

**Semantic distinction:** Complicated = multi-part but analyzable · Complex = interactive, unpredictable whole.

### Stomachache Example
- **6.1 (Open):** "There could be 20 causes" → list all 20 causes, write which evidence supports each cause, mark those that cannot be distinguished. **No decision.**
- **6.2 (Complicated/Zenith):** "Which of the 20 could it be?" → eliminate, leave 3–5 candidates, rank by strengthening/weakening evidence.
- **6.3 (Complex/Vertex):** "Which ones work together?" → combination scenarios, the structure that best explains the clinical picture.
- **6.4 (Chaotic/Robust):** Audit the whole: where information is missing, which layer to return to, whether the closure is honest.

---

## 2. Persona Matrix (Layer × Persona)

| | Robust | Zenith | Vertex | Savant |
|---|---|---|---|---|
| **6.1 Open (1M)** | ✅ | — | ✅ | ⭐ |
| **6.2 Complicated (2M)** | ✅ | ⭐ | ✅ | — |
| **6.3 Complex (3M)** | — | ✅ | ⭐ | ✅ |
| **6.4 Chaotic (4M)** | ⭐ | ✅ | — | ✅ |
| **Persona total** | 3 | 3 | 3 | 3 |

**Rules:**
1. Each layer has 3 personas; the one marked ⭐ is the **strongest specialized member (flagship)** of that trio.
2. Each persona appears exactly 3 times (4×3 = 12).
3. Missing cells are **intentionally** empty: each layer excludes the persona that contradicts its essence.
   - 6.1 (no decision) → no **Zenith** (Zenith = highest judgment/peak).
   - 6.2 (decision) → no **Savant** (Savant = essence of Open System).
   - 6.3 (synthesis) → no **Robust** (resilience belongs to whole-chaos management).
   - 6.4 (orchestration) → no **Vertex** (cannot be reduced to a single intersection point).
   - Note: the rationale in the last two rows is interpretive; the exact reason is confirmed by the owner's definition.

---

## 3. Chat / Work Surface: 12 Models

**The user only selects Effort:** Stark (Max) · Grand (High) · Flash (Low). Persona is hidden from the user; the harness assigns it internally according to the task (the flagship matrix in §2 is the rule for this assignment).

```
SUB-Q6.4-Stark  / Robust*, Zenith, Savant     4M, Max Effort
SUB-Q6.3-Stark  / Vertex*, Zenith, Savant     3M, Max Effort
SUB-Q6.2-Stark  / Zenith*, Robust, Vertex     2M, Max Effort
SUB-Q6.1-Stark  / Savant*, Robust, Vertex     1M, Max Effort

SUB-Q6.4-Grand  / Robust*, Zenith, Savant     4M, High Effort
SUB-Q6.3-Grand  / Vertex*, Zenith, Savant     3M, High Effort
SUB-Q6.2-Grand  / Zenith*, Robust, Vertex     2M, High Effort
SUB-Q6.1-Grand  / Savant*, Robust, Vertex     1M, High Effort

SUB-Q6.4-Flash  / Robust*, Zenith, Savant     4M, Low Effort
SUB-Q6.3-Flash  / Vertex*, Zenith, Savant     3M, Low Effort
SUB-Q6.2-Flash  / Zenith*, Robust, Vertex     2M, Low Effort
SUB-Q6.1-Flash  / Savant*, Robust, Vertex     1M, Low Effort
```

Chat and Work are the same model family; their difference is operational capability:
- **Chat:** conversation, explanation, research, analysis, recommendations, reasoning.
- **Work:** project files, tool use, multi-step operations, authorized task execution.

### Effort Names (6 Levels)

| Name | Level | Output budget | Decision model | Market name |
|---|---|---|---|---|
| **Light** | Low | 20K | Snap-1.1 | Low |
| **Might** | Low | 40K | Snap-1.1 | Medium |
| **Tight** | High | 60K | Snap-1.2 | High |
| **Sight** | High | 80K | Snap-1.2 | Extra High |
| **Fight** | Max | 100K | Snap-1.3 | Max |
| **Right** | Max | 128K | Snap-1.3 | Ultra |

Ladder: `Light → Might → Tight → Sight → Fight → Right`.
Market name ladder (6): Low · Medium · High · Extra High · Max · Ultra.
Short set mapping: Flash ≈ Low · Grand ≈ High · Stark ≈ Max (Right = Ultra, the upper name for Stark).
Output budgets fall within the model's 128K maximum output; `Right` is at the ceiling and cannot be exceeded. The decision model (Snap) call is not a second call hidden inside the main analysis: it is a separate model execution and must be visible in the architecture.

> **Honesty note:** The real variants in the API are low/high/max. `Right / Ultra` is an upper label defined at the harness level; it cannot exceed the model's actual maximum effort. Claiming to exceed it would be naming, not capability.

**Output limit:** the model's maximum output is 128K tokens; input + output share the same window (`input + output ≤ context`). A truncated response (`finish_reason = length`) is not counted as success.

---

## 4. Code / CLI Surface: 12 Models

Here the user selects the model directly by persona name.

```
SUB-Q6.4-Robust*   SUB-Q6.4-Zenith   SUB-Q6.4-Savant     4M
SUB-Q6.3-Vertex*   SUB-Q6.3-Zenith   SUB-Q6.3-Savant     3M
SUB-Q6.2-Zenith*   SUB-Q6.2-Robust   SUB-Q6.2-Vertex     2M
SUB-Q6.1-Savant*   SUB-Q6.1-Robust   SUB-Q6.1-Vertex     1M
```

Within 6.4, effort is determined by the harness according to the requirements of the task:
`Light · Might · Tight · Sight · Fight · Right` (Low · Low · High · High · Max · Max).

---

## 5. Comparison of the Two Surfaces

| | Chat / Work | Code / CLI |
|---|---|---|
| What the user selects | Effort (Stark/Grand/Flash) | Persona (Robust/Zenith/Vertex/Savant) |
| Number of models | 12 (4 layers × 3 efforts) | 12 (4 layers × 3 personas) |
| Persona | Assigned internally by task | Selected by user |
| Context | From layer (6.4=4M … 6.1=1M) | From layer (6.4=4M … 6.1=1M) |
| Example call | `SUB-Q6.4-Zenith` internal → displayed as `SUB-Q6.4-Grand` | `subq 6.4-zenith` |

**Context rule:** M = 1,048,576 tokens convention. 4M is the upper limit itself; lower layers are reduced via configuration and the limit cannot be exceeded. Output tokens are also included in the window.

---

## 6. Invariant Architectural Rules

1. SUB-Q-R and SUB-Q-D reasonings are not presented as independently retrained models; they are task-specialization profiles on top of the base model.
2. One status is never derived from another: `ANALYZED ≠ COMPLETE ≠ PASS ≠ PERSISTED ≠ PRESENTED ≠ ACTIVE`.
3. Persona = working character; effort = effort level; layer = closure/context level. The three are separate axes and are not converted into one another.
4. Flagship (⭐) is not a claim of superiority, but the strong default choice for that layer; the other two are task-specific alternatives.
