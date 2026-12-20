---
name: code
title: Programming (HumanEval, LiveBench coding, LiveCodeBench)
strong: humaneval, livecodebench, function signature, python, implement, kod
weak: code, algorithm, input, output, def
---

# Programming (HumanEval, LiveBench coding, LiveCodeBench)

## When
Writing or fixing a program against a specification.

## Procedure
1. Restate the signature, the examples and the limits.
2. List edge cases: empty, one item, ties, negatives, very large.
3. Choose the simplest approach that meets the limits.
4. Write it, then trace one ordinary example line by line.
5. Run it when a sandbox is available.

## Traps
- Changing the input when not asked.
- Output in the wrong type or format.
- Recursion too deep for large input.

## Worked example
Remove duplicates keeping order: seen = set(); return [x for x in items if not (x in seen or seen.add(x))]. Trace [2,1,2] gives [2,1].

## If you skip these steps
Untraced code and unlisted edge cases fail the hidden tests although the examples pass.

## Before answering
Every listed edge case has a line that handles it.
