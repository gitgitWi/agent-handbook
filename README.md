# agent-handbook

Portable handbook for working with coding agents: standing guides, invokable skills, stack-specific local contracts, orchestration roles, and small zero-coupling tools. It is a public core distilled from real use, not a mirror of a workplace repository.

## Three-layer architecture

- **Guides** — durable portable rules in `guides/`: writing, Mermaid, prompting, commits, formatting, React style, frontend architecture, testing, and multi-agent workflow.
- **Skills** — invokable workflows in `skills/`:
  - `skills/global/` for workflow skills useful across repositories.
  - `skills/local/` for stack-specific contracts copied or linked into a project only when that stack is present.
- **Operations** — `orchestration/` for portable multi-agent roles and harness separation, plus `tools/` for small executable contracts that do not depend on a private control plane.

## End-to-end pipeline

```text
settle-spec
  → planner
    → spec-verify six-step loop when stateful rules require it
  → develop
  → verify
  → review
  → pr-writer / code-review-brief / review-triage
```

Formal verification is not decorative. When triggered, the loop is:

```text
design document → fresh-context design review → Human Review 1
→ TLA+/TLC + non-vacuity + Lean proof obligations + replay mapping
→ fresh-context model review → Human Review 2
```

Visual references:

- [guides/multi-agent-workflow.md](./guides/multi-agent-workflow.md) — execution flowchart, task lifecycle statechart, and skill/role artifact ERD.
- [orchestration/README.md](./orchestration/README.md) — role ownership and protocol class diagram.

## Install

### 1. Canonical clone and local links

Clone the public core:

```bash
git clone https://github.com/gitgitWi/agent-handbook.git ~/Codes/personal/agent-handbook
cd ~/Codes/personal/agent-handbook
```

Link global skills and tools into your own harness directories:

```bash
./scripts/handbook-link global
```

This links:

- `skills/global/*` into `$HOME/.agents/skills/` and `$HOME/.claude/skills/`, plus other requested or existing harness skill directories.
- `tools/*` and `scripts/handbook-link` into `$HOME/.local/bin/`.
- `$HOME/.agent-handbook` to the canonical clone.

If `$HOME/.agent-handbook-private/skills/global/` exists, those private global skills overlay the public set using the same no-data-loss safety rules.

Use a stack contract inside one project:

```bash
handbook-link use dev-react-web --dir /path/to/project
```

That command:

- Resolves transitive `extends:` frontmatter, so `dev-react-web` also links `dev-ts`.
- Links into both `.claude/skills/` and `.agents/skills/` inside the project.
- Adds shared `info/exclude` patterns for those local links, so personal harness wiring does not pollute team pull requests.
- Refuses to overwrite git-tracked paths or real directories.

Remove only handbook-managed links:

```bash
handbook-link use dev-react-web --dir /path/to/project --remove
```

Inspect link health:

```bash
handbook-link doctor
handbook-link doctor --dir /path/to/project
```

### 2. Claude plugin marketplace

`.claude-plugin/` describes this repository as a Claude plugin marketplace containing global workflow skills only. Stack-specific `skills/local/*` are intentionally not plugin-global; install those per repository with `handbook-link use <dev-stack>`.

Do not double-activate the same global skills through both the plugin marketplace and local symlinks unless you deliberately want duplicate skill surfaces. Pick one activation path per harness.

### 3. Context-budget control

Some skills are reference material or manual workflows rather than automatic behavior. Use harness support such as `disable-model-invocation: true` or `skillOverrides` for path-read skills like `statechart` when automatic invocation would waste context or run at the wrong time.

## Star topology

The public `agent-handbook` is the core. It is deliberately small and portable.

Around it:

- `agent-handbook-private` can hold personal private overlays.
- A workplace overlay can hold company-specific repositories, commands, and decision history.
- Individual projects can link only the stack skills they need.

This keeps private operational detail out of the public core while letting each project reuse the same contracts.

## Skills

Global workflow skills:

- `write-for-human` — write a document a person can act on.
- `settle-spec` — brief the understood intent, then lock decisions and done-when in `intent.md`.
- `planner` — write approved `spec.md` and executable `plan.md`.
- `test-writer` — place behavior-first tests at the correct level.
- `pr-writer` — write a reviewable diagram-first PR body.
- `spec-verify` — formal verification for stateful rules.
- `statechart` — extract and render statecharts.
- `code-review-brief` — prepare independent review material.
- `review-triage` — turn review feedback into ordered fixes.

Local stack skills:

- `dev-ts`
- `dev-react-web`
- `dev-react-native`
- `dev-go`
- `dev-rust`
- `dev-kotlin-spring`
- `dev-python`
- `dev-container-k8s`

## Guides

- `writing-style` — tone, language, structure, tables, line breaks.
- `mermaid` — diagram choice, sequence failure branches, colors, render validation.
- `prompting` — model-family prompting principles and executor prompt shape.
- `react-code-style` — lint-first enforcement plus portable React and TypeScript rules.
- `commit-conventions` — atomic Conventional Commits and delivery hygiene.
- `formatting` — oxfmt and prek formatting.
- `frontend-architecture` — Feature-Sliced Design with Steiger or lint enforcement, automated bundle budgets, concise StyleX and Astryx rules.
- `testing` — enforcement hierarchy, behavior-first tests, stand-ins, e2e cadence, cleanup.
- `multi-agent-workflow` — lanes, ownership, independent verification, capability tiers.

## Orchestration and tools

`orchestration/` contains:

- Portable role contracts for leader, planner, developer, reviewer, foreman, and modeler.
- Messaging, reporting, and practical-judgment protocol.
- Harness adapter examples for Paseo-like and Herdr-like runtimes.
- An example abstract-tier model roster.

`tools/` contains six executable utilities:

- `mermaid-check`
- `md-table-to-list`
- `commit-check`
- `test-inventory`
- `spec-verify`
- `doc-lint`

`scripts/handbook-link` installs and removes handbook links without modifying team-tracked project files.

## License

[MIT](./LICENSE)
