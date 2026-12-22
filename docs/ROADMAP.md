# Roadmap

What to fix and build next, checked against the code on December 19, 2026. No dates are promised.

## Fix first

| # | Problem | Where | Done when |
|---|---|---|---|
| 1 | **Done: a cut-off answer is marked.** Both clients read `finish_reason` and add "[Cut off: the reply reached the length limit.]". | `cli/src/api.rs`, `konsol-app/src-tauri/src/engine.rs` | The reply is marked "cut off" and a test covers it |
| 2 | **The desktop "mock" path can send a live request.** With no key in the keyring, `send_mock` still uses `SUBQ_SAVANT_API_KEY` or a key file, maps High to `high` instead of `max`, and blocks the window while it waits. | `src-tauri/src/main.rs`, `harness-core/src/subq.rs` | Mock never touches the network |
| 3 | **The desktop response temp file is not private.** `engine.rs` writes the request body with `0600`, but the response file is created by `curl -o` with default permissions. | `konsol-app/src-tauri/src/engine.rs` | The response file is created with `0600` and deleted after the call |
| 4 | **Short keys are displayed in full.** `masked_key` keeps the last three characters, so a key of three characters or fewer appears as-is. | `konsol-app/src-tauri/src/engine.rs` | Keys of any length are masked |
| 5 | **Snap requests are loosely checked.** `state` has no size limit and yes/no criteria may be any object. | `snap.ts`, `cli/src/snap.rs` | Limits and a strict schema, with tests |

## Then build

| Item | Today |
|---|---|
| One HTTP client and one key lookup shared by app and CLI | Three clients; two environment variable names |
| Saved conversations and agent data (SQLite) | Chats are lost on restart; the agent catalog lives in browser storage |
| Call log with purpose, agent, effort, tokens and truncation; a record of each Snap decision | Only token and cost totals |
| Gated lessons and training | "Promote" changes a label with no test or sign-off; the Subagents test chat is a local mock |
| Memory ladder: Index → Summary → Compact → Raw ([design](../Savant%20Memory/README.md)) | Designed, not implemented |
| Harness layers: router, shared state, verification, optimization | Types and stubs in `harness-core` |
| Isolated sandbox for `/do` | Approval gate, path limits and a deny-list; no isolation |
| Working context budgets of 1M to 4M that are enforced | Labels only; every profile has the same window |

## Measure

The 12 agents are claims until tested. [TEST-PLAN.md](../Savant%20Agents/TEST-PLAN.md) has two golden and two negative tests per agent with a blind rubric. Four negative tests were run once each at low effort on the real engine and passed; the rest have not been run.

1. The four negative tests that ran once at low effort passed. Run the remaining negative tests: does 6.1 refuse to decide, does 6.3 refuse to run commands?
2. Compare the 12 prompts with one strong general prompt on the same tasks. If there is no difference, say so and keep fewer profiles.
3. Run the same task at low, high and max effort, and compare quality, time and cost.
4. Report anything not run as `not measured`, never as zero.

## Rules that do not change

- The harness keeps state, budgets, approvals and verification; the model supplies judgment.
- No agent approves its own work.
- A profile name never claims a capability the engine does not have.

## Housekeeping

- Done: the repository uses the PolyForm Noncommercial License 1.0.0; commercial use needs separate permission from the author.
- Retake screenshots that show the removed orchestrator.
- `EN/` and `AI agents/` hold overlapping design documents, some written before the orchestrator was removed (now marked at the top). Merge them.
- `konsol-app/src/lib/agents.ts` is not imported anywhere.
