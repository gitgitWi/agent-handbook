---
title: Frontend architecture and performance
when_to_read: planning or reviewing frontend folder structure, import boundaries, bundle size, or StyleX usage
summary:
  - Feature-Sliced Design layers and slices, enforced by Steiger or eslint-plugin-boundaries, not by prose
  - Bundle budgets and first-screen checks run as automated scripts; heavy UI loads through dynamic import()
  - Astryx primitives first, stylex.create with theme tokens, no raw string className outside an allowlist
---

# Frontend architecture and performance

## Structure — Feature-Sliced Design

Use [Feature-Sliced Design](https://feature-sliced.design/) (FSD): layers `app` → `pages` → `widgets` → `features` → `entities` → `shared`, slices inside `pages` through `entities` with a Public API `index.ts` per slice, and a Public API per segment in `shared`.

Enforce boundaries with a linter. Do not write prose rules for a boundary a linter can check.

- [Steiger](https://github.com/feature-sliced/steiger): install `steiger` and `@feature-sliced/steiger-plugin`, then run `npx steiger ./src` in CI and in the pre-merge gate. Add `--fail-on-warnings` so warnings fail CI.
- `eslint-plugin-boundaries`: configure layer direction, cross-slice import blocking, and Public API-only imports where the project already runs ESLint.
- A boundary violation is a lint failure. Fix the import or record an explicit lint exception with a reason; do not add a comment that explains the violation.

Rules no linter checks:

- Route files stay thin. They compose page or widget modules and hold no feature logic.
- Move code to `shared` on second use, not before.
- Import `shared` by segment subpath. Do not create a root `shared/index.ts` barrel.
- Never re-export server-only modules from a client Public API. Keep them in a `server` segment.
- Do not statically re-export deferred screens, dialogs, or heavy panels from a Public API. Expose them as `export const loadX = () => import("./X")` or a `LazyChunk` wrapper.

## Bundle budgets

Measure first-screen static JavaScript (root entry plus initial route static preloads, gzip) with an automated check: `size-limit` or the project's build budget script. A failed budget fails CI.

- Embed widget, webview, SDK: below 80–100 KB gzip.
- Consumer web or content portal: below 130–170 KB gzip.
- Business SPA or SSR dashboard: below 200–250 KB gzip, plus a per-PR incremental cap where a baseline exists.
- Above 350 KB gzip blocks merge until bundle analysis and de-hoisting are complete.

Run `npx react-doctor@latest --verbose --scope changed` for changed React code.

## Chunking

- Load libraries above about 30 KB raw that the first screen does not need through dynamic `import()`.
- Do not split modules already imported by the first screen into extra preload chunks without a measured reason.
- Never statically import large JSON, animation data, or rarely used media.
- For UI that must open fast after first interaction, use `LazyChunk` plus `useIdlePreload`: preload in idle time after `load`.
- On a budget regression, inspect the chunk graph and de-hoist the offending module.

## StyleX and Astryx

- Use Astryx primitives first. Write a local component only where no fitting part exists. Do not replace an Astryx part only to save bytes.
- Define styles with `stylex.create` beside the component, using theme tokens for color and font size.
- Load heavy overlays (dialogs, calendars, popovers) through dynamic `import()`.
- No raw string `className` outside an explicit third-party allowlist.
