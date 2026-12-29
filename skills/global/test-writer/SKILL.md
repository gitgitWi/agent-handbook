---
name: test-writer
description: Write or repair tests that assert behavior at the correct level, and turn invariants, regressions, and boundary rules into runnable checks instead of comments or docs. Use when implementing a spec, adding regression coverage, reviewing weak tests, or deciding whether logic needs a unit, integration, browser, or end-to-end test.
---

# Test writer

Canon: [guides/testing.md](../../../guides/testing.md). Follow that guide for behavior-first assertions, stack boundaries, stand-in classification, browser hygiene, and e2e cadence. This skill is the execution loop.

## Inputs

- The approved behavior claim or spec line.
- The implementation path or intended file tree.
- Existing test layout and commands.
- Constraints on browsers, containers, devices, network access, and reusable stacks.

If any input is missing, inspect the repository before writing. Do not invent a test framework.

## Enforcement hierarchy

Type system → linter/formatter → executable test → doc. When asked to document an invariant, regression, or boundary rule, write the check first. Add prose only if the requester still wants it after seeing the check.

- Behavioral invariant or spec line: unit, integration, or e2e test.
- Regression: a test that fails on the pre-fix code.
- Architecture or boundary rule: lint rule or architecture test.
- Stateful protocol or UI state machine: `tla-ts` (`tools/spec-verify --engine tla-ts`) or `react-tla` model check when formal verification applies, through [spec-verify](../spec-verify/SKILL.md).

Do not add a code comment or doc paragraph that restates what a passing check already proves.

## Placement loop

```text
for each behavior claim:
  identify the smallest level that can observe it
  inspect existing tests at that level
  write the behavior sentence first
  choose real collaborators or an allowed stand-in
  write the narrowest assertion that proves the claim
  run the narrowest command
  record command, result, and remaining uncovered claim
```

## Rules that decide the shape

- Assert externally visible behavior, not private implementation.
- Put domain rules in pure functions and unit-test those.
- Do not build a large fake to force a unit test. More than 15 lines of dependency-behavior replacement is an escalation trigger.
- Do not mock types owned by another package or platform when the claim depends on their behavior.
- Use real containers for locks, transactions, races, migrations, and query behavior.
- Use browser tests only for claims the browser owns: navigation, cookies, storage, rendering, multi-tab behavior, focus, media, and browser events.
- Keep one behavior per test where practical. A test may have several assertions when they are one observable outcome.
- Name tests as behavior sentences in the team language. File names name the domain.

## Regression tests

A regression test reproduces the old failure first when practical.

- Write or run the test against the pre-fix behavior and observe failure.
- Implement the fix.
- Run the same test and observe pass.
- If pre-fix reproduction is impossible, record why and use the strongest available evidence.

Do not weaken an existing assertion to make the implementation pass. Treat that as a spec conflict and escalate.

## Completion evidence

Report:

- Added or changed test files.
- Behavior claims covered and still uncovered.
- Exact commands run.
- Pass or fail output summary.
- Browser or stack resources opened and closed.
- Any escalation caused by the mock threshold or an invalid stand-in.
