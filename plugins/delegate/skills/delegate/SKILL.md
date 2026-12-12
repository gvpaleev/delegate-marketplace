---
name: delegate
description: Break a large or parallelizable task into independent subtasks, hand each to a subagent with a precise brief, and verify the returned work. Use when a request spans many files, needs parallel research, or would flood the main context with raw output.
---

# Delegate work to subagents

Delegation pays off when a subtask is self-contained, has a crisp deliverable, and its raw
output would crowd the main context. Keep planning, user-facing decisions, and final synthesis
in the main thread.

## 1. Decide what to delegate

Delegate when at least one holds:

- The work is independent of other subtasks (parallelizable).
- It requires reading many files or long output you only need summarized.
- It needs a different specialty (security review, test writing, data gathering).

Don't delegate: decisions only the user can make, small edits you can do directly, or tasks
whose output you must see verbatim.

## 2. Write the brief

Every brief contains:

- **Goal** — one sentence, in outcome terms.
- **Context** — paths, constraints, conventions, what has already been tried.
- **Scope** — what to change and what not to touch.
- **Deliverable** — exact shape of the answer (files changed, summary format, evidence).
- **Verification** — how the subagent proves it worked (tests run, commands, diffs).

Point at files instead of pasting them. State assumptions explicitly.

## 3. Launch and collect

- Run independent subtasks in parallel; sequence only real dependencies.
- Ask each subagent for a short report plus artifact paths, not a transcript.
- On failure, relay the error and the constraint it hit; don't silently retry the same brief.

## 4. Verify

Check the deliverable against the brief, not against the subagent's confidence:

- Do the claimed files exist and contain the change?
- Did the verification actually run?
- Does the result respect scope?

Summarize verified results for the user and name anything you could not verify.
