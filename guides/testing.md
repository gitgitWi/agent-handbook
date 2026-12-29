---
title: Testing
when_to_read: writing, reviewing, or planning tests at any level
summary:
  - Enforcement order is type system, linter/formatter, executable test, then doc; turn invariants into runnable tests, not comments
  - Assert behavior, not implementation; place each behavior at the level that can see it
  - Unit mock setup has a fifteen-line escalation threshold; integration and e2e classify stand-ins by kind
  - Run changed e2e tests while working and the full suite once before PR; close only resources you opened
---

# Testing

## Enforcement hierarchy

Enforce a rule at the first level that can hold it: type system → linter/formatter → executable test → doc. A rule enforced at an earlier level is not repeated as doc prose or a code comment.

Turn each of these into a runnable check:

- Behavioral invariant: unit or integration test.
- Regression: a test that failed before the fix.
- Spec line: a test written before implementation (see the last section).
- Architecture or boundary rule: a lint rule (Steiger, `eslint-plugin-boundaries`) or an architecture test.
- Stateful protocol or UI state machine: a model check with `tla-ts` (`tools/spec-verify --engine tla-ts`) or `react-tla` when formal verification applies — [spec-verify](../skills/global/spec-verify/SKILL.md).

A doc or comment keeps only the reason a rule exists and what no tool can check.

## Core rules

1. Assert outputs and externally visible effects: response, stored row, rendered element, sent request. Never assert private methods, internal call order, or internal call counts.
2. Put domain rules in pure functions with pure unit tests. Keep I/O in thin wrappers covered by integration or e2e tests.
3. Each level checks only what it can see. Unit tests check pure logic. Integration tests check one layer with real collaborators or close substitutes. E2e checks what needs a real browser or device.
4. A fake that needs its own tests means the behavior belongs one level up.
5. Test names are behavior sentences in the team's language. File names name the domain, not the task.
6. The expected result must trace to a spec line or a recorded decision.

## Stack boundaries

- Web and React: unit-test pure state and parsing. Do not hand-write large mocks of browser APIs. Use MSW for network boundaries and a small number of browser tests for storage, cookies, navigation, multi-tab behavior, and browser events.
- Mobile and React Native: unit-test parsing, expiry, and pure decisions. Use a thin storage wrapper with an in-memory fake rather than mocking secure storage everywhere.
- Python API: unit-test pure rules. Use an in-process client or direct handler invocation plus SQLite or containers for narrow integration tests.
- Kotlin and Spring: unit-test pure algorithms. Use slice tests or containers for web, persistence, lock, and transaction behavior.
- Go: unit-test pure functions. Use `httptest` and real dependencies in containers. Do not mock types you do not own.
- Rust: unit-test pure logic in-module. Put crate-boundary behavior in `tests/`. Use real dependencies in containers.

Authentication flows lean toward integration and e2e. Unit tests cover only pure token, claim, expiry, URL, and state-building logic.

## Stand-ins

For unit tests, count lines that replace dependency behavior: module mocks, stub configuration, hand-written fakes of external types, and request handlers. Plain test data does not count. More than 15 lines of mock setup is an escalation trigger, not a challenge to write harder.

For integration and e2e, classify rather than count:

Allowed:

- A server outside the boundary, held as a named fake in `test-support/`.
- An environment adapter that bridges a gap in the test runtime and fakes no dependency behavior.
- A browser-owned state value set as input while firing the real event.
- A pass-through recorder that calls the real function and only observes it.
- A small fake for a counterpart outside the repository, following the counterpart's real contract.

Not allowed:

- Faking the module, store, or behavior under test.
- A hand-written browser API when the claim depends on that API.
- A hand-built engine that imitates locks, transactions, scheduling, or query behavior.

Use real containers for races, locks, transactions, and real pipelines. Use maintained fakes only for plain reads and writes where they are proven.

## Escalation

When a unit test needs more than 15 lines of mock setup, or an integration or e2e test needs a disallowed stand-in, stop and escalate with both options sized:

- Refactor: extract the logic into a pure function and unit-test it; keep the wrapper thin.
- Move up: write the integration or e2e test and name what it needs to run.

Do not write the long mock while waiting.

## E2e cadence

- Run headless by default. Use headed mode only when a human asks or the claim depends on behavior headless mode can differ on.
- While working, run only changed tests or the relevant spec file. Reuse the running stack and rebuild only inputs that changed.
- Once before the PR, and before each later behavior-changing push, run the full suite against a stack built from the final HEAD. Save that log as PR evidence.
- A verifier uses that full-run log; it does not rerun the full suite for every slice.

## Resource cleanup

Every browser, tab, server, container, and stack opened by an agent closes when its check is done.

- Close the browser object in `finally`, not only the page.
- Close only tabs and sessions you opened.
- Stop only your own process id or a process bound to your own port.
- Never `pkill` by process name.
- A reusable heavy stack may stay up only when the project explicitly allows it; browsers still close after every check, and the stack stops at the end of the task or day.

## Tests written before implementation

A test written before implementation is executable spec. Implementation may remove an expected-failure marker when the behavior passes and may move the test to the right level with the same claim. Changing what the test asserts, deleting it, weakening it, widening a tolerance, or adding a skip requires a recorded spec decision first.
