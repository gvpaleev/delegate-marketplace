---
name: debugging
description: Diagnose a bug by reproducing it reliably, narrowing it to a minimal cause, testing one hypothesis at a time, and verifying the fix with evidence. Use when behavior differs from expectations, a test fails, or the origin of an error is unclear.
---

# Debug systematically

Do not guess-and-patch. Each step produces evidence the next step builds on.

## 1. Reproduce

- Get a reliable reproduction: exact command, input, environment, and observed vs. expected output.
- If it is not reproducible, gather the conditions where it does occur before changing code.
- Reduce the reproduction to the smallest case that still fails.

## 2. Locate the failure

- Read the actual error and stack trace; do not paraphrase it.
- Find where the value first diverges from what is expected. Add logging or a test if needed.
- State what you know, what you assume, and what you have ruled out.

## 3. Form and test hypotheses

- Write one falsifiable hypothesis at a time: "X causes Y because Z."
- Predict what you should observe if it is true, then check — a test, a log, a targeted change.
- Discard a hypothesis on evidence, not on intuition. Record what each attempt ruled out.

## 4. Fix and verify

- Fix the root cause, not the symptom; keep the change minimal and in scope.
- Add or update a regression test that fails before the fix and passes after it.
- Run the relevant test suite and any verification the user asked for; report the commands run and their results.
- State explicitly what remains unverified or unexplained.

## 5. Report

Give: reproduction, root cause, the fix, the tests that prove it, and anything still open. Do not claim a fix works without the output that shows it.
