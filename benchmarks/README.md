# Coding benchmark, 20 December 2026

Three sets of 20 hard Python tasks. A task passes only if the code passes hidden tests in a sandbox.

## Conditions

- **Savant-Harness agents:** SubQ Savant 1.4 with each agent's identity and the shared method text, effort **Max**, one answer per question, no tools, no code execution.
- **Compared models:** effort **High**, one answer per question, in their own coding agents, told not to run code or search.
- **The efforts are not equal (Max vs High).** Read every comparison with that in mind.
- Set 1 and set 2 were written by Gemini Neon (same vendor as one compared model); set 3 by GPT-6.2 Sol, which is therefore not scored on set 3.
- The method text was improved between sets, using mistakes from earlier sets. Sets 2 and 3 were new questions.
- Set 1 only: the first run of the 6.4 agents used an earlier version of the method; their unanswered questions were asked again with a later one.
- Unanswered questions (rate limit, dropped connection) were asked again. Wrong answers were never asked again.
- 20 questions per set: one question is 5%, so a difference of one or two questions is not significant.

## Compared models

| Model (High) | Set 1 | Set 2 | Set 3 |
|---|---|---|---|
| Gemini 4 Carbon | 20/20 | 20/20 | not run |
| Claude Opus 5.5 | 20/20 | 19/20 | 20/20 |
| GPT-6.2 Sol | 19/20 | 18/20 | author of the set |
| Muse Wonder 1.0 | 18/20 | 16/20 | 19/20 |

Muse's set 3 file had one missing closing quote; it was added, the code unchanged.

## Savant-Harness agents (Max)

| Agent | Compared with | Set 1 | Set 2 | Set 3 |
|---|---|---|---|---|
| SUB-Q6.4-Robust | Gemini 4 Carbon | **18/20** (n02, n03) | **18/20** (m03, m16) | **18/20** (p07, p16) |
| SUB-Q6.4-Zenith | Gemini 4 Carbon | **19/20** (n16) | **17/20** (m03, m16, m19) | **20/20** |
| SUB-Q6.4-Savant | Gemini 4 Carbon | **19/20** (n14) | **18/20** (m03, m16) | **19/20** (p05) |
| SUB-Q6.3-Vertex | Claude Opus 5.5 | **19/20** (n12) | **18/20** (m03, m16) | - |
| SUB-Q6.3-Zenith | Claude Opus 5.5 | **20/20** | **18/20** (m03, m16) | - |
| SUB-Q6.3-Savant | Claude Opus 5.5 | **20/20** | **18/20** (m03, m16) | - |
| SUB-Q6.2-Zenith | GPT-6.2 Sol | **20/20** | **17/20** (m03, m06, m16) | - |
| SUB-Q6.2-Robust | GPT-6.2 Sol | **18/20** (n02, n14) | **17/20** (m03, m14, m16) | - |
| SUB-Q6.2-Vertex | GPT-6.2 Sol | **19/20** (n17) | **18/20** (m03, m16) | - |
| SUB-Q6.1-Savant | Muse Wonder 1.0 | **20/20** | **18/20** (m03, m16) | - |
| SUB-Q6.1-Robust | Muse Wonder 1.0 | **19/20** (n14) | **17/20** (m03, m09, m16) | - |
| SUB-Q6.1-Vertex | Muse Wonder 1.0 | **20/20** | **17/20** (m01, m03, m16) | - |

## MMLU-Pro subset and decision questions (December 20, 2026)

Ten questions from [TIGER-Lab/MMLU-Pro](https://huggingface.co/datasets/TIGER-Lab/MMLU-Pro) (tagged MIT on the dataset page), in [`mmlu-pro-10.jsonl`](mmlu-pro-10.jsonl), and ten decision questions of our own, in [`decisions-10.jsonl`](decisions-10.jsonl). The recorded answers of every run are in [`answers/`](answers/). Recount any score without calling a model:

```bash
subq bench benchmarks/mmlu-pro-10.jsonl --answers benchmarks/answers/mmlu-pro-10.robust-final.jsonl
```

| Answers file | What it is | MMLU-Pro | Decisions |
|---|---|---|---|
| `robust-latest` | SUB-Q6.4-Robust, identity and router of commit `4c33b55`, Max, two messages of five, a score asked per option | 8/10 | - |
| `robust-final` | SUB-Q6.4-Robust, identity and router of the commit that added this row, Max; question 4890 alone, then four and five questions with a score asked per option, in one window | 9/10 | - |
| `robust-earlier`, `robust` | SUB-Q6.4-Robust earlier the same day, two messages of five | 6/10 | 10/10 |
| `bare-engine` | **SubQ Savant 1.4** without a harness identity, in another client (decision questions) | - | 10/10 |
| `bare-engine-2` | **SubQ Savant 1.4** without a harness identity, asked exactly as `robust-final` | 5/10 | - |
| `gemini-4-carbon` | Gemini 4 Carbon, High, in its own agent | 8/10 | 10/10 |

Ask a set yourself with `subq bench benchmarks/mmlu-pro-10.jsonl --once --as SUB-Q6.4-Robust`. That sends one question per request, which is not how the recorded runs were asked, and the engine answers the same question differently from run to run, so expect some difference.

Read with care:
- Five of the ten MMLU-Pro questions (1561, 3832, 6503, 4953, 4890) were studied before the latest run, and general rules drawn from the mistakes were written into the identity. The identity contains no question text or answer key.
- We believe the key of 4890 is wrong (the excerpt is about election and predestination; the key names church corruption). It stays as published, so our answer counts as wrong.
- Ten questions is very small: one question is 10%.

## Long documents (Max)

Ten facts hidden in generated logs from about 100 thousand to 3 million tokens (single facts, two-step links, latest value, counting, order): 10 of 10 at all 5 sizes, up to 3,175,496 prompt tokens. The engine was called directly, without an agent identity, and no other model was measured. The logs are repetitive generated text, so this shows recall over length, not understanding of real documents.

Run it with your own key in the system keyring: `python3 benchmarks/long_context.py 100000 500000 1000000 2000000 3000000`. Recorded results: [`long-context-results.jsonl`](long-context-results.jsonl).

## Reproduce

`subq bench benchmarks/set2.jsonl --once --as SUB-Q6.4-Savant` asks a set; `--answers file.jsonl` scores saved answers.

## Results of 21 December 2026 (GPQA, AIME 2026, BIG-Bench Extra Hard, ARC-AGI-2, LiveCodeBench, LongBench v2, Python)

The recorded answers of every model are in [`answers/`](answers/) and the sources of the questions are in [SOURCES.md](SOURCES.md). The questions and keys of AIME 2026 and BIG-Bench Extra Hard are in [`aime-2026-15.jsonl`](aime-2026-15.jsonl) and [`bbeh-10.jsonl`](bbeh-10.jsonl), so they can be recounted with `subq bench` (the comparison ignores round and angle brackets and reads a leading option letter such as `(E) only 5`). The scores are in the table at the top of the [README](../README.md).

