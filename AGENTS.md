# AGENTS.md

Router for agents working in or with this handbook. Prefer the linked file over expanding rules here.

## Standing guides

- [guides/writing-style.md](./guides/writing-style.md) — tone, language, view selection, no wide tables, no hard wrapping.
- [guides/mermaid.md](./guides/mermaid.md) — diagram choice, sequence failure branches, terminal colors, render validation.
- [guides/prompting.md](./guides/prompting.md) — model-family prompting principles, abstract capability tiers, executor prompt shape.
- [guides/react-code-style.md](./guides/react-code-style.md) — lint-first enforcement plus seven portable React and TypeScript rules.
- [guides/commit-conventions.md](./guides/commit-conventions.md) — atomic Conventional Commits, message cap, delivery hygiene.
- [guides/formatting.md](./guides/formatting.md) — prek and oxfmt setup, scope, exclusions.
- [guides/frontend-architecture.md](./guides/frontend-architecture.md) — Feature-Sliced Design enforced by Steiger or eslint-plugin-boundaries, automated bundle budgets, concise StyleX and Astryx rules.
- [guides/testing.md](./guides/testing.md) — enforcement hierarchy, behavior-first tests, stand-ins, e2e cadence, resource cleanup.
- [guides/multi-agent-workflow.md](./guides/multi-agent-workflow.md) — pipeline, lanes, isolation, verification, formal-verification gate.

## Skills

Canonical global bodies live in `skills/global/<name>`. Repo-local `.agents/skills/` and `.claude/skills/` entries are symlinks for the nine global skills.

- [write-for-human](./skills/global/write-for-human/SKILL.md) — human-facing documents.
- [settle-spec](./skills/global/settle-spec/SKILL.md) — brief the understood intent, get confirmation, and record it in `intent.md` before work.
- [planner](./skills/global/planner/SKILL.md) — two-pass `spec.md` then `plan.md`.
- [test-writer](./skills/global/test-writer/SKILL.md) — behavior-first test placement and evidence.
- [pr-writer](./skills/global/pr-writer/SKILL.md) — reviewable PR title and body.
- [spec-verify](./skills/global/spec-verify/SKILL.md) — TLA+, TLC, Lean 4, non-vacuity, replay workflow.
- [statechart](./skills/global/statechart/SKILL.md) — statechart extraction and rendering workflow.
- [code-review-brief](./skills/global/code-review-brief/SKILL.md) — prepare independent review material.
- [review-triage](./skills/global/review-triage/SKILL.md) — classify PR feedback and turn it into approved fixes.

Local stack contracts live in `skills/local/` and are linked per project with `scripts/handbook-link use`:

- `dev-ts`
- `dev-react-web`
- `dev-react-native`
- `dev-go`
- `dev-rust`
- `dev-kotlin-spring`
- `dev-python`
- `dev-container-k8s`

## Orchestration

- [orchestration/README.md](./orchestration/README.md) — role and lens map, boot contract, contract-versus-harness separation.
- [orchestration/models.example.md](./orchestration/models.example.md) — abstract capability-tier roster shape.
- [orchestration/roles/](./orchestration/roles/) — leader, planner, developer, reviewer, foreman, modeler.
- [orchestration/protocol/](./orchestration/protocol/) — messaging, reporting, stop-overthinking.
- [orchestration/harness/](./orchestration/harness/) — harness adapter shape and examples.

## Tools

Executables in `tools/`:

- `mermaid-check`
- `md-table-to-list`
- `commit-check`
- `test-inventory`
- `spec-verify`
- `doc-lint`

Link installer:

- `scripts/handbook-link` — install global skills and tools, link local stack contracts into a project, remove handbook-managed links, diagnose broken symlinks.

## Imperatives

1. No hard wrapping for column width.
2. Write plainly — no mannered prose.
3. Show structure; do not narrate it.
4. Write task documents once in the user or team language; never maintain a translated duplicate.
5. Use abstract capability tiers in durable guidance; do not pin minor model versions.
6. Before starting a task, brief the user on the intent you understood and record the confirmed version in `intent.md` — [settle-spec](./skills/global/settle-spec/SKILL.md).
7. Before commit, run prek and oxfmt on in-scope paths — [guides/formatting.md](./guides/formatting.md).
