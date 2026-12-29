---
title: Frontend architecture and performance
when_to_read: planning or reviewing frontend folder structure, route ownership, bundle size, or StyleX usage
summary:
  - Feature-driven folders, thin routes, shared code only on second use
  - Tree-shakeable feature entries with server/client separation and dynamic loaders for deferred UI
  - Measure first-screen JavaScript and defer heavy libraries
---

# Frontend architecture and performance

## Folder structure

Use feature-driven folders. The tree should say what the app does, not which technology each file uses.

- `src/features/<feature>/` holds the feature's components, hooks, browser code, server handlers, types, and tests.
- Route files stay thin. They compose feature modules and contain no feature logic.
- `src/shared/` receives code only when a second feature uses it. Move it on second use, not before.
- `src/ui/` may hold design-system primitives when the project has that boundary.
- Do not create top-level technical silos such as sibling `components/`, `hooks/`, `client/`, and `server/` for the whole app.

Import shared modules by direct subpath. Do not create a root shared barrel unless the project's packaging boundary requires one.

## Feature entry discipline

A feature may expose `features/<feature>/index.ts`, but the entry must stay tree-shakeable.

- Keep server-only modules under `features/<feature>/server/` and expose them through `server/index.ts` or direct server imports.
- Never re-export server-only modules from the client feature entry.
- Do not statically re-export deferred screens, dialogs, popovers, or heavy panels from the feature entry.
- Expose deferred UI as `export const loadX = () => import("./X")` or as a `LazyChunk` wrapper.
- A non-index module must not pass through another module's symbol. Import from the defining module or define a real local abstraction.

## Bundle budgets

Measure the first-screen static JavaScript payload as the union of the root entry and initial route static preloads, gzip-compressed.

- Embed widget, webview, SDK: below 80–100 KB gzip.
- Consumer web or content portal: below 130–170 KB gzip.
- Business SPA or SSR dashboard: below 200–250 KB gzip.
- Above 350 KB gzip is a merge-blocking warning until bundle analysis and de-hoisting are complete.
- For a business dashboard, also enforce a per-PR incremental cap where the project has a baseline.

## Chunking and loading

- Keep first-screen core dependencies together. Do not split modules already imported by the first screen into extra preload chunks without a measured reason.
- Use dynamic `import()` for heavy libraries above about 30 KB raw when they are not needed for the first screen.
- Keep route configuration in `route.tsx`; move heavy route UI into lazy route components or async feature chunks.
- Never statically import large JSON, animation data, or rarely used media.
- Use `LazyChunk` plus `useIdlePreload` for UI that must open fast after the first interaction: load it with `import()`, preload after `load` in idle time, and avoid a visible fallback on first click.
- Avoid top-level side effects in utility modules and components.

## StyleX and Astryx discipline

In a StyleX project:

- Build from Astryx components first when they fit. Do not replace them only to save bytes.
- Write app-local components only where the design system has no fitting part.
- Define styles with `stylex.create` beside the component.
- Use theme variables for font sizes and colors. Do not use raw values that bypass the theme.
- A global stylesheet holds only resets, font faces, and the built theme. It does not hold component classes.
- Do not use string `className` except for an explicit third-party integration allowlist.
- Pay the cost of heavier design-system parts only where the first screen needs them. Put later-opening dialogs, calendars, and popovers behind dynamic loading.

## Pre-merge verification

Before opening or approving a frontend PR:

- Run the production build.
- Measure the first-screen static JavaScript payload and compare it with the baseline.
- Verify forbidden heavy-library strings do not appear in first-screen chunks.
- On regression, inspect the chunk graph and de-hoist the offending module.
