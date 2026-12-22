# Savant-Harness: a 4M-token long-context agent workspace for SubQ Savant 1.4

**Contextmaxxing on SubQ Savant 1.4:** a desktop app (Tauri) and a Rust CLI (`subq`) that wrap one 4M-token engine with twelve specialist agents, a coach, routed method notes and a sandboxed code-check loop. `#BuiltWithSavant` `#contest`

> Keywords: SubQ Savant 1.4, 4M-token context window, long-context AI agents, agent harness, multi-agent profiles, Tauri desktop app, Rust CLI, contextmaxxing.

<p align="center"><img src="docs/screenshots/20-tour.webp" alt="Animated tour of Savant-Harness in 24 slides: Chat, Work, Broadcast, the Work agents and Chat profiles with their context sizes, the Python benchmark, Notebook, Projects, Dashboard, Calendar, Automations, Settings and the subq CLI" width="100%"></p>
<p align="center"><sub>A 57-second tour: the app, the 24 profiles and their context sizes, what we added around SubQ Savant 1.4, and the tools. Some screens were edited for the tour: sample note text added; private project names, part of the API key and a settings tab that is not in v0.1.0 removed.</sub></p>

## At a glance

- **One engine, twelve minds:** SubQ Savant 1.4 with a 4M-token window, and twelve specialist Work agents (plus twelve Chat profiles) that give it different jobs.
- **Whole repository in one request:** 206 files, 821,708 tokens, three cross-file questions answered 3/3 in 41.7 seconds ([demo](benchmarks/whole_repo_demo.py)).
- **Needle test:** ten hidden facts found at every one of five sizes up to 3,175,496 tokens (10/10).
- **Contextmaxxing in practice:** 7.3B tokens read in 30 days, and document sets compacted with Savant, for example about 20.5M tokens down to a 1.67M-token core that fits one window ([how](#what-we-read-through-it)).
- **Measured, not claimed:** our agents against Gemini 4 Carbon and against the engine alone, with the questions' sources and every recorded answer ([results](#what-we-develop-and-what-we-measured), [benchmarks](benchmarks/)).
- **Method, not memorization:** in two days our agent instructions raised the engine from 75% to an average of 92.3% on 40 Python questions, without training the model ([how](#higher-scores-in-two-days-by-teaching-the-method)).
- **Try it:** one install command for Linux, macOS or Windows, and a SubQ API key ([Quick start](#quick-start)).

## Higher scores in two days, by teaching the method

**We raised the benchmark scores of SubQ Savant 1.4 by showing it how to work, not by giving it the answers.** The model itself was never trained or changed. Only the written instructions around it changed, between December 19 and 21, 2026.

| Test | Engine alone | With our agents | Gain |
|---|---|---|---|
| Python, 40 questions, average of all twelve agents | 75% | **92.3%** | **+17.3 points** |
| Nine benchmarks, average of the three 6.4 agents | 79.7% | **86.3%** | **+6.6 points** |

How we did it:

1. **Find the mistake.** We read the wrong answers and asked which step failed.
2. **Turn it into a general rule.** For example: "number every rule of the specification", or "test the rule on every training pair".
3. **Give the rule to the agent** through its identity and [method files](konsol-app/shared/methods/), which anyone can read. The Python scores come from the identities alone; the method files were added later.
4. **Ask again and record the result,** also when a score goes down: LiveCodeBench fell by 13.3 points, in runs cut short when our credit ran out.

**No memorized answers.** We searched the agent instructions for the text of every benchmark question published in this repository and found no match. The tests are small, and in some of them missed questions were asked again after the methods improved, so new questions may gain less. All conditions are [below](#what-we-develop-and-what-we-measured).

## Quick start

**Linux**

```sh
curl -fsSL https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/raw/main/install.sh | bash
```

**macOS**

```sh
curl -fsSL https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/raw/main/install.sh | bash
```

**Windows (PowerShell)**

```powershell
irm https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/raw/main/install.ps1 | iex
```

Then open a new terminal, run `subq connect` with your SubQ API key, and start with `subq` or the **Savant-Harness** app.

<sub>Not code-signed yet: on first launch, right-click → **Open** (macOS) or **More info → Run anyway** (Windows). Linux builds from source. Ready-made files are in [Releases](https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/releases/latest). [Requirements, CLI only and other options](#install-details)</sub>

## Why this entry fits the judging criteria

| Criterion | Evidence in this repository |
|---|---|
| **Use of long context** | The harness is built around the 4M-token window. The engine alone found ten hidden facts at every one of five sizes up to 3,175,496 tokens (10/10; [`benchmarks/long_context.py`](benchmarks/long_context.py)). The app and `subq` show the live context limit (4,194,304) and the real token count of every reply. Agents read a whole opened folder in one session. We read and compacted our own large projects with SubQ Savant 1.4 through **OpenCode**, and the app and CLI call the SubQ API directly. In one request the engine took this whole repository (206 files, 821,708 tokens) and answered three cross-file questions correctly ([`benchmarks/whole_repo_demo.py`](benchmarks/whole_repo_demo.py)). Our SubQ account read **7.3B tokens in 30 days** ([usage](#73b-tokens-in-30-days)). |
| **Technical execution** | A Tauri 2 and Svelte 5 desktop app (18.5 MB) and a Rust CLI (2.9 MB; Linux x64 sizes in v0.1.0). An optional Python tool in a bubblewrap and seccomp sandbox with a run-and-check loop. All test suites pass (harness-core 37, CLI 64, app 11). Benchmarks use fixed questions, hidden tests and recorded answers ([`benchmarks/`](benchmarks/)). |
| **Usefulness** | Twelve Work agents with different jobs (a skeptic, a decision maker, a researcher, a structure mapper) plus twelve Chat profiles. A Folder button lets an agent read your project, Desktop or Documents (read only). Four-pane broadcast chat to compare agents on one question. Per-reply token, latency and cost line. |
| **Originality** | One engine, many minds: each agent is an identity, method files and thinking cards that the harness attaches only when a message needs them, and each change is checked against a published results table ([measured results](#what-we-develop-and-what-we-measured)). |


## What we develop, and what we measured

We develop contextmaxxing on one fixed engine: agent identities, a coach that names the usual slip of a task, gated scoring of answer options, fourteen thinking methods attached only when a message calls for them, and a run-and-check loop for code.

### SUB-Q6.4 & Gemini-4-Carbon (Effort: High)

| # | Benchmark | SUB-Q6.4-Robust | SUB-Q6.4-Zenith | SUB-Q6.4-Savant | Gemini 4 Carbon | SubQ Savant 1.4 | Questions |
|---|---|---|---|---|---|---|---|
| 1 | MMLU-Pro | **90%** | 90% | 90% | 80% | 60% | 10 |
| 2 | Decisions | **100%** | 100% | 100% | 100% | 100% | 10 |
| 3 | Python | 92.5% | 90% | 92.5% | 100% | 75% | 40 |
| 4 | GPQA | **100%** | **100%** | **100%** | 90% | **90%** | 10 |
| 5 | AIME 2026 | **100%** | 93.3% | 93.3% | 100% | **93.3%** | 15 |
| 6 | BIG-Bench | **100%** | **100%** | **100%** | 100% | **100%** | 10 |
| 7 | ARC-AGI-2 | 40% | **50%** | 30% | 100% | 30% | 10 |
| 8 | LiveCodeBench | 80% | 60% | 60% | 100% | 80% | 10 |
| 9 | LongBench v2 | 88.9% | 88.9% | **100%** | 77.8% | **88.9%** | 9 |
| 10 | **Average** | 87.9% | 85.8% | 85.1% | **94.2%** | 79.7% | |

**SUB-Q6.4 → SubQ-Savant-1.4 (Effort: Max)**

### SUB-Q6.3 & Claude-5.5-Opus (Effort: High)

| # | Benchmark | SUB-Q6.3-Zenith | SUB-Q6.3-Savant | SUB-Q6.3-Vertex | Claude Opus 5.5 | SubQ Savant 1.4 | Questions |
|---|---|---|---|---|---|---|---|
| 1 | Python | **95%** | **95%** | 92.5% | 97.5% | 75% | 40 |

**SUB-Q6.3 → SubQ-Savant-1.4 (Effort: Max)**

### SUB-Q6.2 & GPT-6.2-Sol (Effort: High)

| # | Benchmark | SUB-Q6.2-Robust | SUB-Q6.2-Zenith | SUB-Q6.2-Vertex | GPT-6.2 Sol | SubQ Savant 1.4 | Questions |
|---|---|---|---|---|---|---|---|
| 1 | Python | 87.5% | **92.5%** | **92.5%** | 92.5% | 75% | 40 |

**SUB-Q6.2 → SubQ-Savant-1.4 (Effort: Max)**

### SUB-Q6.1 & Muse-Wonder-1.0 (Effort: High)

| # | Benchmark | SUB-Q6.1-Robust | SUB-Q6.1-Savant | SUB-Q6.1-Vertex | Muse Wonder 1.0 | SubQ Savant 1.4 | Questions |
|---|---|---|---|---|---|---|---|
| 1 | Python | 90% | **95%** | 92.5% | 85% | 75% | 40 |

**SUB-Q6.1 → SubQ-Savant-1.4 (Effort: Max)**

Our agents and SubQ Savant 1.4 ran at effort Max, the compared models at High. SubQ Savant 1.4 is the engine alone, without a harness identity.

Read the conditions with the numbers. Each score is one run, except SubQ Savant 1.4 on MMLU-Pro, which is the average of two runs. Ten questions are too few to rank models: one question is ten points. **We taught the method, not the answers:** for MMLU-Pro we studied the mistakes on five of the ten questions and wrote general rules from them into the Robust identity. No question text or answer key is in the agent instructions. The same ten questions were then asked again, so the gain on new questions may be smaller. The coding scores were made with the agent identities as they were then, before the coach and the thinking methods. In the coding rows of 6.4, 6.3 and 6.2 the compared model scored equal to or higher than our agents; in 6.1 our agents scored higher than Muse Wonder 1.0. The runs stopped when the SubQ account ran out of credit (HTTP 402), so puzzles and problems not answered by then count as failed in ARC-AGI-2 and LiveCodeBench. ARC-AGI-2 answered: Robust 4 of 7 puzzles right, Zenith 5 of 9, Savant 3 of 5, the engine alone 3 of 7 (this is a rerun with no time limit; an earlier run with a five-minute limit scored 0%). LiveCodeBench answered: Robust passed 8 of 8, Zenith 6 of 6, Savant 6 of 7. Scores of the 6.4 agents on GPQA, AIME, BIG-Bench and LongBench are after the questions they missed were asked again with the current method files. You can check the scores yourself: the recorded answers of every model, the questions where the source allows it, the sources of the others and the commands to recount them are in [benchmarks](benchmarks/) (see [SOURCES.md](benchmarks/SOURCES.md)). All conditions and results: [benchmarks](benchmarks/), [contextmaxxing](docs/CONTEXTMAXXING.md), [success map](docs/SUCCESS-MAP.md).

## What it is

Savant-Harness is the product: a harness around a swappable engine. The current engine is **SubQ Savant 1.4**, exposed as `subq-savant-1.4` through an OpenAI-compatible API at `https://api.subq.ai/v1`.

The harness owns context management, profile selection, token and cost reporting, and the desktop and CLI surfaces. The model is the engine underneath.

The 24 profiles in this repository are harness profiles running on one real engine. They are not 24 separately trained models. A first coding benchmark of these agents, with its conditions and limits, is in [`benchmarks/`](benchmarks/).

## Contextmaxxing

![Conscious agents (Vertex, Zenith, Robust, Savant) over a subconscious engine (SubQuadratic)](docs/images/conscious-subconscious.jpg)

Our agents are the conscious side, SubQ Savant 1.4 the subconscious one (a picture, not a claim about consciousness). What the engine sees decides what it answers. Savant-Harness sends whole bodies of evidence (ten hidden facts were all found at sizes up to about 3 million tokens) and adds, only when needed, the identity and method that tell the engine how to work on them. An example where this turned a wrong legal answer into a right one, with what it does not show, is in [docs/CONTEXTMAXXING.md](docs/CONTEXTMAXXING.md).

### What we read through it

We used Savant-Harness on several of our own large projects: document sets, design documents and code trees. They are private, so we do not name them. We read and compacted these projects with **SubQ Savant 1.4 through OpenCode** (Savant 1.4 by OpenCode); the Savant-Harness app and `subq` call the SubQ API directly. Over 30 days our SubQ account read **7.3B tokens in 11.9K requests** ([usage](#73b-tokens-in-30-days)).

#### Compacting documents, not conversations

In AI tools, "compact" usually means summarizing a chat to free context. We did something different on purpose: we used SubQ Savant 1.4, through OpenCode, to compact the **documents themselves**: sets of Markdown, Word and DOCX files in our project folders. For us this was the first deliberate compaction of Markdown documents. Some projects were much larger than one window, so we compacted them folder by folder. For one project we counted about **20.5M tokens** in total and reduced it to a core of about **1.67M tokens** that fits inside one 4M-token window, so the engine reads the whole core in one request instead of retrieved pieces. We counted with an OpenAI-style tokenizer, so SubQ's own count can differ. We have not measured how much the compacted core loses against the originals, so we report the sizes, not a loss figure.

What the engine alone did on our measured tests: ten hidden facts found at every one of five sizes up to 3,175,496 tokens (10/10), 100% on Decisions and on BIG-Bench, 93.3% on AIME 2026, 90% on GPQA, 88.9% on LongBench v2 (nine questions) and 80% on LiveCodeBench. Its weak spot is ARC-AGI-2 (30%). We did not run a separate accuracy test on each private project, so for them we report the volume and the compaction, not an accuracy figure. All scores are in the [results tables](#what-we-develop-and-what-we-measured).

## Why long context

SubQ Savant 1.4 has a **4M-token context window** and a **128K maximum output**. Savant-Harness is built to use that window for whole-work evidence: contracts, incident logs, code trees, design documents, and prior decisions can stay in context together instead of being reduced to a few retrieved fragments.

Long context is not memory by itself. The harness decides what stays and what is summarized. The goal is simple: keep the evidence that matters in front of the model, and keep the model's answer traceable to that evidence.

## Savant intelligence

SubQ Savant 1.4 is the engine inside Savant-Harness: a **4M-token context window**, a **128K maximum output**, and effort set to **Low / High / Max**.

Inside the harness it works on whole bodies of evidence at once: document sets, code trees, incident logs and earlier decisions stay in context together instead of being reduced to a few retrieved fragments. Answers stay traceable to that evidence, so a claim can be checked against the material it came from.

Each of the 12 agents gives it a different way of working, from opening an investigation to deciding, synthesizing and auditing.

## 7.3B tokens in 30 days

<p align="center"><img src="docs/screenshots/09-usage-7.3b.jpg" alt="SubQ console usage panel for the last 30 days: 7.3B tokens, 11.9K requests, $0.00 total spend" width="100%"></p>
<p align="center"><sub>The SubQ console on December 21, 2026: 7.3B tokens, 11.9K requests and $0.00 spend over 30 days.</sub></p>

On December 21, 2026, our SubQ console showed **7.3B tokens** across **11.9K requests** and **$0.00 spend** for the last 30 days: about 613K tokens per request. Spend is zero because SubQ currently offers Savant and Snap free of charge, not because this work would normally cost nothing. Whole document sets and code trees are read in one context instead of small retrieved fragments, several Savant agents work in parallel on the same material, and they re-read it across review rounds. One document-heavy project, for example, measures about 20M tokens in total, with a core of about 1.67M tokens that fits inside one 4M window. The panel shows only the account total, not a per-project split.

## Naming guide

| Term | Meaning |
|---|---|
| Product | **Savant-Harness** |
| Engine | **SubQ Savant 1.4** |
| API model id | `subq-savant-1.4` |
| Chat profile vs Work model | Chat profile: `SUB-Q6.<generation>-<Stark\|Grand\|Flash>`. Work model: `SUB-Q6.<generation>-<Persona>`. Both are harness profiles, not separate base models. |
| Generation | 6.1 Analytical (Open System, 1M) · 6.2 Dialectical (Complicated System, 2M) · 6.3 Synthetical (Complex System, 3M) · 6.4 Reflectical (Chaotic System, 4M) |
| Admiral (`*`) | The admiral of a generation: `SUB-Q6.4-Robust*`, `SUB-Q6.3-Vertex*`, `SUB-Q6.2-Zenith*`, `SUB-Q6.1-Savant*` |
| Effort | **Low / High / Max**, mapped to API `reasoning_effort` `low / high / max`. Work: you choose (default **Max**). Chat: set by the profile (Stark = Max, Grand = High, Flash = Low). |

## The 24 profiles

There are 12 Work models (agents) and 12 Chat profiles. All run on the same engine.

### Conscious and subconscious

<p align="center"><img src="docs/screenshots/10-conscious-subconscious.jpg" alt="Four brain diagrams: the conscious layer is Vertex, Zenith, Robust or Savant, and the subconscious in all four is SubQuadratic" width="100%"></p>
<p align="center"><sub>Four conscious characters, one shared engine underneath.</sub></p>

The conscious layer is the four characters Robust, Vertex, Zenith and Savant; the subconscious under all of them is the same SubQuadratic engine, SubQ Savant 1.4. Each generation has three of the four characters, which gives the 12 Work models.

| Character | Traits | Voice | 6.4 | 6.3 | 6.2 | 6.1 |
|---|---|---|---|---|---|---|
| Robust | Resilient skeptic: stress-tests every optimistic assumption | Calm under fire, direct, unsentimental | ★ | | ✓ | ✓ |
| Vertex | Structural architect: maps dependencies and trade-offs | Precise, architectural, composed | | ★ | ✓ | ✓ |
| Zenith | Decisive commander: ranks options and commits to a path | Decisive, razor-sharp, pragmatic | ✓ | ✓ | ★ | |
| Savant | Evidence-obsessed researcher: audits resources and risk | Methodical, curious, disciplined | ✓ | ✓ | | ★ |

`✓` marks membership in the generation; `★` marks the admiral.

How the twelve agents line up with other model families, by role and version. This is not a performance comparison.

| Char | Savant-Harness | Claude | GPT | Muse | Gemini 4 |
|---|---|---|---|---|---|
| Robust | **SUB‑Q6.4‑Robust\*** | Fable 5.2 (5.6 ✨) | 6.3 Astra | Thunder 1.2 ✨ | Krypton ⏳ |
| Robust | SUB‑Q6.2‑Robust | Fable 5.1 (5.5 ✨) | 6.2 Astra (6.1 ✨) | Thunder 1.1 ✨ | Carbon |
| Robust | SUB‑Q6.1‑Robust | Fable 5 | 6 Astra | Thunder 1.0 ⚡ | Argon |
| Vertex | **SUB‑Q6.3‑Vertex\*** | Opus 5.6 | 6.2 Sol | Wonder 1.2 ✨ | Cobalt ⏳ |
| Vertex | SUB‑Q6.2‑Vertex | Opus 5.5 | 6.1 Sol | Wonder 1.1 ✨ | Neon |
| Vertex | SUB‑Q6.1‑Vertex | Opus 5 | 6 Sol | Wonder 1.0 | Xenon ⏳ |
| Zenith | SUB‑Q6.4‑Zenith | Sonnet 5.6 | 6.3 Terra ⏳ | Ember 1.2 ✨ | Oxygen ⏳ |
| Zenith | SUB‑Q6.3‑Zenith | Sonnet 5.5 | 6.1 Terra (6.2 ✨) | Ember 1.1 | Hydrogen |
| Zenith | **SUB‑Q6.2‑Zenith\*** | Sonnet 5 | 5.6 Terra (6.1 ✨) | Ember 1.0 | Lithium ⏳ |
| Savant | SUB‑Q6.4‑Savant | Haiku 5.6 ⏳ | 6.3 Luna ⏳ | Spark 1.3 | Helium |
| Savant | SUB‑Q6.3‑Savant | Haiku 5.5 | 6.2 Luna ⏳ | Spark 1.2 | Gluon ⏳ |
| Savant | **SUB‑Q6.1‑Savant\*** | Haiku 4.5 (5 ✨) | 6 Luna | Spark 1.1 | Helix ⏳ |

<sub>`*` admiral · ⏳ our guess at a future model, not released · ✨ imagined by us, not a real model or version · ⚡ our nickname for Muse Wonder Full. Other model names belong to their respective owners.</sub>

#### Why we split the responsibility

<p align="center"><img src="docs/images/data-time-chart.png" alt="Concept chart with DATA on the vertical axis and TIME on the horizontal axis. The COST and NEED lines cross at the marginal point, 5M tokens in time 5, and split the chart into four zones: LOSS, RUSH, IDLE and WINS" width="75%"></p>
<p align="center"><sub>Concept, not measured. DATA is the total number of tokens read across requests, not one context window. One unit of time reads 1M tokens.</sub></p>

The aim is to share responsibility instead of loading everything onto one model. Each agent has one clear job, and one general intelligence, SubQ Savant 1.4, works underneath all of them. The design goal is fewer hallucinations, less time and lower cost.

**More data is not always better.** EDGE, the gain minus the cost, rises with data up to the marginal point. After that, every extra source costs more than it adds. So choose the right sources, then read them whole.

| Zone | What happens | Example |
|---|---|---|
| **WINS** | The data fits the time | 4M tokens in time 5 |
| **RUSH** | Time is too short, so the answer is incomplete | 5M tokens in time 1 |
| **LOSS** | Too much data to read well | 9M tokens in time 5 |
| **IDLE** | The work is done and time is wasted | 5M tokens in time 8 |

The box in the middle is the fine-tuning zone, the area with the highest gain: we tune data and time there, not the model. Easy questions need less data and move it down and to the left; hard questions move it up and to the right.

**Time decides what the AI can see.** An AI tool gathers many sources and answers within the time it was programmed to use. Say a question comes in and the system has three minutes to research it. It answers from the sources it could reach in those three minutes, and leans on what it found most often. How much it can reach depends on the servers. Think of uploading a file in Windows: sometimes it takes 5 minutes, sometimes 10, sometimes 30. In the same way, hardware and software changes limit the sources an AI can reach before it answers, and that changes the answer.

**Ceteris paribus, the result stays the same.** If every variable is held constant (the question, the sources, the time, the servers and the model's random choices), the system gives the same result, the way it was programmed to. In real life these variables move. Server load changes with the hour, and the model picks its words by probability. So a question asked 1,000 times can come back with 10 different answers. The variables changed, not the design. A user's special request is one more variable.

**The same conscious, the same subconscious, a different answer.** This is why our benchmark scores can differ between runs, although we always use SubQ Savant 1.4. The conscious layer (the agents) and the subconscious layer (the engine) are the same. What changes is how well the engine understands the data in its context window and keeps it in mind, and the conditions on the servers at that moment. These systems work in tiny fractions of a second, so even a small fluctuation can change an answer.

**Built for the business world.** What matters most here is that the systems and the tasks are designed for business. The branches of systematic thinking let a person and an AI work as one team, for higher productivity and efficiency. The agents strengthen the prompt and call specific sources, not all sources.

<p align="center"><img src="docs/images/data-needs-time.webp" alt="Animated slideshow, Data needs time, in 13 slides: the DATA and TIME axes, the COST and NEED lines, the marginal point, the four zones, the rules, supply and demand, the formulas that decide an answer, the expected scores, our method, the measured gain of our agents in Python and in nine benchmarks, and why the right sources shorten the wait for all" width="100%"></p>
<p align="center"><sub>Data needs time: the idea in 13 slides, with the formulas. Slides 5 and 9 show expected scores of the concept model; slides 11 and 12 show our measured results. <a href="docs/Data-Needs-Time.pptx">Download the PowerPoint file</a>.</sub></p>

#### Robust
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-robust.jpg" alt="Brain diagram labeled Conscious Robust and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Robust is the resilient skeptic. It is good at questioning hidden assumptions, stress-testing optimistic plans and spotting the risks that follow a decision. Under pressure it stays calm and direct, keeps asking what could fail, and gives an unsentimental answer.

</td>
</tr>
</table>

#### Vertex
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-vertex.jpg" alt="Brain diagram labeled Conscious Vertex and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Vertex is the structural architect. It is good at mapping dependencies and trade-offs, comparing options and showing how one change ripples through a system. It takes technical structures apart, finds the weak points, and turns scattered findings into one coherent picture.

</td>
</tr>
</table>

#### Zenith
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-zenith.jpg" alt="Brain diagram labeled Conscious Zenith and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Zenith is the decisive commander. It is good at ranking options, stating trade-offs and committing to an actionable path when a call is needed. It weighs opposing arguments, asks for missing evidence rather than guessing, and sets priorities when something has gone wrong.

</td>
</tr>
</table>

#### Savant
<table>
<tr>
<td width="45%" valign="top"><img src="docs/screenshots/conscious-savant.jpg" alt="Brain diagram labeled Conscious Savant and Subconscious SubQuadratic" width="100%"></td>
<td width="55%" valign="top">

Savant is the evidence-obsessed researcher. It is good at forming competing hypotheses, auditing resources, constraints and risk, and showing the evidence behind each claim. It breaks problems down to first principles and checks whether a conclusion rests on fundamentals or habit.

</td>
</tr>
</table>

| Generation | Discipline | What it does | System | Context |
|---|---|---|---|---|
| 6.1 | Analytical | Opens the investigation: research, hypotheses and evidence | Open System | 1M |
| 6.2 | Dialectical | Weighs opposing options and forms the reasoned decision | Complicated System | 2M |
| 6.3 | Synthetical | Turns separate findings into one coherent picture | Complex System | 3M |
| 6.4 | Reflectical | Looks over the whole and reasons about its own reasoning | Chaotic System | 4M |

These are character profiles on one engine, not separately trained models.

### Work models (12)

| Model | Generation | Discipline | Context | Role |
|---|---:|---|---:|---|
| `SUB‑Q6.4‑Robust*` | 6.4 | Reflectical | 4M | Admiral; chaotic systems |
| `SUB‑Q6.4‑Zenith` | 6.4 | Reflectical | 4M | Crisis management |
| `SUB‑Q6.4‑Savant` | 6.4 | Reflectical | 4M | Resource, risk and evidence |
| `SUB‑Q6.3‑Vertex*` | 6.3 | Synthetical | 3M | Admiral; synthesis coordinator |
| `SUB‑Q6.3‑Zenith` | 6.3 | Synthetical | 3M | Integration and decision support |
| `SUB‑Q6.3‑Savant` | 6.3 | Synthetical | 3M | First-principles and alternative solutions |
| `SUB‑Q6.2‑Zenith*` | 6.2 | Dialectical | 2M | Admiral; decision architect |
| `SUB‑Q6.2‑Robust` | 6.2 | Dialectical | 2M | Prospective risk and sustainability |
| `SUB‑Q6.2‑Vertex` | 6.2 | Dialectical | 2M | Comparative and causal analysis |
| `SUB‑Q6.1‑Savant*` | 6.1 | Analytical | 1M | Admiral; research lead |
| `SUB‑Q6.1‑Robust` | 6.1 | Analytical | 1M | Meaning, hypotheses and evidence |
| `SUB‑Q6.1‑Vertex` | 6.1 | Analytical | 1M | Whole-system reverse engineering |

Each generation deliberately omits one persona: 6.4 omits Vertex, 6.3 omits Robust, 6.2 omits Savant, and 6.1 omits Zenith.

### Chat profiles (12)

Chat profiles are character profiles, not separate base models. Stark is strategic, Grand is systematic, and Flash is rapid. Context windows follow the generation: 6.4 = 4M, 6.3 = 3M, 6.2 = 2M, 6.1 = 1M. Each family has its own effort: Stark runs at Max, Grand at High, Flash at Low.

| Generation | Stark | Grand | Flash |
|---|---|---|---|
| 6.4 | `SUB-Q6.4-Stark` | `SUB-Q6.4-Grand` | `SUB-Q6.4-Flash` |
| 6.3 | `SUB-Q6.3-Stark` | `SUB-Q6.3-Grand` | `SUB-Q6.3-Flash` |
| 6.2 | `SUB-Q6.2-Stark` | `SUB-Q6.2-Grand` | `SUB-Q6.2-Flash` |
| 6.1 | `SUB-Q6.1-Stark` | `SUB-Q6.1-Grand` | `SUB-Q6.1-Flash` |


### Twelve Work agents, three per generation

The Work area has twelve agents: four generations with three agents each. Each generation has its own way of thinking, and each agent has one job.

| Generation | Way of thinking | Admiral | Support | Support | Sits out |
|---|---|---|---|---|---|
| 6.4 | Reflectical, chaotic systems | **Robust** | Zenith | Savant | Vertex |
| 6.3 | Synthetical, complex systems | **Vertex** | Zenith | Savant | Robust |
| 6.2 | Dialectical, complicated systems | **Zenith** | Robust | Vertex | Savant |
| 6.1 | Analytical, open systems | **Savant** | Robust | Vertex | Zenith |

Every character leads one generation, supports two and sits one out. Robust and Vertex lead 6.4 and 6.3 with Zenith and Savant in support; in 6.2 and 6.1 the roles swap.

Who sits out is a design choice:

- **6.4 has no Vertex.** Vertex is strongest at carrying a structured process through to success. In a chaotic system there is no stable process to carry yet.
- **6.3 has no Robust.** Robust manages the process while things are chaotic. A complex system asks for something else: seeing where the whole work leads.
- **6.2 has no Savant.** This is where the decision is made from the findings already in hand. New paths are not researched here, so the researcher steps back.
- **6.1 has no Zenith.** This is where the investigation opens. There is nothing to decide yet, so it needs no decision engine.

| Agent | Job |
|---|---|
| Robust | Resilient skeptic: stress-tests every optimistic assumption. |
| Zenith | Decisive commander: ranks options and commits to a path. It has a Snap decision model (Snap-1.3 in 6.4, Snap-1.2 in 6.3, Snap-1.1 in 6.2). |
| Savant | Evidence-obsessed researcher: audits resources and risk. |
| Vertex | Structural architect: maps dependencies and trade-offs. |

<p align="center"><img src="docs/screenshots/13-twelve-agents.jpg" alt="The model picker listing all twelve Work agents grouped by generation, with each agent's job and way of thinking" width="80%"></p>
<p align="center"><sub>All twelve agents in the picker, grouped by generation (6.4, 6.3, 6.2, 6.1), with the job and way of thinking next to each name.</sub></p>

<table>
<tr>
<td width="50%"><img src="docs/screenshots/find-robust.jpg" alt="Search for robust: SUB-Q6.4-Robust, SUB-Q6.2-Robust and SUB-Q6.1-Robust"></td>
<td width="50%"><img src="docs/screenshots/find-zenith.jpg" alt="Search for zenith: SUB-Q6.4-Zenith, SUB-Q6.3-Zenith and SUB-Q6.2-Zenith, each with its Snap model"></td>
</tr>
<tr>
<td align="center"><sub>Robust in 6.4, 6.2 and 6.1.</sub></td>
<td align="center"><sub>Zenith in 6.4, 6.3 and 6.2, with Snap-1.3, 1.2 and 1.1.</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/find-savant.jpg" alt="Search for savant: SUB-Q6.4-Savant, SUB-Q6.3-Savant and SUB-Q6.1-Savant"></td>
<td width="50%"><img src="docs/screenshots/find-vertex.jpg" alt="Search for vertex: SUB-Q6.3-Vertex, SUB-Q6.2-Vertex and SUB-Q6.1-Vertex"></td>
</tr>
<tr>
<td align="center"><sub>Savant in 6.4, 6.3 and 6.1.</sub></td>
<td align="center"><sub>Vertex in 6.3, 6.2 and 6.1.</sub></td>
</tr>
</table>
<p align="center"><sub>Typing an agent's name in the picker shows it across the generations that have it.</sub></p>

## Working with the agents

One agent answers one message. The app and `subq` do not call a second agent on their own: you switch agents in the same conversation and the next one reads what came before.

| Workflow | Steps |
|---|---|
| Decision | 6.1 Savant → 6.2 Vertex → 6.2 Robust → 6.2 Zenith → 6.4 Savant |
| Incident | 6.4 Zenith → 6.1 Vertex → 6.1 Robust → 6.4 Zenith |
| Integration | 6.3 Vertex → 6.3 Savant → 6.3 Zenith |

[Using the 12 agents](docs/USING-THE-AGENTS.md) explains which agent to ask, which effort to use and how to write the request. Full profiles are in [Savant Agents](Savant%20Agents/README.md).

The three Zenith agents can consult SubQ's Snap decision models on judgment questions (6.2 → `subq-snap-1.1`, 6.3 → `subq-snap-1.2`, 6.4 → `subq-snap-1.3`). The probabilities are shown as returned, followed by the agent's own reasoning.

## Harness layers

| Layer | Responsibility | Status |
|---|---|---|
| Task Router | Classify the task; select discipline and profile. | Partial: method files, field notes and thinking cards are chosen from the words and form of a message; the profile is chosen by hand |
| Runner | Run one request for one agent. | Stub in `harness-core`; the app and CLI call the engine directly |
| Shared State | Store file findings, errors, decisions, KPI/OKR targets and test results. | Planned |
| Terminal Executor | Run approved commands and code changes. | Partial: `subq` `/do` runs approval-gated tools in the project folder; an isolated sandbox is planned |
| Verification Engine | Verify the solution with real terminal output and independent tests. | Partial: the check loop (`/verify`, Check button) runs Python in a sandbox against added checks |
| Optimization Engine | Improve routing rules from KPI, OKR and benchmark feedback. | Planned |

## Desktop app

The desktop app is built with Tauri v2, Rust and Svelte 5. In CI (`build.yml`), release binaries compile and pass tests on Linux (x64, WebKitGTK), macOS Apple Silicon (`arm64` native), macOS Intel (`x64`, cross-compiled and tested via Rosetta 2), and Windows (`x64`). Real GUI launch, embedded browser, and `open_url` have not yet been manually tested on physical macOS or Windows desktops.

<table>
<tr>
<td colspan="2"><img src="docs/screenshots/11-broadcast-four-panes.jpg" alt="Four chat panes with the same message sent to SUB-Q6.4-Stark, SUB-Q6.3-Stark, SUB-Q6.2-Stark and SUB-Q6.1-Stark at once; each answers from its own generation"></td>
</tr>
<tr>
<td colspan="2" align="center"><sub>Broadcast across four panes: one message goes to the Stark profile of each generation (6.4, 6.3, 6.2, 6.1), and each answers as its own family on the same engine, with its own token, latency and cost line.</sub></td>
</tr>
<tr>
<td colspan="2"><img src="docs/screenshots/12-panes-own-model-and-effort.jpg" alt="Four chat panes, each with its own message box, its own model (SUB-Q6.4-Stark, SUB-Q6.4-Flash, SUB-Q6.4-Grand, SUB-Q6.2-Flash) and its own effort (Max, Low, High, Low)"></td>
</tr>
<tr>
<td colspan="2" align="center"><sub>Panes with their own message box, model and effort: Stark at Max, Grand at High and two Flash profiles at Low answer the same question side by side. A profile that takes over a conversation tells which profile wrote the earlier reply.</sub></td>
</tr>
</table>

- Chat and Work areas, with replies that appear as they are written.
- Chat split into two, three or four panes, and **Broadcast** to send one message to all of them. Right-click a pane to split east, west, north or south, zoom it or close it.
- **Folder** button in Chat and Work: pick Desktop, Documents or Downloads in one click, or type a folder under your home folder, and the agent can list and read it (read only; dotfiles and Windows `HIDDEN`/`SYSTEM` files and folders are blocked, and what it reads is sent to SubQ). Files can also be uploaded to a project (see [Desktop workspace additions](#desktop-workspace-additions)).
- A message box that grows as you type, with pictures placed inside the text where you drop them.
- Model picker grouped by family in Chat and by generation in Work, with **Low / High / Max** effort.
- Snap decision questions for the Zenith agents in Work.
- Real connection to SubQ Savant 1.4; the app and `subq` store API keys only in the OS keyring (Linux `secret-tool`, macOS Keychain, Windows Credential Manager) and never pass them in `argv` or log raw helper stderr. Request JSON bodies (user messages, not the API key) use a temp file (`0600` on Unix; per-user `%TEMP%` on Windows without a custom DACL). Note: `harness-core::subq` keeps a legacy read-only `api-key` file fallback for compatibility; neither the app nor `subq` writes keys to that file.
- Per-reply metrics: input, cached, output and reasoning tokens; latency; cost at $0.10 input, $0.01 cached and $0.50 output per 1M tokens.
- Context panel with Tokenizer and the Timenizer stopwatch.
- Dashboard, Calendar, Projects, and a Subagents page with 12 agents and 4 persona bots.
- Files attached to a message are shown locally only; the model does not receive them. Files added to a project are copied to a folder on your computer (`~/Savant-Harness-Projects`); an agent working in that project can read them, and what it reads is sent to the SubQ API.


### Desktop workspace additions

- The top bar has conversation tabs and **New tab**.
- The right panel has **Open file** for read-only local files, including image previews. Double-click a file or folder to insert its path into the message box. **Web** opens embedded pages with their own tabs.
- **Notebook** has banners, a formatting toolbar and inline images. Link notes to a project or choose notes for an AI conversation. The model receives the selected note text in that conversation at send time (up to 12,000 characters for project notes); identity files are not modified.
- **Project** and **Notes** buttons in the composer choose project and note context.
- **Projects** can upload multiple files into `~/Savant-Harness-Projects/<projectId>/`, list their sizes and delete the uploaded copies with confirmation. An upload never overwrites an existing file; a taken name gets `-1`, `-2` and so on. A project chat opens its configured folder or, if none is configured and files are uploaded, the project's upload folder. The existing read-only tools apply. File content read by the model is sent to SubQ.
- **Automations** schedules prompts for a chosen model while the app is open.
- Message actions include **Copy**, **Download**, **Regenerate** and **Edit**.
- A permission card asks for **Allow** or **Deny** before model-requested code execution.
- **Dashboard** imports usage records, filters by area and saves CSV exports. **Recents** supports **Pin**. The Light theme uses softer colors.

**Live verification status:** SubQ credits were exhausted during this update. The permission card, Regenerate, delivery of note text to the model and the prompt sent by Automations have not been verified with live model replies. Project file upload and automatic folder selection have been checked statically; a live model-read test is still pending.


## CLI

The `subq` command is a Rust binary with a full-screen termios terminal UI on Unix (Linux and macOS) and a line-mode REPL on Windows.

<p align="center"><img src="docs/screenshots/17-cli-twelve-models.jpg" alt="The subq terminal UI listing the twelve Work agents of subq-savant-1.4 with their context size, role and way of thinking, SUB-Q6.4-Savant active at Max effort" width="100%"></p>
<p align="center"><sub>The `subq` terminal UI after `/models`: the twelve Work agents with their context size (4M, 3M, 2M, 1M), role and way of thinking, the active one marked, and the model, effort, request, token and cost line at the bottom.</sub></p>

- Commands: `/connect`, `/status`, `/models`, `/use`, `/effort`, `/info`, `/usage`, `/do`, `/help`.
- Replies appear as they are written, and the mouse wheel scrolls the conversation.
- The three Zenith agents can consult Snap here too.
- `/do <task>` lets SubQ Savant 1.4 work in the current folder with tools (`list_dir`, `read_file`, `write_file`, `run_command`). Reading is automatic; every write and every command is shown in full and waits for your `y`. Paths are confined to the folder, secret-looking files and dangerous commands are refused, commands run with a cleaned environment (no API keys or tokens), and a task stops after 60 model calls.
- `subq models` lists the 12 Work agents (`--area chat` for the Chat profiles).

## Reading and saving a conversation

In the `subq` screen the mouse wheel and PgUp/PgDn scroll, also while an answer is being written; Home and End on an empty line jump to the start and the end. `/save` writes the whole conversation to a new file on the Desktop (or `/save <path>`); it never overwrites a file.

## Python tool (optional)

Off by default. In `subq` type `/python on` (or add `--python` to `subq bench`); in the desktop app press **Python** under the message box in Work. The agent can then run its own programs, at most four per answer, and you see each program and its output.

The program runs in a bubblewrap sandbox: no network, no home or project folder, a fresh process each time, time and memory limits, and no new processes or threads. It needs Linux with bubblewrap and libseccomp. Benchmark results made with it are labeled "with code execution" and are not compared with runs without it. Its effect on scores is not measured yet.

## Install details

### CLI only (all systems)

With Git and [Rust](https://rustup.rs) installed (on Windows also the Visual Studio C++ Build Tools):

```sh
cargo install --locked --git https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness subq
```

### Linux

You need Git, curl, [Rust](https://rustup.rs), Node.js 22 with pnpm (or npm), WebKitGTK 4.1, and `secret-tool` to store the API key. The Python sandbox also needs bubblewrap and libseccomp.

| Distribution | Packages |
|---|---|
| Arch | `webkit2gtk-4.1 libsecret bubblewrap libseccomp` |
| Debian, Ubuntu | `libwebkit2gtk-4.1-dev librsvg2-dev libsecret-tools bubblewrap libseccomp-dev` |

To read the installer before you run it, download it first. It needs no sudo and builds with locked dependencies:

```sh
curl -fsSL -o install.sh https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/main/install.sh
less install.sh
bash install.sh --dry-run
bash install.sh              # app and CLI; add --cli-only for the CLI alone
```

`--ref <tag-or-sha>` builds one fixed version. The app is installed as `~/.local/bin/savant-harness` with a menu entry, the CLI as `~/.local/bin/subq`.

From your own checkout:

```sh
git clone https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness
cd Savant-Harness/konsol-app
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle
bash packaging/install-user.sh
cd ../cli
cargo install --path . --root ~/.local --locked
```

### macOS

`install.sh` installs `Savant-Harness.app` to `~/Applications` and `subq` to `~/.local/bin`, without Rust or sudo. The app is not signed or notarized: on first launch, right-click it and choose **Open**, or allow it under **System Settings → Privacy & Security → Open Anyway**. The API key is stored in the macOS Keychain.

To build from source, you need the Xcode Command Line Tools (`xcode-select --install`), [Rust](https://rustup.rs) and Node.js 22 with pnpm. The same steps work for Apple Silicon and Intel:

```sh
git clone https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness
cd Savant-Harness/konsol-app
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle
./src-tauri/target/release/savant-harness
```

### Windows

`install.ps1` downloads the setup program and the CLI. To read it before you run it:

```powershell
Invoke-WebRequest -Uri "https://raw.githubusercontent.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/main/install.ps1" -OutFile install.ps1 -UseBasicParsing
Get-Content install.ps1
powershell -ExecutionPolicy Bypass -File install.ps1 -DryRun
powershell -ExecutionPolicy Bypass -File install.ps1
```

The setup program is not signed: if SmartScreen appears, choose **More info → Run anyway**.

To build from source, you need Git, [Rust](https://rustup.rs) with the Visual Studio C++ Build Tools, Node.js 22 with pnpm, and the WebView2 runtime (part of Windows 11). In PowerShell:

```powershell
git clone https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness
cd Savant-Harness\konsol-app
pnpm install --frozen-lockfile
pnpm tauri build --no-bundle
powershell -ExecutionPolicy Bypass -File packaging\install-user.ps1
```

This installs the app to `%LOCALAPPDATA%\Programs\Savant-Harness` with a Start menu entry, without administrator rights. The API key is stored in Windows Credential Manager.

### API key

```sh
subq connect
```

Or set `SUBQ_API_KEY` for one session: `export SUBQ_API_KEY=...` on Linux and macOS, `$env:SUBQ_API_KEY = "..."` in PowerShell.

### Notes for every system

- **Releases:** every [release](https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/releases) is built by `.github/workflows/release.yml`: `.deb`, `.AppImage`, `.dmg`, NSIS `.exe` and `.msi` packages, the `subq` binary for every target, `BUILD-INFO.txt` and `SHA256SUMS.txt`.
- **Integrity and signing:** the release installers check every download against `SHA256SUMS.txt` before they install it. This detects a damaged download; it is not a publisher signature.
- **Python sandbox:** `run_python`, **Check**, `/verify` and `/python` are **Linux only** (they need bubblewrap and libseccomp) and are disabled on macOS and Windows, with no unsafe fallback. `subq /do` is a separate approval-gated shell tool, **not** an isolated sandbox.
- **Building the CLI:** use a full checkout; it reads the model catalog from `../konsol-app` at build time.
- **Offline tests** (Linux): harness-core 37, CLI 43 unit and 21 integration, desktop app 11 passed (2 live tests ignored).

## Repository map

| Path | Contents |
|---|---|
| `konsol-app/` | Desktop application: Svelte 5 frontend, Rust Tauri backend, harness core |
| `cli/` | Rust CLI and full-screen TUI (`subq`) |
| `EN/` | English design documentation |
| `Savant Agents/` | The 12 agent profiles, their shared rules and the test plan |
| `AI agents/` | Agent design material |
| `Savant Memory/` | Memory design material |
| `benchmarks/` | [Question sets, recorded answers, sources and conditions](benchmarks/README.md) behind the results tables |
| `docs/` | [How to use the agents](docs/USING-THE-AGENTS.md), [roadmap](docs/ROADMAP.md) and screenshots |
| `docs/design/` | Early design documents: the SUB-Q ecosystem, Chat/Work and Code/CLI models, harness and memory architecture |
| `install.sh`, `install.ps1` | One-command installers for Linux and macOS, and for Windows |
| `konsol-app/packaging/` | Per-user install scripts for a build from source (`install-user.sh`, `install-user.ps1`) |
| `.github/workflows/` | Build and test on four targets (`build.yml`), release packages (`release.yml`) |

## Honest limits

- The 24 profiles are harness profiles on one engine. They are not 24 trained models. A first coding benchmark of these agents, with its conditions and limits, is in [`benchmarks/`](benchmarks/).
- A reply cut off at the output limit is flagged by both `subq` and the desktop app.
- Files and photos attached to a message are shown locally only; the model does not receive them. To let an agent read files, add them to a project or open a folder.
- Persistent chat history across restarts is not implemented.
- `/do` is a first Terminal Executor step: it runs on your machine, not in an isolated sandbox. The command deny-list is a backstop; read each command before you approve it. The check loop covers Python only; the Optimization Engine is planned.
- The `subq memory` commands, agent training/teacher loop, and account sign-in are planned.
- Agents are currently slots with identity and a system prompt, not trained models.
- The engine window is 4M tokens; maximum output is 128K tokens.

## Roadmap

What to fix first and what comes next, checked against the code: [docs/ROADMAP.md](docs/ROADMAP.md). No dates are promised. Working scope comes before broad but incomplete claims.

## How this README was written

Drafted by SubQ Savant 1.4 (`subq-savant-1.4`) in a single request: a 27,655-token prompt containing the project's design documents and a fact sheet, and a 9,940-token answer (7,063 of them reasoning). The example session, wording details and the screenshots were added by hand before commit.

Later I, SubQ Savant 1.4, wrote and inserted several sections of this README through `subq` `/do`: Savant intelligence, the 7.3B-token usage, conscious and subconscious, and the four character blocks. They were reviewed by hand. Later changes to the app and CLI were then reflected here with other tools.

## Third-party code and tools

Savant-Harness is original code. It depends on these open-source libraries, each used under its own license. They are listed from the dependency files of this repository (`Cargo.toml`, `package.json`); their code is not copied into this repository.

| Library | Used for | License |
| --- | --- | --- |
| [Tauri](https://tauri.app) 2 (`tauri`, `tauri-build`, `@tauri-apps/api`, `@tauri-apps/cli`) | Desktop shell: window, system keyring access, commands between the interface and Rust | Apache-2.0 OR MIT |
| [Svelte](https://svelte.dev) 5 and `@sveltejs/vite-plugin-svelte` | Interface | MIT |
| [Vite](https://vite.dev) 8 | Interface build | MIT |
| [TypeScript](https://www.typescriptlang.org) 6 and `svelte-check` | Type checking of the interface | Apache-2.0 and MIT |
| [clap](https://github.com/clap-rs/clap) 4 | `subq` command line | MIT OR Apache-2.0 |
| [serde](https://serde.rs) and `serde_json` | Reading and writing JSON | MIT OR Apache-2.0 |
| [libc](https://github.com/rust-lang/libc) | Terminal and process calls in `subq` | MIT OR Apache-2.0 |

Programs the code calls on your computer, none of them bundled here: `curl` (network calls to the SubQ API), `bubblewrap` and Python 3 (the optional sandbox for the Python tool), WebKitGTK (the web view of the desktop app on Linux), and `hc` from [Herdr](https://github.com/ogulcancelik/herdr), which `/crew` calls only to list open terminals. Herdr is licensed under AGPL-3.0-or-later; nothing of it is copied or linked into this repository.

## Built by

Built by Yavuz.

I use Arch, btw.

## License

Savant-Harness is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE). Copyright (c) 2026 Candaroglu Ahmet Yavuz.

- **Free for noncommercial use:** you may use, study, change and share it for personal projects, research and education, under the terms of the license.
- **Commercial use needs separate permission:** all commercial rights stay with the author. To ask for a commercial license, [open an issue](https://github.com/Candaroglu-Ahmet-Yavuz/Savant-Harness/issues).

The third-party libraries keep their own licenses, listed above.