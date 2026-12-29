---
title: Formatting — oxfmt and prek
when_to_read: before the first commit in this repository, or when formatting hooks fail
summary:
  - prek installs pre-commit hooks; oxfmt formats staged files
  - Format skills, guides, cursor hooks, orchestration metadata, and plugin metadata
  - Templates and statechart scripts are intentionally excluded
---

# Formatting — oxfmt and prek

This repository uses **oxfmt** for formatting and **prek** for Git hooks. It does not use Husky.

## Scope

Formatted on commit:

- `skills/`
- `guides/`
- `orchestration/`
- `.claude-plugin/`
- `.cursor/`
- `scripts/hooks/`
- `AGENTS.md`, `README.md`, `package.json`, `.oxfmtrc.jsonc`, `.pre-commit-config.yaml`

Excluded:

- `references/**` because upstream mirrors must stay verbatim.
- `skills/global/write-for-human/templates/**` because templates are intentionally fill-in shapes.
- `skills/global/statechart/scripts/**` because those files are copied byte-identically from upstream.
- `cli/target/**` because it holds Cargo build output.
- Dependency and lockfile paths.

Rust code in `cli/` is formatted by `cargo fmt --manifest-path cli/Cargo.toml`, not oxfmt.

## Markdown and tables

- Prefer lists over tables in authored Markdown.
- `oxfmt` honors `<!-- prettier-ignore -->` above a Markdown table (verified with a misaligned two-column table: the ignored table stays byte-identical while an unignored table is aligned).
- Use the ignore comment only for the rare table that must preserve a visual shape, such as the PR screenshot comparison. Do not use it to keep avoidable wide tables.

## Commands

```bash
pnpm fmt
pnpm fmt:check
```

Keep `package.json` `fmt` and `fmt:check` aligned with the active top-level directories in this repository.

## Hook setup

```bash
pnpm install
command -v prek >/dev/null && prek install --install-hooks
```

If a hook fails, run `pnpm fmt` on the same paths, inspect the diff, and commit the formatting result separately when it is unrelated to the behavior change.
