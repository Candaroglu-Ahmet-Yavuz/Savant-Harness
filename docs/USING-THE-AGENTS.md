# Using the 12 agents

How to get the most out of Savant-Harness with SubQ Savant 1.4. This is working guidance, not a benchmark result: nothing here has been measured yet.

## One engine, four knobs

All 24 profiles run on `subq-savant-1.4` (4M context, 128K maximum output, `reasoning_effort` low / high / max). The engine remembers nothing between calls. What changes from one answer to the next is only:

| Knob | Who sets it |
|---|---|
| System prompt (the agent's identity) | The harness, from the agent you pick |
| Effort | You in Work; fixed by the profile in Chat |
| Context (conversation and evidence) | You, plus the harness history |
| Output budget | The harness |

A profile name adds no capability. A good request with the right evidence matters more than the name.

## Which agent

| You need | Ask | Do not ask it to |
|---|---|---|
| Possible causes, competing hypotheses, what evidence is missing | `6.1-Savant*` | decide |
| Hidden assumptions, a framing that may be wrong | `6.1-Robust` | pick a fix |
| A map of a code base: parts, dependencies, weak points | `6.1-Vertex` | change it |
| A decision between options, with reasons | `6.2-Zenith*` | decide on weak evidence |
| What breaks after the decision | `6.2-Robust` | undo the decision |
| A side-by-side comparison of cost, effect, causes | `6.2-Vertex` | choose |
| Several findings turned into one picture | `6.3-Vertex*` | hide a conflict |
| Which integration option can actually be applied | `6.3-Zenith` | drop the uncertainty |
| "Is this necessary, or only habit?" and other routes | `6.3-Savant` | close the synthesis |
| Several things out of control at once | `6.4-Robust*` | call it stable without a signal |
| Something broke and time matters | `6.4-Zenith` | skip an approval |
| Whether the evidence and resources really support a plan | `6.4-Savant` | decide in place of 6.2 |

Each agent's full profile is in [Savant Agents](../Savant%20Agents/README.md).

## Effort

| Task | Effort |
|---|---|
| Classify, rename, reformat, short answer | Low |
| Normal work: coding, review, several files | High |
| Unknown root cause, architecture, contradicting evidence, final check | Max |

In Work you pick the effort (the default is Max). In Chat the family sets it: Stark = Max, Grand = High, Flash = Low. Max is slower to the first word, so lower it when the task is simple.

## Writing the request

The agent already knows who it is. Give it the job:

```text
Goal: one sentence.
Done means: how you will check the answer.
Evidence: labelled blocks (file, lines, log, date).
Unknown: what you could not find out.
Answer as: the shape you want (table, ranked list, decision with reasons).
```

With long material, put the goal near the top, the evidence in the middle and the question last, and repeat the goal in one line after a long document. Send what the task needs, not everything you have: 4M is a workbench, not an archive.

## Working as a team, by hand

The app and `subq` never call a second agent on their own. You move the work: switch the agent in the same conversation and the next one reads what came before. Start each step by saying what you want from it, so it does not simply continue the previous voice.

| Workflow | Steps |
|---|---|
| Decision | `6.1-Savant` open the question → `6.2-Vertex` compare → `6.2-Robust` attack the risks → `6.2-Zenith` decide → `6.4-Savant` audit the evidence |
| Incident | `6.4-Zenith` smallest safe step first → `6.1-Vertex` map the failure → `6.1-Robust` test the assumptions → `6.4-Zenith` recovery plan |
| Integration | `6.3-Vertex` synthesize → `6.3-Savant` test the fundamentals and find other routes → `6.3-Zenith` choose what can be applied |

When you carry work to a fresh conversation, take these seven fields with you: `source`, `target`, `problem`, `evidence`, `alternatives`, `uncertainties`, `requested_action`.

Use one step when one step is enough. Call a second agent only when it will produce something you do not yet have.

In **Chat** you can also split the window and send one question to every pane. That is the quickest way to compare two Chat profiles on the same task.

## Judgment calls: SubQ Snap

The three Zenith agents can consult a decision model (6.2 → `subq-snap-1.1`, 6.3 → `subq-snap-1.2`, 6.4 → `subq-snap-1.3`). Ask a question that turns on a judgment, such as "is this urgent?", "which option?" or "how severe?". The probabilities are shown as returned, then the agent explains them and may disagree. Treat a yes/no close to 0.5, low confidence or a costly mistake as a reason for a human check. Question types are described in each Zenith file.

## Before you trust an answer

- A model saying "it works" is not a test. Run the command.
- Open the file and line it cites.
- A very long answer may have been cut at the output limit; the harness does not flag this yet (see the [roadmap](ROADMAP.md)).
- Do not let the agent that produced a result be the only one that checks it.
- Never paste keys or other secrets into a conversation.
