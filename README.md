# agent-handbook

Portable handbook for working with coding agents: standing guides, invokable skills, stack-specific local contracts, orchestration roles, and one zero-coupling CLI (`ap`). It is a public core distilled from real use, not a mirror of a workplace repository.

## Three-layer architecture

- **Guides** — durable portable rules in `guides/`: writing, Mermaid, prompting, commits, formatting, React style, frontend architecture, testing, and multi-agent workflow.
- **Skills** — invokable workflows in `skills/`:
  - `skills/global/` for workflow skills useful across repositories.
  - `skills/local/` for stack-specific contracts copied or linked into a project only when that stack is present.
- **Operations** — `orchestration/` for portable multi-agent roles and harness separation, plus the `ap` CLI in `cli/` for executable contracts that do not depend on a private control plane.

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

`ap` (agent-playbook) is the handbook CLI binary. It is a Rust crate in `cli/` and needs a Rust toolchain (`cargo`) to build. The repository keeps its current name; `ap` is only the binary name.

### 1. Claude Code plugin

```text
/plugin marketplace add gitgitWi/agent-handbook
/plugin install handbook@agent-handbook
```

What this installs:

- The nine global workflow skills from `skills/global/`. Stack-specific `skills/local/*` never load into global context.
- A `SessionStart` hook that runs `scripts/ensure-ap.sh`.

What `scripts/ensure-ap.sh` does on each session start:

- Fast path: when `${XDG_DATA_HOME:-$HOME/.local/share}/agent-playbook/ap.version` matches the `cli/Cargo.toml` version plus the plugin root, and `$HOME/.local/bin/ap` exists, it exits silently. The plugin root carries the plugin version, so each plugin update reinstalls once.
- Otherwise it runs `cargo install --path <plugin>/cli --root "$HOME/.local" --locked --force` with `--target-dir` under `${CLAUDE_PLUGIN_DATA}` (or the data directory above), so build output stays out of the plugin cache and later builds are incremental.
- It records the plugin root in `agent-playbook/ap.root`, so `ap link use` finds `skills/local/` without a clone.
- When `cargo` is missing or the build fails, it shows one `systemMessage` notice with the manual command and exits 0. It never blocks a session.

The bootstrap is a `SessionStart` hook, not an npm `postinstall` script, because Claude Code installs plugins with `--ignore-scripts`, so package lifecycle scripts never run.

Add stack contracts per project after the plugin install:

```bash
ap link use dev-react-web --dir /path/to/project
```

The plugin cache directory changes on each plugin update, so links made from it break after an update. Run `ap link doctor`, then repeat the `ap link use` command. `ap link global` from a plugin root does not create `$HOME/.agent-handbook` and skips `$HOME/.claude/skills`, because the plugin already provides those skills.

### 2. Canonical clone and local links

Use this path for other harnesses (Codex, Cursor, Devin, Antigravity), or when you want to edit the handbook.

```bash
git clone https://github.com/gitgitWi/agent-handbook.git ~/Codes/personal/agent-handbook
cd ~/Codes/personal/agent-handbook
cargo build --release --manifest-path cli/Cargo.toml
./cli/target/release/ap link global
```

`ap link global` links:

- `skills/global/*` into `$HOME/.agents/skills/` and `$HOME/.claude/skills/`, plus other requested (`--harnesses codex,cursor,devin,antigravity`) or existing harness skill directories.
- The running `ap` binary into `$HOME/.local/bin/ap`. A later `cargo build --release` updates it in place.
- `$HOME/.agent-handbook` to the canonical clone.

It also removes broken `$HOME/.local/bin` links left by the retired `tools/*` scripts. Use `--dry-run` to preview. A real file or directory in the way is skipped with a warning; `--force` backs it up and replaces it.

If `$HOME/.agent-handbook-private/skills/global/` exists, those private global skills overlay the public set using the same no-data-loss safety rules.

`ap link` finds the handbook root in this order: `--root`, `$AGENT_PLAYBOOK_ROOT`, the clone that holds the running binary (`<clone>/cli/target/...`), `$HOME/.agent-handbook` (ignored when it points into a plugin cache), the plugin root recorded by `scripts/ensure-ap.sh`, then the current directory.

Use a stack contract inside one project:

```bash
ap link use dev-react-web --dir /path/to/project
```

That command:

- Resolves transitive `extends:` frontmatter, so `dev-react-web` also links `dev-ts`.
- Links into both `.claude/skills/` and `.agents/skills/` inside the project.
- Adds shared `info/exclude` patterns for those local links, so personal harness wiring does not pollute team pull requests. `--no-exclude` skips this.
- Refuses to overwrite git-tracked paths or real directories.

Remove only handbook-managed links:

```bash
ap link use dev-react-web --dir /path/to/project --remove
```

Inspect link health:

```bash
ap link doctor
ap link doctor --dir /path/to/project
```

Do not add this handbook to a project as a `git submodule`. Agent skills and `ap` resolve from one canonical location per machine; a submodule pins a separate stale copy in each repository and needs its own build per checkout.

Do not double-activate the same global skills through both the plugin and `ap link global` unless you deliberately want duplicate skill surfaces. Pick one activation path per harness; `ap link global --no-claude` links the other harnesses only.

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

## Orchestration and the ap CLI

`orchestration/` contains:

- Portable role contracts for leader, planner, developer, reviewer, foreman, and modeler.
- Messaging, reporting, and practical-judgment protocol.
- Harness adapter examples for Paseo-like and Herdr-like runtimes.
- An example abstract-tier model roster.

`ap` subcommands (run `ap <subcommand> --help` for flags and exit codes):

- `ap doc-lint` — Markdown tables with 2+ columns, minor model version pins, legacy duplicate-language references, and a custom `--leak-regex`. Scans files in parallel.
- `ap table-to-list` — rewrite Markdown tables with 2+ columns as nested bullet lists.
- `ap commit-check` — Conventional Commit contract for `<base>..HEAD` or one `--msg` file.
- `ap test-inventory` — every test at a git ref for TS/JS, Python, Kotlin/Java, and Rust, read with `git show`.
- `ap mermaid-check` — render Mermaid blocks in parallel with the official Mermaid CLI.
- `ap spec-verify` — TLC configurations (tla-ts by default, JVM TLC optional) and Lean builds against `expected.json`.
- `ap link` — `global`, `use`, and `doctor` for skill links without modifying team-tracked project files.

Exit codes are shared: 0 success, 1 findings, 2 bad usage, 3 missing tool (`spec-verify`).

Rust gates for `cli/`:

```bash
cargo fmt --manifest-path cli/Cargo.toml --check
cargo clippy --manifest-path cli/Cargo.toml --workspace --all-targets -- -D warnings
cargo test --manifest-path cli/Cargo.toml --workspace
```

## License

[MIT](./LICENSE)
