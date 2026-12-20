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
| Method files (`shared/methods/`) | Detailed procedure, traps, a worked example and a final check for SUB-Q6.4-Robust; the user can edit them in the app or as files |
| Identity of SUB-Q6.4-Robust | Which instruction wins, read everything first, independent passes (solver, skeptic, judge), a compact method index |
| Large files and long replies | Files are read in parts; long replies are streamed; a cut reply says so |
| Router effort | Stark, Grand and Flash have a fixed effort; Work agents choose |

## Results

### Coding, three sets of 20 hard Python tasks

Full tables, questions and conditions: [`benchmarks/`](../benchmarks/). Savant-Harness agents ran at **Max** effort, the compared models at **High**, one answer per question. Averaged over the sets each pair shares, the 6.1 agents scored above Muse Wonder; the 6.2, 6.3 and 6.4 families stayed slightly or clearly below GPT-6.2 Sol, Claude Opus 5.5 and Gemini 4 Carbon.

### Public benchmark subsets (10 or 15 questions each, partial)

| Task | SUB-Q6.4-Robust (Max) | Gemini 4 Carbon (High) |
|---|---|---|
| Decisions under rules (our own set) | 10/10 | 10/10 |
| MMLU-Pro, first and second run | 6/10 | 8/10 |
| MMLU-Pro, after teaching (training score) | 7/10 | not repeated |
| BIG-Bench Extra Hard | 6 of 6 answered correct, 4 not yet asked | 7/10 |

The other subsets are not finished on our side, so no comparison is made for them. Ten questions is very small: one question is 10%.

## One example, honestly

Three MMLU-Pro mistakes led to new rules.

- **Gas pressure:** the agent computed only the ideal value. After the rule "compute ideal and real behaviour, say which you use", it answered correctly.
- **Evidence law:** it applied the best evidence rule to testimony from firsthand perception. The first wording of the rule did not help; the answer stayed wrong. The rule was rewritten as an ordered test, and the conflicting instruction in the identity was resolved; asked again, the agent answered correctly (a retest of the same question, so a training result).
- **Two questions** have doubtful keys (a history excerpt and a clinical nutrition case). We did not teach the agent to match them.

Those first rules stated field facts. We replaced them with one general method that works in every field (principle, conditions, facts, open assumptions, the one deciding difference). Teaching the way of working, not the answers, is the rule from here on. The general method is not yet remeasured.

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
- Remove repetition between the identity, the system map and the method files.
- A/B measurement on new questions, with and without the methods.
