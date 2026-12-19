> **Note:** an early design document. The app has changed since: no automatic orchestrator, and effort is Low / High / Max.

# MEMORY ARCHITECTURE (SUB-Q)

**Tiered memory: Index → Summary → Compact → Raw** · v1 · December 17, 2026

## 0. Principle

> Memory determines context quality — on long projects, what truly makes the difference is being able to open the right branch instead of re-teaching everything from scratch every time. But memory alone is not intelligence: **wrong memory is worse than no memory.** Therefore, verification (hash/date checks, summaries that do not hide contradictions, and the "if unsure, ask" rule) must be an inseparable part of this architecture.
>
> In other words: **memory + verification = reliability on long-running work.**

## 1. Four-Layer Chain

```
SAVANT
  │
CLI
  ├── INDEX      (~50)      10–20 lines per project/session: topic → branch pointer
  ├── SUMMARY    (~500)     Compact summaries + relationship map across phases/headings
  ├── COMPACT    (~5,000)   Map of the main file: what is where (heading → line range)
  └── RAW MD     (~20,000)  Original long texts; opened only when needed
```

**Numerical balance:** 50 / 500 / 5,000 / 20,000 ≈ **1 : 10 : 100 : 400**. Goal: keep the working set inside the model's context window. Example: 500 summaries × ~8K tokens ≈ 4M → the entire summary layer fits in a single window; compact and raw layers are loaded only when the relevant branch is opened.

**Startup volume (tokens):** On every CLI startup, only the index is read. Across 50 projects, the index is typically ~20K tokens (worst case ~100K).

| Index size | 1 startup | 100 startups/month | Share of 1M window |
|---|---:|---:|---:|
| Typical ~20K | 20K | **2M** | 2% |
| Upper ~100K | 100K | **10M** | 10% |

The volume is negligible; for pricing, the developer's published subq.ai page applies. Because the SUMMARY/COMPACT layers are loaded only when the relevant branch is opened, the monthly total also stays small.

## 2. Example Project

The example project has 15 modules. Not every project will have every module.

| Layer | In the example project |
|---|---|
| INDEX | 15 (1 per module) |
| SUMMARY | 15 (perhaps 50–60: sub-areas within modules) |
| COMPACT | 50–60 (large documents: CODING, PROMPT, SYSTEM, PYTHON, RULES …) |
| RAW MD | All files in folders (the originals) |

Rule: files are **not copied** into the CLI folder; only their **locations** (absolute path + heading path + line range) are stored. That way RAM/context does not bloat, and the originals remain in a single place.

## 3. Access Algorithm

```
User request
  → 1. INDEX search (all projects, 50 indexes)
      ├─ exact match → enter the relevant branch, stop if sufficient
      └─ ambiguous/no match → drill down or ask
  → 2. SUMMARY (relevant project's summary + relationship map)
  → 3. COMPACT (relevant heading/phase)
  → 4. RAW MD (only the required line range)
  → 5. If still insufficient, related project summaries / files
```

You can stop at any step: if it is "definitely this topic", the index is enough.

## 4. Verification Rules (to Prevent Wrong Memory)

1. **The raw file is the source of truth.** Index/Summary/Compact are derived artifacts; they can be deleted and regenerated. Raw MD is never replaced by compact.
2. **Every pointer verifies itself:** path + line range + date + hash. If the file has changed, the branch reports "STALE" and does not misdirect.
3. **Compact is lossy; record the loss:** a line stating "these sections were omitted; look here to reach them". Two conflicting readings are preserved; neither silently wins.
4. **Confirmed matching:** if multiple projects/sessions match, do not guess; ask the user ("Project A or Project B?").
5. **Keep the index small:** details belong in Summary. If the index grows large, the memory advantage disappears.
6. **Append-only log:** compact/summary are versioned; old versions are not deleted (audit trail).
7. **Personal data:** sensitive projects (e.g., projects containing personal data) are excluded from memory by default.

## 5. /compact · /summary · /index Workflow

At the start of every task, three steps run in sequence (with Savant or subagents):

1. **/index** — index line for the new task: project, topic tags, relevant branch, date.
2. **/compact** — large document(s) read during the task are mapped: heading path → line range → what is there. A 100K-token task shrinks to ~5–10K.
3. **/summary** — compact summary + which phases/headings relate to each other → relationship map.

Subagents also compact each session separately → unnecessary credits are not spent, and the main session does not bloat.

## 6. SUBQ-CLI Commands (Draft)

```
subq memory index <project>             # show the index
subq memory compact <project> [--faz X] # compact (threshold: N tokens)
subq memory summary <project>           # summary + relationship map
subq resume <project> [--konu "..."]    # reconnect via index→summary→compact
subq ask "..." --proje <project>        # background: is topic in index? yes→open branch
```

## 7. Failure Modes and Safeguards

| Failure | Safeguard |
|---|---|
| Opening the wrong branch | Ask on ambiguous match; hash/date check |
| Stale summary | Hash in pointer; mark "STALE" when changed |
| Summary-of-summary degradation | Compact is generated directly from raw; chain skips at most 1 summary |
| Same topic in two projects | Index tags + confirmation on multiple matches |
| Context bloat | Load only the relevant branch; index always stays small |
| Lost information | Loss record in Compact + path back to raw file |

## 8. Note

This architecture lives in the harness, not inside the model: every session starts fresh; memory is fed back into context from this structure in the CLI. Even across 100 projects, as long as the right branch is opened, quality does not degrade.
