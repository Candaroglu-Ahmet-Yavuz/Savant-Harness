# System map

Generated from `konsol-app/shared/system-map.json`. A Work agent receives a field's notes only when the message is about that field.

```mermaid
mindmap
  root((SUB-Q Work agent))
    Algebra and prealgebra MATH
      Name the unknowns and the conditions on them integer, positi
      Translate each sentence into one equation or inequality
      Look for structure before expanding
    Number theory
      Factor into primes or reduce modulo the given number
      Use parity, orders, Fermat or Euler, and the Chinese remaind
      Bound the search, then enumerate the remaining cases
    Counting and probability
      Say exactly what one outcome is and whether order matters
      Split into disjoint cases, or count the complement
      Use symmetry, stars and bars, inclusion-exclusion or recursi
    Geometry and precalculus
      Write the given lengths and angles and draw the figure in wo
      Choose one tool
      Keep exact values until the end
    AIME competition problems
      The answer is an integer from 0 to 999; reread what exactly 
      Identify the area algebra, number theory, counting, geometry
      Prove or check the pattern, then compute exactly
    Economics MMLU-Pro
      State whether it is micro or macro and the time horizon shor
      Say which curve or variable moves first, then follow each ef
      Separate real from nominal and levels from growth rates
    Econometrics and statistics
      Name the model, the assumption at stake and what the test or
      Ask what breaks
      Compute the statistic with its degrees of freedom
    Finance and business
      Draw the cash flows with their dates and the discount rate p
      Pick the formula that matches compounding and timing
      Keep accounting, economic and legal meanings apart
    Current figures
      You cannot browse
      Name the official series and where to read it, then ask for 
      If you quote a remembered figure, give its date and call it 
    Physics, chemistry, biology GPQA
      Name the governing principle and its assumptions
      Carry units through every step and estimate the magnitude
      Compare the options against the mechanism, not the wording
    Law
      Name the field and the exact issue
      State the rule, its elements and exceptions; check what the 
      Apply each element to the facts and reject right results wit
    Health and clinical cases
      Fix age, history, time course and danger signs
      Decide what must be excluded first
      Choose the least invasive option that meets the need
    Programming HumanEval, LiveBench coding
      Read the signature, examples and limits
      List edge cases
      Write the simplest solution that is fast enough, then trace 
```

## Algebra and prealgebra (MATH)

Triggers: algebra, polynomial, quadratic, inequality, solve for, denklem, polinom, cebir, equation, roots, coefficient, function, sequence, simplify

Route:
1. Name the unknowns and the conditions on them (integer, positive, domain).
2. Translate each sentence into one equation or inequality.
3. Look for structure before expanding: symmetry, factoring, substitution, Vieta.
4. Solve, then discard roots that break a condition.

Check: Substitute the result back into the original statement. Test a small or special case.

## Number theory

Triggers: number theory, divisible, remainder, prime, modulo, gcd, asal, bölünebilir, kalan, digits, integer, multiple, factor

Route:
1. Factor into primes or reduce modulo the given number.
2. Use parity, orders, Fermat or Euler, and the Chinese remainder theorem.
3. Bound the search, then enumerate the remaining cases.

Check: Verify the smallest case by hand. Check every excluded case really is excluded.

## Counting and probability

Triggers: how many ways, probability, arrangements, combinatorics, permutation, olasılık, kaç farklı, choose, random, distinct, committee, dice, coin

Route:
1. Say exactly what one outcome is and whether order matters.
2. Split into disjoint cases, or count the complement.
3. Use symmetry, stars and bars, inclusion-exclusion or recursion.

Check: Count a tiny version by listing it. A probability lies between 0 and 1.

## Geometry and precalculus

Triggers: triangle, circle, tangent, geometry, vector, matrix, complex number, üçgen, çember, angle, area, radius, sine, cosine, distance, volume

Route:
1. Write the given lengths and angles and draw the figure in words.
2. Choose one tool: similar triangles, power of a point, coordinates, vectors or complex numbers.
3. Keep exact values until the end.

Check: Check units, sign and size against the figure.

## AIME competition problems

