---
name: dev-react-web
description: Activate locally when implementing or reviewing a React web feature in the current repository. Extends dev-ts with Feature-Sliced Design boundaries enforced by Steiger or eslint-plugin-boundaries, StyleX and i18n discipline, automated bundle budgets, React Doctor, and browser evidence gates.
extends: dev-ts
---

# dev-react-web

First read and apply [../dev-ts/SKILL.md](../dev-ts/SKILL.md). This file adds the web-specific contract.

## 1. Architecture & Folder Conventions

Follow [guides/frontend-architecture.md](../../../guides/frontend-architecture.md) for Feature-Sliced Design layers, linter-enforced boundaries, budgets, dynamic loading, and StyleX rules.

- Boundaries are lint rules. Run `npx steiger ./src` or the project's `eslint-plugin-boundaries` config; do not restate boundary rules in comments or docs.
- Use `.lazy.tsx` or the repository's established lazy suffix for deferred route or feature UI.
- Name browser pages, stories, or fixtures so rendered output can be checked without guessing which URL or story owns the behavior.
- Do not introduce a new app-level state store or router pattern for one feature unless the approved plan says so.

## 2. Implementation & Code Style

- StyleX and Astryx: follow [guides/frontend-architecture.md](../../../guides/frontend-architecture.md).
- All user-visible strings go through the project's i18n path, including `alt`, `aria-label`, `title`, placeholder, empty-state, loading, and error text.
- Do not hardcode copy in test fixtures when the assertion is about real rendering.
- Test placement: follow the web and React boundary in [guides/testing.md](../../../guides/testing.md). Use MSW or the project's network boundary for ordinary data behavior; use browser tests for browser-owned claims.

## 3. Delivery & Verification

Minimum gates in addition to `dev-ts`:

```text
FSD boundaries      npx steiger ./src or eslint-plugin-boundaries lint → exit 0
gzip entry budget   size-limit or project budget script on production build → exit 0
React Doctor        npx react-doctor@latest --verbose --scope changed → no unresolved high findings
headless e2e        changed specs while working; full suite once before PR when required
```

Browser evidence for rendered-output changes must include quantitative observations:

- Console errors: expected count and actual count.
- Failed network requests: expected count and actual count, excluding documented third-party noise.
- Keyboard access: every affected control reachable by Tab in the intended order.
- Contrast: foreground/background ratio for newly introduced text or state colors where tooling is available.
- Responsive or viewport claims: exact viewport sizes checked.

Do not treat “opened the page” as browser verification. Record page state, interaction, observation, and cleanup.

## Human Reference

For people, not for agents to recite. Inherits the [Google TypeScript Style Guide](https://google.github.io/styleguide/tsguide.html) from `dev-ts`.

- [Feature-Sliced Design](https://feature-sliced.design/)
- [Steiger](https://github.com/feature-sliced/steiger)
