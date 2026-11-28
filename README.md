# agent-handbook

Personal handbook for how I work with coding agents: **skills** (invokable workflows) and **guides** (standing rules). Not a mirror of popular skill packs — practices abstracted from real use, adapted to fit how I work, and published so others can see the method.

Companion (non-public): [agent-handbook-private](https://github.com/gitgitWi/agent-handbook-private).

## Pipeline

```text
settle-spec → planner → develop → verify → code-review-brief → review-triage → PR
                         ▲             │
                         └──── rework ─┘
```

## Install

Clone:

```bash
git clone https://github.com/gitgitWi/agent-handbook.git ~/Codes/personal/agent-handbook
```

In this repository:

- Canonical skill bodies: `skills/global/<name>/`
- Codex and agents path: `.agents/skills/<name>` symlinked to `../../skills/global/<name>`
- Claude Code path: `.claude/skills/<name>` symlinked to `../../skills/global/<name>`

For other projects, symlink or copy the needed `skills/global/*` entries into the harness-specific skill directory. Guides are ordinary Markdown — link them from `AGENTS.md` or `CLAUDE.md`, or read by path. Upstream prompting mirrors live in [references/prompting/](./references/prompting/README.md).

After clone, install format hooks once: [guides/formatting.md](./guides/formatting.md).

## Skills

- [write-for-human](./skills/global/write-for-human/SKILL.md) — document a person will read and act on.
- [settle-spec](./skills/global/settle-spec/SKILL.md) — lock requirements, decisions, and done-when before planning.
- [planner](./skills/global/planner/SKILL.md) — turn settled intent into an approved spec and executable plan.
- [test-writer](./skills/global/test-writer/SKILL.md) — write behavior-first tests at the correct level.
- [pr-writer](./skills/global/pr-writer/SKILL.md) — write a diagram-first, evidence-backed PR body.
- [spec-verify](./skills/global/spec-verify/SKILL.md) — formal verification for stateful rules.
- [statechart](./skills/global/statechart/SKILL.md) — extract and render statecharts.
- [code-review-brief](./skills/global/code-review-brief/SKILL.md) — prepare independent review material.
- [review-triage](./skills/global/review-triage/SKILL.md) — turn accumulated review feedback into ordered fixes.

## Guides

- [writing-style](./guides/writing-style.md) — tone, language, structure, tables, line breaks.
- [mermaid](./guides/mermaid.md) — diagram types, labels, failure branches, render validation.
- [prompting](./guides/prompting.md) — prompting principles and executor prompt shape.
- [react-code-style](./guides/react-code-style.md) — portable React and TypeScript rules.
- [commit-conventions](./guides/commit-conventions.md) — atomic Conventional Commits and delivery.
- [formatting](./guides/formatting.md) — prek and oxfmt formatting.
- [frontend-architecture](./guides/frontend-architecture.md) — frontend structure, bundles, and StyleX discipline.
- [testing](./guides/testing.md) — test levels, stand-ins, e2e cadence, cleanup.
- [multi-agent-workflow](./guides/multi-agent-workflow.md) — multi-agent pipeline, lanes, isolation, and verification.

Router for agents in this repo: [AGENTS.md](./AGENTS.md).

## License

[MIT](./LICENSE)

## References (high level)

- [humanlayer show-me](https://raw.githubusercontent.com/humanlayer/skills/refs/heads/main/plugins/show-me/skills/show-me/SKILL.md) — influenced `write-for-human` views.
- [mattpocock grilling](https://raw.githubusercontent.com/mattpocock/skills/refs/heads/main/skills/productivity/grilling/SKILL.md) and [to-spec](https://github.com/mattpocock/skills) — influenced `settle-spec`.
- [obra/superpowers](https://github.com/obra/superpowers) brainstorming — influenced `settle-spec`.
- Anthropic Claude prompting docs — source material for `guides/prompting.md` mirrors.
