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
1. Compare sizes of input and output in every pair, and find the rule for the output size first (candidates: the same as the input; the input without its border; one cell per object; the number of objects or colours; a fixed size; the input scaled or tiled k times; a crop of one object; the input with rows or columns added). Test every candidate on all pairs and keep only the one that holds in all of them, with its numbers (the same size, a fixed size, a size read from the input such as the number of objects or colours). Write the expected size of the test output before you build it.
2. Describe objects: colour, shape, position, count, symmetry.
3. Propose one rule and test it on every training pair.
4. If any pair fails, change the rule, not the pair.
5. Apply it to the test input cell by cell. Build the output row by row, number the rows, and count the cells of each row against the expected width.
6. Run the finished rule on every training input, write the result and list each cell that differs from the training output with its row and column. One differing cell means the rule is wrong or incomplete: change the rule and run it again. Never hand in a grid from a rule that has not reproduced the training outputs exactly.
7. Start the test output as a copy of the test input when the output has its size, and change only the cells the rule changes; this keeps rows and columns from drifting. Count the rows and the cells of each row once more at the end.
8. Always finish with a grid. If the rule is only partly clear, apply the best verified part and write the grid anyway; no answer scores nothing.

## Traps
- A rule that explains only the first pair.
- Losing a row or column while copying.
- Guessing the output size instead of deriving it from the pairs.
- A rule right for the shape but wrong for one colour or one position, found by checking only the training outputs that looked easy.
- A grid of the wrong size because the size rule was guessed from one pair.

## Worked example
Every output is the input mirrored left to right: check all pairs, then reverse each row of the test grid.
Output size from the input: in the pairs the output is always 1 row by (number of coloured objects) columns. The test input has 4 objects, so the output must be 1 row by 4 columns before any cell is filled.

## If you skip these steps
A rule taken from one example produces a plausible but wrong grid.

## Before answering
The output has the size the rule predicts.
