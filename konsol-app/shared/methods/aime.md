---
name: aime
title: AIME competition mathematics
strong: aime, aime2026, find the remainder when, remainder when, relatively prime positive integers
weak: positive integer, competition, divisors, remainder, integer
---

# AIME competition mathematics

## When
An answer that is an integer from 0 to 999.

## Procedure
1. Copy exactly what is asked (for example m+n, or a remainder modulo 1000).
2. Classify: algebra, number theory, counting or geometry.
3. Try the smallest cases and look for the structure.
4. Prove or test the pattern, then compute exactly.
5. Counting objects under a residue condition (divisors, subsets, paths with a remainder rule): factor the object into independent parts, write the residue of every part, and count the choices by residue class (for a prime power, by the parity or the cycle of its exponent). Add the classes and check that all classes together give the total count. For counting arrangements (tilings, coverings, paths, loop or grid configurations) build the answer from a recurrence or a transfer table on a small board first (1x1, 2x2, 3x3), list the small cases by hand to confirm the first values, and only then scale up. An estimate or a pattern seen in two values is not a count. Then run the same method on a tiny case (a small exponent) and count by hand to confirm the method before you scale it. When the modulus has several unit classes (12, 8, 15), the class of a product is the product of the classes: keep for each factor a small table "how many choices give each class" and combine the tables one factor at a time.

## Traps
- Reporting m instead of m+n.
- Forgetting a symmetric or degenerate case.
- Trusting a pattern seen in only two cases.
- Counting only some residue classes, or taking the exponent parity the wrong way round.
- Answering N when the question asks for N modulo something.

## Worked example
How many positive divisors does 360 have? 360 = 2^3 * 3^2 * 5, so (3+1)(2+1)(1+1) = 24.
How many divisors of 3^4 * 5^3 leave remainder 1 on division by 4? Mod 4 the prime 3 is -1 and 5 is 1, so 3^a * 5^b is (-1)^a: it needs a even. a in {0,2,4} gives 3 choices and b in {0,1,2,3} gives 4, so 12. Check the other class: a odd gives 2 * 4 = 8, and 12 + 8 = 20 = 5 * 4, all divisors.

## If you skip these steps
Answering a part instead of what is asked, or trusting a pattern seen twice, gives a confident wrong integer.

## Before answering
Recompute the last step another way; check the range 0 to 999.
