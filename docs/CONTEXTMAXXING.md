# Contextmaxxing in Savant-Harness

What the engine sees decides what it answers. We work on two sides of that: how much of the real material it sees, and what it is told about how to work on it.

## Conscious and subconscious

![Conscious agents (Vertex, Zenith, Robust, Savant) over a subconscious engine (SubQuadratic)](images/conscious-subconscious.jpg)

This is how we think about the system. It is a picture, not a claim that any model is conscious.

- **Subconscious: SubQ Savant 1.4.** What it knows and can do, the same under every agent. We do not change it.
- **Conscious: the agents** (Vertex, Zenith, Robust, Savant). What is attended to and in what order: identity, method, the material in context, and the check before an answer is given.

Contextmaxxing, for us, is developing the conscious side: the same engine answers differently when it is told how to look, and is given all there is to look at.

## 1. Use of long context

SubQ Savant 1.4 has a 4M-token window. Savant-Harness is built to send whole bodies of evidence instead of fragments: document sets, a code folder the agent can read, earlier decisions.

Measured: ten facts hidden in generated documents, asked in one request, at about 100K, 500K, 1M, 2M and 3M tokens. **10 of 10 were found at every size** (the largest request had 3,175,496 prompt tokens). The test used the engine without an agent identity, and no other model was measured on it.

## 2. What goes into the context changes the answer

The harness adds, and only when the task needs it: the agent's identity, a shared method, short notes for the field of the question, and, for the twelve Work agents, one detailed method file. No model weights change.

### Example: an evidence-law question (MMLU-Pro)

A man confesses on video. At trial a police officer testifies to what the man said. Is that testimony admissible?

| Run | Answer | Correct |
|---|---|---|
| Three runs before the change | "Inadmissible: the videotape is the best evidence" | no |
| After stating the evidence rule as an ordered test, and telling the identity which instruction wins | "Admissible: the officer had firsthand knowledge" | yes |
| Later, with the law-specific wording removed and only a general way of reasoning (define the terms, name the source that settles the field, check the rule's conditions, trace how each witness knows) | "Admissible: the officer had firsthand knowledge" | yes |

The last row is the result we care about: the agent was not told the rule of evidence; it was told how to reason.

**What this does and does not show.** The question had been seen and its mistake studied, so this is a retest, not a benchmark score. In the same ten-question run another question stayed wrong that a field-specific note had fixed, and one that had always been right became wrong: the total was 6 of 10, against 7 of 10 at best. A method can help one question and hurt another; it has to be measured on new questions.

## More

- [Benchmarks: questions, scores and conditions](../benchmarks/)
- [How we develop the agents](HOW-WE-DEVELOP-AGENTS.md)
- [Success map: mistakes and what changed](SUCCESS-MAP.md)
