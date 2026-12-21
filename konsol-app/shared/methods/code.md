---
name: code
title: Programming (HumanEval, LiveBench coding, LiveCodeBench, long specifications)
strong: humaneval, livecodebench, function signature, python, implement, kod, write `, hidden tests
weak: code, algorithm, def, parse, rules, return
---

# Programming (HumanEval, LiveBench coding, LiveCodeBench, long specifications)

## When
Writing or fixing a program against a specification, above all a long one with many small rules.

## Procedure
1. Restate the signature, the examples and the limits.
2. Number every rule of the statement, one per line: ordering, defaults, tie-breaks, error cases, exact output type and format. Read the statement again and add every rule you missed.
3. Error rules are rules too. For every sentence that says an input is invalid or that something raises or returns a failure value, list every different way that can happen (empty value, wrong format, a form the statement names such as a doubled separator, an absolute path or a parent reference, a count that does not match, items out of order or overlapping, an unknown line prefix, a marker in the wrong place) and write one check for each. A single check that catches only the commonest form fails the hidden tests.
4. Fix the order of operations first. In these tasks the order is itself a rule (resolve before or after merging, normalise before comparing, apply in input order or sorted order).
5. Write one small step per rule, with the simplest approach that meets the limits. Do not invent behaviour the statement does not give.
6. Trace every numbered rule on its smallest example by hand, then the boundaries: empty, one item, ties, repeated items, negatives, very large, last line without a newline.
7. Test the failure paths on purpose: give each invalid form to the function and confirm it raises, then run it when a sandbox is available.

## How the common families fail
- Layered or inherited configuration with substitution: build the raw structure first, then resolve. Resolve each value once with a visited set so a cycle raises instead of looping. Decide what an escape or an unknown name does before coding it. Keep the order of sections and keys unless the statement sorts them.
- Applying a patch or an edit script to text: parse the header by counting the lines that follow, then check the count. Check each context and removed line against the original before you change anything. Track the line offset between hunks. Keep the line endings and the "final newline present or not" state as separate facts. An empty-range hunk inserts after the named line.
- Matching names against ordered pattern rules (ignore files, routing tables, firewall lists): translate a pattern token by token, never by blind string replacement. Settle anchoring, trailing separators, a single star against a double star, and negation before coding. Rules are evaluated in order and the last match decides. A name below an excluded directory stays excluded.
- Unification and solving equations: keep a substitution, apply it until nothing changes, run an occurs check, process a work list until it is empty, and return the failure value at the first conflict. Return the substitution in the form the statement shows.
- Money, fees and shares in integers: do exactly the stated rounding (floor, half up, toward zero), on the stated base, in the stated order. A stable tie-break must be explicit. Check that the total before equals the total after plus fees.
- Reassembling a whole from overlapping pieces or searching over choices: define the overlap as the statement does (longest, first, unique), search with backtracking and memory of failed states, and return the failure value when no complete answer exists.

## Contest problems (LiveCodeBench, AtCoder)
- Read the limits first and turn them into the allowed cost: n up to 2e5 needs about n log n; n up to 20 allows 2^n; n up to 500 allows n^3. Name the algorithm family that fits that cost (sorting and two pointers, prefix sums, binary search on the answer, greedy with a proof, dynamic programming over a small state, graph search, union-find, segment tree, bitmask) before writing code.
- Settle the answer on a tiny case by hand, write the brute force in your head or in the answer, and check that the fast idea gives the same result on the sample and on one case you invent.
- Watch the usual losses: answers modulo a prime (keep every product inside the modulus), 64-bit sums, off-by-one at the ends, a query on an empty set, reading the whole input at once with `sys.stdin`.
- Keep a budget. Decide the approach within a bounded amount of reasoning and write the whole program before the budget runs out. A correct but slower program, or the best partial idea written out as working code, beats a perfect idea that never reaches the answer. If you cannot find the full solution, write the best correct program you can for the parts you can handle.

## Traps
- Changing the input when not asked.
- Output in the wrong type or format (tuple against list, None against an error, order of keys).
- Handling the common case and never writing the line for a stated rule.
- Recursion too deep for large input.

## Worked example
Remove duplicates keeping order: seen = set(); return [x for x in items if not (x in seen or seen.add(x))]. Trace [2,1,2] gives [2,1]. Rules: keep order (rule 1), keep the first occurrence (rule 2), an empty list gives an empty list (boundary).

## If you skip these steps
Untraced code and unlisted rules fail the hidden tests although the examples pass.

## Before answering
Every numbered rule and every listed edge case has a line that handles it, and the return type is the one the statement names.
