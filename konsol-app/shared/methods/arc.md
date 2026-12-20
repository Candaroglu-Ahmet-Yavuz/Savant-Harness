---
name: arc
title: Abstract grid reasoning (ARC-AGI)
strong: arc, arc-agi, arc2, grid
weak: rule, transforms, colour
---

# Abstract grid reasoning (ARC-AGI)

## When
Grids of colour numbers where one rule maps input to output.

## Procedure
1. Compare sizes of input and output in every pair.
2. Describe objects: colour, shape, position, count, symmetry.
3. Propose one rule and test it on every training pair.
4. If any pair fails, change the rule, not the pair.
5. Apply it to the test input cell by cell.

## Traps
- A rule that explains only the first pair.
- Losing a row or column while copying.

## Worked example
Every output is the input mirrored left to right: check all pairs, then reverse each row of the test grid.

## If you skip these steps
A rule taken from one example produces a plausible but wrong grid.

## Before answering
The output has the size the rule predicts.
