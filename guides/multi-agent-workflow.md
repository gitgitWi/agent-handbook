---
title: Multi-agent workflow
when_to_read: designing or running a multi-agent implementation pipeline
summary:
  - Pipeline intent to spec to plan to develop to verify to review to PR
  - Choose S/M/L lanes by shape and blast radius, not by file count alone
  - Isolate writers, verify independently, and use abstract capability tiers
---

# Multi-agent workflow

## Pipeline

```text
intent → spec → plan → develop → verify → review → PR
```

- Every task starts with an intent briefing: the agent states what it understood, the user confirms or corrects it, and only then does work start. See [settle-spec](../skills/global/settle-spec/SKILL.md).
- `intent.md` records problem, outcome, scope, done-when, open questions, and decisions once in the user or team language.
- `spec.md` records observable behavior and decisions for approval.
- `plan.md` records slices, facts, quantitative completion criteria, and rejected alternatives.
- Development happens slice by slice.
- Verification is independent of implementation.
- Review happens in fresh context, with lenses matched to risk.
- The PR is the durable package of commits, evidence, limitations, and decisions.

## Lanes

Choose by shape, not file count alone.

- **S** — trivial and local; no contract, security, rendered-output, or shared-state impact. One implementer can carry it.
- **M** — bounded design judgment; a planner may separate spec and implementation.
- **L** — cross-module, new architecture, large blast radius, or any trigger below.

Blast-radius triggers:

- Authentication, authorization, sessions, tokens, secrets, payments.
- Database migrations, backfills, public API contracts, event shapes.
- Shared state or a new module boundary.
- Deploy, CI, container, or infrastructure configuration.
- Concurrent ordering, retries, rollback, or state machines across requests, tabs, processes, or services.

## Ownership and isolation

- One writer owns one worktree or workspace. Never let two writers edit the same checkout concurrently.
- A coordinator may dispatch work but does not silently rewrite a worker's branch.
- A foreman is a sub-coordinator for one bounded package. It may fan out small workers, gather evidence, and report upward, but it does not replace independent verification.
- Every agent writes only inside its assigned workspace and task directory unless its role explicitly says otherwise.

## Capability tiers

Use abstract tiers rather than minor model versions.

- `frontier` — intent clarification, abstraction selection, hard planning, final judgment, high-risk review.
- `balanced` — ordinary implementation, bounded search, proof completion, mechanical verification.
- `fast` — cheap fan-out, summaries, classification, mechanical transforms.
- `cross-check` — independent review in fresh context; preferably a different vendor or model family when independence matters.

Set effort separately: `medium`, `high`, `xhigh`.

## Verification and review

- The Leader or verifier independently checks the worker's claims. “Passed” is a verifier decision, not a worker assertion.
- Use fresh-context review lenses: plan, quality, security, browser, evidence, or domain-specific lenses.
- Cross-vendor review matters when independent judgment is part of the evidence. Do not treat a same-family review as cross-vendor.
- A review must verify exact files, symbols, commands, and outputs. A report without evidence is incomplete.
- Rework returns to the smallest capable writer; verification happens again after behavior changes.

## Formal verification gate

Use formal verification when a stateful rule is security-sensitive or shared across features, or when an M/L spec has ordering, concurrency, retry, rollback, or cross-boundary state.

Six-step loop:

```text
1 design document    author A writes rules, actors, state, actions, omissions, policies, expected results, non-vacuity plan
2 design review      reviewer B checks the document against code in fresh context; A revises
3 human review 1     a person approves the design direction before formalization
4 model              A writes TLA+ and TLC configs, non-vacuity checks, Lean 4 proof obligations, and replay tests where feasible
5 model review       B checks model fidelity, result interpretation, and vacuity
6 human review 2     a person reviews results and decision cards
```

Use `frontier` for abstraction and theorem-shape decisions, `cross-check` for independent review, and `balanced` for proof completion or bounded code search. Rebuild and audit delegated proof artifacts independently.

## Deploy configuration discipline

Put deploy, container, CI, or infrastructure behavior in its own slice when it changes. That slice needs explicit evidence: build command, configuration validation, dry run or local run where possible, and rollback notes. Do not hide it inside a product behavior slice.
