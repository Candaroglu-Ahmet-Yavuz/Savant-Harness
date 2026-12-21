> **Note:** this is a design document. The automatic orchestrator it describes was removed from the app and `subq`; one agent answers one message.

# AI agents

Design and reference documents for the Savant-Harness agents. Harness = teacher; agents = conscious layer; **SubQ Savant 1.4** = subconscious engine. All profiles are harness profiles on one real engine, not separately trained models.

[Conscious and subconscious](../README.md#conscious-and-subconscious) in the main README covers the four characters and the models built from them.

| File | What it is |
|---|---|
| `SAVANT-12-AGENTS.md` | How the 12 core Work agents work together and one by one (English + Turkish, 600–1000 characters each) |
| `AGENTS-DESIGN.md` | Agent anatomy: identity/tone, rules, skills, memory, lessons, training status, teacher loop |
| `AGENTS-CATALOG.md` | Catalog: 24 profiles, 4 bots, the orchestrator and the delegation graph |

One file per agent is in the sibling folder `Savant Agents`. Agent memory design is in `Savant Memory`.

Design rules (the automatic orchestrator was removed from the app and `subq`): only the three 6.4 agents orchestrate; each generation omits one persona by design; sub-agents run only when the orchestrator calls them (max 5 calls per message); a claim needs real evidence, not "it works".
