---
name: bbeh
title: Table and multi-step puzzles (BIG-Bench Extra Hard)
strong: bbeh, big-bench, converted to markdown, was buggy, svg path
weak: table, column, rows, null, stdev, round
---

# Table and multi-step puzzles (BIG-Bench Extra Hard)

## When
A long puzzle with a table, a described fault or transformation, a chain of operations, or a shape drawn by coordinates, where one exact value or option is wanted.

## Procedure
1. Copy the final question word for word: which quantity, which rows, the rounding, and what to answer when something cannot be determined.
2. If the statement says the data was damaged or transformed (rotated, shifted, swapped, converted wrongly), undo it first. Write the rule in one line, apply the inverse to a small piece, and check the result with a column whose order you know (dates in sequence, weekdays in sequence).
3. Rebuild the clean data in full before any calculation. Write the rows you need as a short list with their values.
4. Apply the filter conditions to the clean data and write the list of rows that pass. A condition that cannot be decided counts as the statement says (usually "not satisfied").
5. Compute step by step with the statement's rules for missing values. When the kind of standard deviation is not given, use the sample standard deviation (n - 1) and say so; one value gives 0.
6. Compute the last step a second way, or recompute the sum and count from the written list.
7. Give the answer in the exact format asked (decimals, option letter, "0" for the stated special case).

## Traps
- Computing on the damaged table because the undo step looked tedious.
- Undoing the shift in the wrong direction; a column shifted down i times moves up i times to repair it.
- Dropping a row that has a null in a column not used by the question.
- Rounding in the middle of the calculation.

## Worked example
Values in column 2 were pushed down 2 rows (the last two went to the top). Rows now read 7,9,1,2,3. The true column starts at the third row: 1,2,3,7,9. Only after this repair filter and compute.

## If you skip these steps
A calculation on the damaged table, or on a wrong filter, gives a precise but wrong number.

## Before answering
The repaired table passes the sequence check, the list of selected rows is written, and the number has the requested rounding.
