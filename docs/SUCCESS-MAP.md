# Success map: SUB-Q6.4-Robust

How a wrong answer became a right one: the mistake, what we changed, what happened next. Every entry below is a **retest of the same question after teaching**, so it shows that the change works on that case. It is not a benchmark score; that needs questions the agent has not seen.

```mermaid
flowchart LR
  M[Wrong answer] --> R[Read it: which step or rule was missed?]
  R --> G[Write a general rule, not the answer]
  G --> I[Load it only when the task needs it]
  I --> T[Ask again]
  T -->|still wrong| C[Make the rule an ordered test; remove conflicting instructions]
  C --> T
  T -->|right| N[Confirm on new questions]
```

## Solved

### Evidence law (MMLU-Pro 1561)

| Attempt | Answer | Correct |
|---|---|---|
| Runs 1, 2 and 3 | F: the recording is the best evidence | no |
| After revision | I: the officer had firsthand knowledge | **yes** |

- **Mistake:** the best evidence rule was applied to testimony about something the witness perceived.
- **First revision (not enough):** the rule was stated in one sentence. Run 3 still answered F.
- **Second revision (worked):**
  - The rule became an ordered test: what is being proved? Would the witness know it if the recording had never existed?
  - The identity got "which instruction wins": a direct question is answered directly, and the management report shape does not apply.
  - The identity got "read everything first": the whole question, every option, every file to the end.
- **Lesson:** a rule written as a test works better than a rule written as a statement. We changed three things at once, so we cannot say which one did it.

### Real gas pressure (MMLU-Pro 3832)

| Attempt | Answer | Correct |
|---|---|---|
| Runs 1 and 2 | G: 25 atm, ideal gas | no |
| Run 3, after revision | A: 21 atm, van der Waals | **yes** |

- **Mistake:** only the ideal value was computed.
- **Revision:** for a named real gas at high density, compute the ideal and the real value and say which one is used.

## Not counted: the key is doubtful

| Question | Our answers | Key | Why we did not teach the key |
|---|---|---|---|
| 4890, excerpt on predestination | G every time | E | The excerpt is about election and predestination, not about church corruption |
| 6503, nutrition after surgery with ileus | F, D, F, F | C | First judged debatable; a later field note on feeding through the small intestine led to the keyed answer |

## MMLU-Pro, ten questions

| Run | Score | Note |
|---|---|---|
| 1 | 6/10 | before any change |
| 2 | 6/10 | before any change |
| 3 | 7/10 | after the first revision (training score) |
| Evidence question alone | right | after the second revision |
| 4, all ten in one message | 6/10 | general method only, no field facts: evidence right; gas pressure wrong again; one question (4953) newly wrong |

The whole set has not been rerun since the second revision.

## Five hard questions, asked again (December 20, 2026)

One run per row, a clean chat each time. "Bare engine" is SubQ Savant 1.4 in another client, without any Savant-Harness identity.

| Version | 1561 law | 3832 chemistry | 6503 nutrition | 4953 history | Correct of 5 |
|---|---|---|---|---|---|
| Bare engine, three runs | wrong, wrong, wrong | wrong, wrong, wrong | wrong, wrong, wrong | right, wrong, wrong | 1, 0, 0 |
| Previous identity, two runs | right, wrong | right, wrong | wrong, wrong | wrong, right | 2, 1 |
| With four field notes | wrong | right | right | right | 3 |
| Merged identity with field notes | **right** | **right** | **right** | **right** | **4** |

The fifth question is 4890, where we believe the key is wrong (see below); our answer counts as wrong in this table.

**Read this with care.** The field notes were written after studying these very questions, so the last two rows show that the mistakes were corrected, not that the agent became better in general. Each version ran once, and the same version has answered question 1561 both rightly and wrongly. The coach table and the option scoring that are now in the identity were added after these runs; their separate effect is not measured. In the last full ten-question round, before these changes, the agent scored 6/10 and the bare engine 7/10; on the ten decision questions both scored 10/10.

## All ten MMLU-Pro questions, latest identity (December 20, 2026)

One run, two messages of five questions, each asking for a score per option.

| Who | Correct of 10 |
|---|---|
| SUB-Q6.4-Robust, earlier the same day | 6 |
| SubQ Savant 1.4 without a harness, another client | 7 |
| **SUB-Q6.4-Robust, latest identity** | **8** |
| Gemini 4 Carbon (High), same ten questions | 8 |

- Five of the ten had been studied: four of them are now right, the fifth is 4890 with the doubtful key.
- Of the five never studied, four were right. One that had been right became wrong (8960, a numeric initial value problem). A line about checking numeric options was added afterwards and is not measured.
- The option scores came back as 1 for the chosen option and 0 for the rest, so they show the choice, not the reasons.
- Found afterwards: none of the thinking-method cards had been attached to these questions, because their trigger words do not occur in exam questions, and one group without code was given the code method. Both are fixed and not yet measured.
- The earlier runs did not ask for scores. One run of ten questions is very small.

## All ten again, after the passage and exam instructions (December 20, 2026)

One run, one window, Max: question 4890 alone, then the other nine in two messages.

| Who | Correct of 10 |
|---|---|
| SubQ Savant 1.4 without a harness, another client (two runs) | 7 and 5 |
| Gemini 4 Carbon (High) | 8 |
| **SUB-Q6.4-Robust** | **9** |

- The nine other questions were all right; 4890 was answered G, against a key we believe is wrong.
- The instructions added that evening (how passage and exam questions are built, purpose and opposing views, unpacking each option, a written rule test) came from studying 4890 and 1561. They show those cases handled, not general gain. Before them the evidence question 1561 was right in some runs and wrong in others.
- One run of ten questions is very small: one question is 10%.

## What changed after these

The first fixes stated field facts (a rule of evidence, a gas law, a feeding choice). That teaches answers, not a way of working, so they were replaced by one general method: find what decides the question, name the principle and its conditions, check that they hold, state open assumptions, separate close options by one fact. **The results under Solved were obtained with the field-specific wording.** Later, four short field notes were put back into the identity at the project owner's request, next to the general method.

## A behaviour we saw

On some questions the agent keeps choosing the same familiar option although a general rule of reasoning argues against it, as if it judged by how such cases usually come out rather than from the definition. This is our reading of its behaviour; we have no information about how the engine was trained, and we make no claim about it. The response: the identity now asks it to define the terms, name the kind of source that settles the field, and derive the answer from there before choosing. Not yet measured.

## Next

- Ask new evidence and real-gas questions the agent has never seen.
- Compare with and without the methods on new questions.
