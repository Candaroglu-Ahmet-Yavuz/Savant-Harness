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
| 6503, nutrition after surgery with ileus | F, D, F, F | C | Debatable: guidelines prefer the gut when it can be used, but the case states ileus and no feeding tube in place |

## MMLU-Pro, ten questions

| Run | Score | Note |
|---|---|---|
| 1 | 6/10 | before any change |
| 2 | 6/10 | before any change |
| 3 | 7/10 | after the first revision (training score) |
| Evidence question alone | right | after the second revision |
| 4, all ten in one message | 6/10 | general method only, no field facts: evidence right; gas pressure wrong again; one question (4953) newly wrong |

The whole set has not been rerun since the second revision.

## What changed after these

The first fixes stated field facts (a rule of evidence, a gas law, a feeding choice). That teaches answers, not a way of working, so they were replaced by one general method: find what decides the question, name the principle and its conditions, check that they hold, state open assumptions, separate close options by one fact. **The results above were obtained with the field-specific wording and have not been remeasured with the general method.**

## A behaviour we saw

On some questions the agent keeps choosing the same familiar option although a general rule of reasoning argues against it, as if it judged by how such cases usually come out rather than from the definition. This is our reading of its behaviour; we have no information about how the engine was trained, and we make no claim about it. The response: the identity now asks it to define the terms, name the kind of source that settles the field, and derive the answer from there before choosing. Not yet measured.

## Next

- Ask new evidence and real-gas questions the agent has never seen.
- Compare with and without the methods on new questions.
