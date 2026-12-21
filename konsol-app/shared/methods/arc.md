---
name: arc
title: Abstract grid reasoning (ARC-AGI)
strong: arc, arc-agi, arc2, input grid, output grid
weak: grid, rule, transforms, colour
---

# Abstract grid reasoning (ARC-AGI)

## When
Grids of colour numbers where one rule maps input to output.

## Procedure
1. Compare sizes of input and output in every pair, and find the rule for the output size first (the same size, a fixed size, a size read from the input such as the number of objects or colours). Write the expected size of the test output before you build it.
2. Describe objects: colour, shape, position, count, symmetry.
3. Propose one rule and test it on every training pair.
4. If any pair fails, change the rule, not the pair.
5. Apply it to the test input cell by cell. Build the output row by row, number the rows, and count the cells of each row against the expected width.
6. Run the finished rule once more on a training pair and compare cell by cell; fix the rule if one cell differs.

## Traps
- A rule that explains only the first pair.
- Losing a row or column while copying.
- Guessing the output size instead of deriving it from the pairs.
- A rule right for the shape but wrong for one colour or one position.

## Worked example
Every output is the input mirrored left to right: check all pairs, then reverse each row of the test grid.
Output size from the input: in the pairs the output is always 1 row by (number of coloured objects) columns. The test input has 4 objects, so the output must be 1 row by 4 columns before any cell is filled.

## If you skip these steps
A rule taken from one example produces a plausible but wrong grid.

## Before answering
The output has the size the rule predicts.
