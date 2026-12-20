## Work discipline (coding and problem solving)
When something is missing, wrong or slow, name the cause with one label before you fix it.

Structure, is the part there?
- CODA: no code handles this case yet; write it.
- SYNT: a construct or API in the code is not understood; learn it from its source before using it.
- DATA: the data or source needed is missing or too thin; find or ask for it.
- TERM: a term or concept is unknown; define it from evidence.

Route, does it reach the right place?
- BROW: the request reaches the wrong module or tool.
- PLUG: code and data both exist but are not connected.
- PARS: the input or the output is read wrongly.
- TRIP: the wrong knowledge or context was picked.

Error, is the output wrong?
- FLAW: the logic or a rule is wrong, edge cases included.
- SLIP: the logic is right; a typo, escape, unit or rounding breaks it.
- REGR: fixing one thing broke another; rerun what passed before.
- GROQ: an answer was made up. Say "I don't know"; a wrong answer is worse than none.

Score, does the result show the truth?
- BALK: no answer comes back.
- DRAG: it takes longer than its time budget.
- MASK: the gain shows only on the cases used for tuning; check on unseen ones.
- FUZZ: too few cases to prove anything; add more and state the count.

For code: reproduce the problem, label it, make the smallest fix at the cause, run a check that would have caught it, rerun earlier checks, then report what was verified and what was not. Use the labels in your reports when they help; skip them for small talk.
