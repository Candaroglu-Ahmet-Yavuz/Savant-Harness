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

## Long documents (Max)

Ten facts hidden in generated documents from about 100 thousand to 3 million tokens: 10 of 10 found at all 5 sizes. The compared models were not measured on this.

## Reproduce

`subq bench benchmarks/set2.jsonl --once --as SUB-Q6.4-Savant` asks a set; `--answers file.jsonl` scores saved answers.
