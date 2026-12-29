---
name: spec-verify
description: Formal verification workflow for stateful rules. Use when a spec is security-sensitive, shared across features, or involves ordering, concurrency, retry, rollback, or cross-boundary state. Runs a six-step design → review → human approval → TLA+/TLC + Lean 4 + replay → review → human approval loop.
---

# spec-verify

Formal verification is a design-validation workflow, not a badge. The goal is to find the state-machine mistake before implementation or to prove the rule under explicit assumptions.

## Trigger

Use this skill when a planner marks `spec-verify: 대상 — <scope>`, or when the work has any of these properties:

- Authentication, authorization, ownership, sessions, tokens, secrets, payments, or irreversible data change.
- A rule shared across features.
- Ordering, concurrency, retry, rollback, cancellation, or recovery.
- State crossing requests, tabs, processes, services, or deploy versions.

If it does not apply, the planner must write `spec-verify: 대상 없음 — <reason>`.

## Roles

Use abstract capability tiers:

- Agent A — `frontier` for abstraction, invariant choice, theorem shape, design authorship, and result interpretation.
- Agent B — `cross-check` in fresh context. Prefer a different vendor or model family when available.
- Workers — `balanced` for bounded code search, proof completion, counterexample minimization, and reproducibility checks.

Do not let reviewer B rely on A's summary. B reads the actual design, code, model, configuration, and proof artifacts.

## Six-step loop

```text
1 design document
  A writes the design document before formalization:
    actors, state, actions, ordering assumptions, omissions, security or policy claims,
    expected results, non-vacuity plan, and implementation trace points.

2 fresh-context design review
  B compares the design document with the actual code and spec.
  B attacks missing states, impossible ordering assumptions, hidden shared state,
  omitted deploy skew, and abstraction choices.
  A revises. Repeat only when B found a material mismatch.

3 human review 1
  A human approves the design direction before formalization.
  The review packet includes decisions, alternatives, explicit omissions, and expected results.

4 formal model and evidence
  A writes:
    TLA+ spec and TLC configuration.
    Safety and liveness claims.
    Non-vacuity checks.
    Lean 4 definitions and unbounded proof obligations where the rule needs them.
    Replay tests or trace mappings where feasible.
  Balanced workers may fill proofs or search code, but A owns abstraction and interpretation.

5 fresh-context model review
  B checks fidelity:
    every important implementation state is represented or explicitly omitted;
    every model action traces to a real transition;
    every claim is interpreted correctly;
    no vacuous pass is treated as evidence;
    proof assumptions are visible;
    counterexamples are minimized and reproduced where feasible.

6 human review 2
  A human reviews the result and decision cards:
    verified claims, assumptions, counterexamples, unresolved proof obligations,
    implementation mismatches, and follow-up actions.
```

## Model checkers

- [tla-ts](https://github.com/aidenybai/tla-ts): JavaScript/TypeScript TLA+ checker without a JVM; default engine of `ap spec-verify`. It runs `$TLA_TS`, else `tla` on `PATH`, else `npx -y tla@0.0.35`, and exits 3 when none is available.
- JVM TLC: run `ap spec-verify --engine jvm` with `TLA2TOOLS` and `JAVA`, or mise-pinned `tla2tools@1.7.4` and `java@temurin-25`.
- [react-tla](https://github.com/kitten/react-tla): TLA+-style model checking for React and TypeScript UI state logic.

`ap spec-verify` compares each TLC outcome with `expected.json` (`OK`, `CHANGED`, `NEW`, `ERROR`, `MISSING`), runs configs in parallel (`--jobs`, default 4), and builds Lean directories with `--lean`. Exit: 0 all matched, 1 mismatch, 2 usage or no specs, 3 missing tool.

## Non-vacuity

A passing property is not evidence unless the model can reach the interesting state.

- Add reachability or witness checks for every important safety and liveness claim.
- If a claim is vacuously true, fix the model or record the claim as unproven.
- Never use a successful checker exit alone as completion evidence.

## Lean 4 expectations

Lean is for unbounded rules that finite-state checking cannot establish.

- Keep definitions close to the design document.
- Separate assumptions, theorem statement, and proof.
- Record the Lean toolchain and exact build command.
- Rebuild delegated proof artifacts independently.
- Inspect generated proof files, axioms, assumptions, and `sorry` or placeholder equivalents. An unaudited proof is not verified.

## Replay tests

Where feasible, map model states and actions to implementation observations.

- Use logs, traces, API calls, database state, or browser state.
- Replay minimized counterexamples against the implementation.
- Record whether the implementation reproduces, rejects, or cannot express the trace.

## Output contract

The final report contains:

- Scope and design-document path.
- TLA+ files, TLC configuration, command, environment, result, and runtime.
- Non-vacuity evidence.
- Lean files, toolchain, command, result, assumptions, and audit result.
- Replay method and result where applicable.
- Counterexamples and minimized traces.
- Human decision points 1 and 2.
- Unproven claims and follow-up actions.

For benchmark and sizing guidance, see [references/spec-verify-notes.md](../../../references/spec-verify-notes.md).
