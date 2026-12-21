# How we develop the agents

Savant-Harness runs one engine, SubQ Savant 1.4. The agents are not separately trained models: they are identities, methods and tools around that engine. Nothing here changes model weights. What we develop is what the model is told, when it is told, and how its work is checked.

## Where we started

- 24 profiles with identities, shared by the desktop app and the `subq` CLI.
- A first shared work discipline.
- No benchmark results.

## The loop

1. **Measure** on tasks with a hidden key.
2. **Read each mistake**: which step was skipped, or which rule was misapplied?
3. **Write the general rule**, never the answer.
4. **Install** it where it loads only when needed.
5. **Test on new questions.** A retest on the same questions is a training score, not a benchmark.

## What we built

| Piece | What it does |
|---|---|
| Check loop (`/verify`, Check button) | Runs code in a sandbox, adds checks written without seeing the solution, lets a disputed check be judged, fixes and reruns |
| Shared work discipline | Rule ledger, two readings, traps by kind of task, working efficiently |
| System map (`shared/system-map.json`) | Short notes for a field, added only when the message is about it |
| Method files (`shared/methods/`) | Detailed procedure, traps, a worked example and a final check for each of the twelve Work agents (twelve files, for example aime, arc, bbeh, code, gpqa, longbench); the user can edit them in the app or as files |
| Identity of SUB-Q6.4-Robust | Which instruction wins, read everything first, independent passes (solver, skeptic, judge), a compact method index |
| Large files and long replies | Files are read in parts; long replies are streamed; a cut reply says so |
| Router effort | Stark, Grand and Flash have a fixed effort; Work agents choose |

## How a message reaches SUB-Q6.4-Robust

```mermaid
flowchart TD
  Q[Message] --> M[Match it: exam question, task, management case, small talk]
  M --> R[Router adds only what fits: one method file, up to two thinking cards, field notes]
  R --> A[Analysis: what is asked, what is given, which source settles it]
  A --> C[Coach: where do people slip on this kind of task? Do that check]
  C --> S[Synthesis: score the options, gates first]
  S --> F[Final check: if this is wrong, which reading error of mine was it?]
  F --> O[Answer in the asked form]
```

| Part | The idea |
|---|---|
| Match first | An exam question is not a management crisis: the agent's management role applies only to management messages |
| One procedure | Four overlapping method sections became one Analysis and Synthesis procedure |
| Coach | A mentor knows where a task trips people; a coach makes the solver do the right step. It never supplies the answer |
| Option scoring | An option that contradicts the question, breaks a condition or answers something else is out before any score; the rest get full, half or none per condition. No invented percentages |
| Thinking methods (`shared/thinking-methods.json`) | Fourteen ways of reasoning, each with when to use it, its steps and where it goes wrong; at most two are attached to a message |
| Field notes | Four short notes (real gases, feeding after surgery, confessional conflicts, firsthand knowledge) |

## How we worked on it

1. Ask hard questions in a clean chat, with nothing but the question and its options.
2. Compare with the same engine without a harness, in another client.
3. For each mistake, name what was missing: a fact, an instruction on when to use a fact, or an order of steps.
4. Ask a second model to review the identity and the draft changes; take what holds, keep the owner's choices, and check its claims against the code.
5. Wire the change in, run the tests, install, and ask again.
6. Write down the result with its limits. A key that looks wrong is not taught.

The retest of five hard questions is in the [success map](SUCCESS-MAP.md). The field notes were written from those questions, and the separate effect of the coach, the option scoring and the thinking methods is **not measured yet**. The next measurement is on unseen questions, with and without them.

## Results

### Coding, three sets of 20 hard Python tasks

Full tables, questions and conditions: [`benchmarks/`](../benchmarks/). Savant-Harness agents ran at **Max** effort, the compared models at **High**, one answer per question. Averaged over the sets each pair shares, the 6.1 agents scored above Muse Wonder; the 6.2, 6.3 and 6.4 families stayed slightly or clearly below GPT-6.2 Sol, Claude Opus 5.5 and Gemini 4 Carbon.

### Public benchmark subsets (10 or 15 questions each, partial)

| Task | SUB-Q6.4-Robust (Max) | Gemini 4 Carbon (High) |
|---|---|---|
| Decisions under rules (our own set) | 10/10 | 10/10 |
| MMLU-Pro, first and second run | 6/10 | 8/10 |
| MMLU-Pro, after teaching (training score) | 7/10 | not repeated |
| BIG-Bench Extra Hard | 10/10 (December 21, 2026, after the answers were recounted with the bracket rule; see the [README](../README.md)) | 10/10 |

The other subsets are not finished on our side, so no comparison is made for them. Ten questions is very small: one question is 10%.

## One example, honestly

Three MMLU-Pro mistakes led to new rules.

- **Gas pressure:** the agent computed only the ideal value. After the rule "compute ideal and real behaviour, say which you use", it answered correctly.
- **Evidence law:** it applied the best evidence rule to testimony from firsthand perception. The first wording of the rule did not help; the answer stayed wrong. The rule was rewritten as an ordered test, and the conflicting instruction in the identity was resolved; asked again, the agent answered correctly (a retest of the same question, so a training result).
- **Two questions** have doubtful keys (a history excerpt and a clinical nutrition case). We did not teach the agent to match them.

Those first rules stated field facts. We replaced them with one general method that works in every field (principle, conditions, facts, open assumptions, the one deciding difference). Teaching the way of working, not the answers, is the rule from here on. The five questions were asked again later; see the success map.

## What we learned

- At Max effort a single request with many hard questions can reach the output limit and end with no answer. Give a few questions at a time.
- A model that must open a file itself sometimes answers without opening it, and does not remember the file in the next turn. Attaching files to the message is the next thing to build.
- Long replies on a connection that stays silent get cut; stream them.
- The Check loop twice reported "verified" for a wrong answer. Passing checks is evidence, not proof.
- Keep the answer key out of anything the agent can read.
- Instructions can contradict each other: an identity that asks for a management report fights a task that asks for one letter. Say which wins.

## Open work

- Attach a file to a message.
- Independent review of the changes.
- Remove the remaining repetition between the identity and the method files.
- A/B measurement on new questions, with and without the methods.
