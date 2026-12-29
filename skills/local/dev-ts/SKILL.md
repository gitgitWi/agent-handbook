---
name: dev-ts
description: Activate locally when implementing or reviewing a TypeScript or JavaScript package in the current repository. Covers package-manager discipline, workspace execution, TypeScript code style, and quantitative verification gates.
---

# dev-ts

## 1. Architecture & Folder Conventions

- Read the repository's existing layout before creating folders. Do not impose a new architecture on an established package.
- Use the lockfile and `packageManager` field as the package-manager contract. If `packageManager` pins `pnpm`, use `pnpm`; do not substitute npm or yarn.
- Run workspace commands from the correct workspace scope. Prefer `pnpm --filter <package> <command>` over installing or building the whole monorepo by habit.
- Keep dependency direction explicit. Application code may depend on shared packages; shared packages must not depend on application features.
- Use granular subpath imports where the package exposes them. Do not import a broad barrel when it pulls server-only or heavy browser code into the wrong runtime.
- New scripts belong in the package that owns the behavior. Root scripts are orchestration only.
- React and TypeScript style rules: [guides/react-code-style.md](../../../guides/react-code-style.md).
- Commit rules: [guides/commit-conventions.md](../../../guides/commit-conventions.md).
- Test placement rules: [guides/testing.md](../../../guides/testing.md).

## 2. Implementation & Code Style

- Make the smallest typed change that satisfies the approved slice. Do not broaden types with `any` to silence an error.
- Prefer exact return types and narrow input types at module boundaries.
- Keep module side effects out of utilities. Initialization belongs in an explicit entry point.
- Do not add a dependency when the standard library or an existing project dependency already covers the need.
- If generated code or lockfiles change, include them in the same commit as the source change that caused them.
- Treat typecheck, lint, format, unit, integration, and browser checks as separate evidence. Do not use one green command as a substitute for all of them.

## 3. Delivery & Verification

Report quantitative gates with exact commands and results. Use the repository's script names when they differ.

Minimum gate shape:

```text
typecheck   <package-scoped command> → exit 0
unit tests  <package-scoped command> → exit 0; changed behavior covered
lint        <package-scoped command> → exit 0
format      <package-scoped command> → exit 0
```

Add integration or browser gates when the slice crosses those boundaries. Do not merge with a typecheck or test command skipped because it was slow; either run it or record the human-approved exception.

## Human Reference

For people, not for agents to recite.

- [Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html)
