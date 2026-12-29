---
title: React and TypeScript code style
when_to_read: writing or reviewing React or TypeScript in a project that adopts this handbook
summary:
  - Enforce with TypeScript strict and ESLint or Oxlint rules first; prose covers only what tools do not check
  - Seven portable rules for new code and files already being touched; arrows by default, with five function-declaration exceptions
  - Platform differences belong in the consuming project, not in these rules
---

# React and TypeScript code style

These rules apply to new code and to files migrated as they are touched. Do not rewrite a legacy file only for style.

## Enforcement first

Enforcement order: type system → linter/formatter → executable test → doc. If a tool can enforce a rule, configure the tool and do not restate the rule in docs or code comments.

- TypeScript: `strict` on.
- ESLint or Oxlint: `max-depth: 2` (rule 2), `max-params: 2` (rule 4; in ESLint use `@typescript-eslint/max-params` so a `this` parameter does not count), `unicorn/no-null` (rule 5; suppress inline with a reason at external-API call sites).
- The formatter owns layout. Do not argue layout in review.

Rules 2, 4, and 5 are lint-enforced and stay as short pointers. Rules 1, 3, 6, and 7 are prose-only because tools do not check them directly.

## 1. Early return and guard clauses

Reject invalid state at the top of a function. Do not wrap the whole body in an `if` or `try`.

## 2. Maximum two levels of nesting

Enforced by `max-depth`. Extract a named helper beyond two levels.

## 3. Arrow functions by default

Use arrow functions for utility, helper, and factory functions. Reserve the `function` keyword for exactly these cases:

- React components — `export function LoginForm() { … }`
- Generators — `function* paginate() { … }`
- Custom hooks — `export function useSessionTimer() { … }`
- TypeScript overload signatures and their implementation.
- Functions that use `this`, because an arrow function does not bind its own `this`.

## 4. Object parameters for three or more arguments

Enforced by `max-params`. Use one object argument with a named type.

## 5. Prefer `undefined` over `null`

Enforced by `unicorn/no-null`. Use `null` only where an external API or platform type requires it.

## 6. Array methods over loops

Prefer `map`, `filter`, `find`, `some`, `every`, and `reduce` over `for`. Use `for` when an array method cannot express the logic cleanly, such as sequential `await` or per-item cleanup.

## 7. `as const` for literal types

Apply `as const` to constant object and array literals when literal types are intended.

## Platform deltas

Timers, `RefObject` nullability, package export boundaries, styling extraction, and similar runtime choices differ by project on purpose. Document those deltas in the consuming project. Do not override the seven rules to hide a platform difference.