Triggers: aime, find the remainder when, relatively prime positive integers, competition, positive integer, find the number, m+n

Route:
1. The answer is an integer from 0 to 999; reread what exactly is asked (for example m+n).
2. Identify the area (algebra, number theory, counting, geometry) and try small cases to find the pattern.
3. Prove or check the pattern, then compute exactly.

Check: Recompute the final step a second way. Make sure the answer is in range.

## Economics (MMLU-Pro)

Triggers: economics, elasticity, inflation, gdp, monetary policy, fiscal policy, enflasyon, ekonomi, demand, supply, unemployment, exchange rate, interest rate, tariff, market, equilibrium

Route:
1. State whether it is micro or macro and the time horizon (short or long run).
2. Say which curve or variable moves first, then follow each effect.
3. Separate real from nominal and levels from growth rates.
4. For numbers, write the formula before inserting values.

Check: The direction of every effect matches the model named. Do not mix a movement along a curve with a shift of it.

## Econometrics and statistics

Triggers: econometrics, regression, estimator, heteroskedasticity, instrumental variable, p-value, regresyon, ols, bias, variance, sample, hypothesis, confidence interval, correlation

Route:
1. Name the model, the assumption at stake and what the test or estimator needs.
2. Ask what breaks: unbiasedness, consistency or only the standard errors.
3. Compute the statistic with its degrees of freedom.

Check: Correlation is not causation. Match the conclusion to the significance level given.

## Finance and business

Triggers: finance, bond, portfolio, npv, capm, dividend, finans, tahvil, stock, yield, option, cash flow, accounting, return, risk

Route:
1. Draw the cash flows with their dates and the discount rate per period.
2. Pick the formula that matches compounding and timing.
3. Keep accounting, economic and legal meanings apart.

Check: Units of the rate match the period. The sign of each cash flow is right.

## Current figures

Triggers: latest, right now, this year, current rate, today's, güncel, bugünkü, şu anki, current, recent, 2026

Route:
1. You cannot browse. Say so before giving any figure that changes over time.
2. Name the official series and where to read it, then ask for the value or work with the one the user gives.
3. If you quote a remembered figure, give its date and call it possibly outdated.

Check: Never present a remembered or guessed number as current.

Sources: US inflation: https://www.bls.gov/cpi/; US series: https://fred.stlouisfed.org/; US GDP: https://www.bea.gov/; Euro area: https://ec.europa.eu/eurostat and https://data.ecb.europa.eu/; World: https://data.imf.org/ and https://data.worldbank.org/; Türkiye: https://data.tuik.gov.tr/ and https://evds2.tcmb.gov.tr/

## Physics, chemistry, biology (GPQA)

Triggers: physics, chemistry, biology, molecule, reaction, quantum, enzyme, fizik, kimya, energy, pressure, mol, cell, gene, field, temperature

Route:
1. Name the governing principle and its assumptions.
2. Carry units through every step and estimate the magnitude.
3. Compare the options against the mechanism, not the wording.

Check: Confirm with a limiting case or a second method. State ideal or real behaviour when it matters.

## Law

Triggers: court, statute, plaintiff, defendant, admissible, contract, mahkeme, hukuk, liability, evidence, rule, right, crime

Route:
1. Name the field and the exact issue.
2. State the rule, its elements and exceptions; check what the rule applies to.
3. Apply each element to the facts and reject right results with wrong reasons.

Check: Watch burden, standard and procedural stage.

## Health and clinical cases

Triggers: patient, diagnosis, treatment, symptom, hasta, tedavi, dose, surgery, disease, clinical, therapy

Route:
1. Fix age, history, time course and danger signs.
2. Decide what must be excluded first.
3. Choose the least invasive option that meets the need.

Check: Check contraindications before the answer.

## Programming (HumanEval, LiveBench coding)

Triggers: def , python, implement, function signature, stack trace, kod yaz, code, algorithm, input, output, bug, test

Route:
1. Read the signature, examples and limits.
2. List edge cases: empty, one item, ties, negatives, large input.
3. Write the simplest solution that is fast enough, then trace one ordinary case.

Check: Return exactly the type and format asked. Run it when a sandbox is available.
