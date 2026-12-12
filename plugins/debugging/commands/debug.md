---
description: Diagnose and fix a bug systematically
argument-hint: [bug, failing test, or error]
---

Debug this issue methodically:

1. Reproduce it: establish the exact command/input that fails and the observed vs. expected behavior. Reduce to a minimal case.
2. Locate the failure: read the real error/stack trace and find where the value first diverges.
3. Form one falsifiable hypothesis at a time; test it with a command, log, or targeted change, and record what was ruled out.
4. Fix the root cause, keep the change minimal, and add a regression test.
5. Run the relevant tests and report the commands and output proving the fix. Name anything still unverified.

Do not patch symptoms or claim success without evidence.
