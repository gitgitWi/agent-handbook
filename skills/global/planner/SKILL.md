---
name: planner
description: Two-pass implementation planner. Use when a settled intent needs an implementable plan. First pass writes spec.md for human approval; second pass writes plan.md with slices, quantitative completion criteria, baselines, and commands.
---

# planner

Plan in two passes. Do not write implementation before the human approves `spec.md`.

## Language contract

Write `spec.md` and `plan.md` once in the user or team language. Never maintain a translated duplicate. Retired shapes are language-suffixed plan or task copies. A separate task-list file is also retired; slice detail belongs in `plan.md`.

## Pass 1 — `spec.md` for approval

Write `spec.md` with these sections:

- `§1 결정`
  - Decisions the user must make: recommendation, alternatives, tradeoffs.
  - `에이전트가 정한 것`: technical choices the agent can own, with reason.
  - `기술 선택`: libraries, platform APIs, compatibility boundaries, and why the simplest choice wins or loses.
- `§2 바뀌는 스펙`
  - Observable behavior before and after.
  - Cover 정상, 경계, 실패 branches explicitly.
  - State what does not change.
- `§3 로직·상태`
  - State ownership, transitions, retries, rollback, concurrency, persistence, and external calls.
  - Use a diagram or pseudocode only when it carries information prose cannot.
- `§4 변경 파일`
  - Shallow file tree with `[ADD]`, `[MODIFY]`, `[DELETE]`.
  - Keep it honest; do not invent broad rewrites.
- `§5 영향 범위`
  - Users, API consumers, data, deployment, observability, security, privacy, and rollback.

End pass 1 by asking for approval. Do not proceed on silence unless the orchestrating role explicitly grants that authority.

## Pass 2 — `plan.md` after approval

Write `plan.md` with:

- Goal and approved scope.
- Slice list. Each slice has one purpose, owning writer, inputs, outputs, and dependencies.
- Quantitative completion criteria. Cover at least 85% of behavior claims with measurable checks.
- For every criterion, include baseline and command where applicable:
  - test name or file plus expected result.
  - command plus expected exit code.
  - browser observation plus exact page state.
  - metric plus baseline, threshold, and measurement method.
- Files expected to change per slice.
- Verification owner and evidence destination.
- Risks, open questions, rollback notes.
- Rejected alternatives and why.

A completion criterion must not say “works”, “looks correct”, or “handles errors”. If human judgment is required, name the human judgment gate separately.

## Formal verification trigger

Every planner pass must explicitly decide whether formal verification applies.

Use formal verification when the spec is security-sensitive or shared across features, or when ordering, concurrency, retry, rollback, or state crosses requests, tabs, processes, or services.

Write one explicit line in `spec.md` and `plan.md`:

- `spec-verify: 대상 — <scope>` when it applies.
- `spec-verify: 대상 없음 — <reason>` when it does not.

When it applies, use [spec-verify](../spec-verify/SKILL.md). The trigger decision is mandatory even when the answer is no.

## Planning rules

- Plan the smallest slice that can be verified independently.
- Keep product behavior separate from deploy configuration unless they are inseparable.
- Do not use file count as the only size measure. Blast radius matters more.
- Prefer direct evidence over confidence language.
- Keep facts and decisions traceable to `intent.md`, repository inspection, or user answers.
- Do not copy private repository links into portable planning templates.
