# Savant Memory

Tiered memory for Savant-Harness: **Index → Summary → Compact → Raw**. Source: `MEMORY-MIMARISI.md` (Turkish design, v1, 17 Dec 2026), kept in this folder unchanged.

For the project overview, see the [main README](../README.md).

**Principle:** memory sets context quality, but memory alone is not intelligence. A wrong memory is worse than none, so *memory + verification = reliability on long projects*. The memory lives in the harness, not in the model: every session starts fresh and the harness hands the right branch back to the context.

## The four layers

| Layer | Size (lines) | What it holds |
|---|---:|---|
| INDEX | ~50 | 10–20 lines per project or session: topic → branch pointer. Only the index is read at startup. |
| SUMMARY | ~500 | Compact summaries plus a relation map between phases and headings. |
| COMPACT | ~5,000 | Map of the main file: heading path → line range → what is there. |
| RAW MD | ~20,000 | The original long texts; opened only when needed. |

Ratio ≈ 1 : 10 : 100 : 400. Goal: the working set fits the model's context window. Files are **not copied**: only their location is stored (absolute path + heading path + line range).

## Access algorithm

1. Search the INDEX across all projects. Exact match → enter that branch; stop if enough.
2. Otherwise go down: SUMMARY → COMPACT → only the needed line range of RAW MD.
3. If still not enough, widen to the related project summaries or files.
4. Several matches → ask the user; never guess ("Project A or Project B?").

## Verification rules (against wrong memory)

1. The raw file is the source of truth; Index/Summary/Compact are derived and can be regenerated. Raw MD is never replaced by a compact.
2. Every pointer verifies itself: path + line range + date + hash. A changed file marks the branch **STALE**.
3. Compact is lossy, so the loss is recorded ("these sections were left out; see here"). Conflicting readings are both kept.
4. The index stays small; detail lives in the Summary.
5. Append-only: versions are kept for an audit trail.
6. Sensitive projects are not stored in memory by default.

## Workflow and CLI draft

Per job: `/index` (new index line) → `/compact` (map the large documents; ~100K tokens down to ~5–10K) → `/summary` (compact summary + relation map). Sub-agents compact their own sessions, so the main session does not bloat.

```
subq memory index <project>              # show the index
subq memory compact <project> [--phase X]
subq memory summary <project>
subq resume <project> [--topic "..."]    # index → summary → compact
```

Status: design only. The commands above are a draft and are **not implemented** in the current `subq` CLI.

## Failure modes

Wrong branch → ask on ambiguity, check hash/date · Stale summary → hash in pointer, mark STALE · Summary-of-summary drift → compact is built from raw; chain skips at most one summary · Same topic in two projects → index tags + confirmation · Context bloat → load only the relevant branch · Lost information → loss record + path back to raw.
