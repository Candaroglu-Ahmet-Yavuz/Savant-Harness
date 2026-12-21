# Sources of the benchmark questions

All questions in the December 21, 2026 results come from public benchmarks. None of them comes from a private project of ours. We chose a small subset of each (10 to 15 questions) and numbered it ourselves, so the ids below are local ids.

| Benchmark | Source | Questions | In this repository |
|---|---|---|---|
| GPQA (graduate science) | [GPQA, Rein et al.](https://github.com/idavidrein/gpqa) | 10 | Ids and recorded answers. The question text is not copied: the dataset asks that its examples are not shown in plain text online. |
| AIME 2026 | American Invitational Mathematics Examination 2026 I ([AoPS wiki](https://artofproblemsolving.com/wiki/index.php/2026_AIME_I)) | 15 | Questions, keys and recorded answers: [`aime-2026-15.jsonl`](aime-2026-15.jsonl). |
| BIG-Bench Extra Hard (BBEH) | [google-deepmind/bbeh](https://github.com/google-deepmind/bbeh) (Apache-2.0) | 10, one per task type | Questions, keys and recorded answers: [`bbeh-10.jsonl`](bbeh-10.jsonl). |
| ARC-AGI-2 | [arcprize/ARC-AGI-2](https://github.com/arcprize/ARC-AGI-2) | 10 tasks | Task ids and recorded output grids. Get the tasks from the source. |
| LiveCodeBench | [LiveCodeBench](https://livecodebench.github.io), problems from [AtCoder](https://atcoder.jp) contests | 10 problems | Problem ids and the programs the models wrote. The statements belong to AtCoder and are not copied. |
| LongBench v2 | [THUDM/LongBench](https://github.com/THUDM/LongBench) (Hugging Face: `zai-org/LongBench-v2`) | 9 long documents | Document ids and recorded answers. The documents are not copied: they are long and some are copyrighted texts. |

Recorded answers of every model are in [`answers/`](answers/), one file per benchmark and model: `<benchmark>.<model>.jsonl`. A line is `{"id", "answer"}` (or `{"id", "code"}` for programs). Where a 6.4 agent was asked a missed question again, the line also has `"first_run"` (its first answer) and `"asked_again": true`.

## Recount

For the two sets with their keys here, recount with the CLI, for example:

```bash
subq bench benchmarks/aime-2026-15.jsonl --answers benchmarks/answers/aime-2026.robust-6.4.jsonl
```

For the other benchmarks, build a file from the source dataset with the fields `id`, `soru` (question), `secenekler` (options) and `altin` (the correct option) using our ids, then run the same command. Programs (LiveCodeBench and the Python sets) are scored with the hidden tests of their dataset in the same sandbox.

## How the models were asked

- **SubQ Savant 1.4 without a harness:** the engine alone in another client, one file or one question per request, no Savant-Harness identity, no method files.
- **SUB-Q6.4 agents:** the `subq` terminal UI at Max effort with the agent's identity and the method files that the router attaches, one question per message (GPQA, AIME, BIG-Bench, ARC-AGI-2) or one document per message (LongBench).
- **Not equal:** the harness agents run with their method files and a different client than the engine alone, and Carbon was run in its own surfaces. Read comparisons with this in mind.
