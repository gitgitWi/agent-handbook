---
name: dev-rust
description: Activate locally when implementing or reviewing a Rust crate, service, or command in the current repository. Covers Cargo workspace layout, error handling without unchecked unwrap, clippy and rustfmt enforcement, and verification gates.
---

# dev-rust

## 1. Architecture & Folder Conventions

- Follow the repository layout. When none exists, use a Cargo workspace: root `Cargo.toml` with `[workspace]` members under `crates/`, binaries in `src/main.rs` or `src/bin/`, and logic in library crates.
- Keep `main` thin. Wiring belongs in a library crate that tests can call.
- Commit `Cargo.lock` for binaries and services. Follow the repository's policy for library-only workspaces.
- Share dependency versions and lint settings through `[workspace.dependencies]` and `[workspace.lints]` where the workspace uses them. Each member opts in with `[lints] workspace = true`.
- Keep the public API small. Prefer `pub(crate)` unless another crate needs the item.
- If a change touches container or deploy files, read [../dev-container-k8s/SKILL.md](../dev-container-k8s/SKILL.md) before editing.

## 2. Implementation & Code Style

- Enforce with types, clippy lints, and tests, not comments. Encode invariants in types (newtypes, enums, `NonZero*`) before writing a runtime check.
- Do not use `unwrap()` or `expect()` in production paths without a justification. Return `Result` with context at boundaries; an `expect` message states the invariant that makes the panic impossible.
- Do not silence a clippy lint without a reason at the narrowest scope: `#[expect(..., reason = "...")]` when `rust-version` is 1.81 or later, else `#[allow(...)]` plus a comment.
- Avoid `unsafe` unless the approved design requires it. Every `unsafe` block has a `// SAFETY:` comment.
- Test placement: follow [guides/testing.md](../../../guides/testing.md). Unit-test pure logic in-module, put crate-boundary behavior in `tests/`, and use real containers for persistence, queues, and locks.
- When dependencies change, commit `Cargo.toml` and `Cargo.lock` in the same commit as the source change.

## 3. Delivery & Verification

Minimum gates:

```text
format   cargo fmt --all --check → exit 0
lint     cargo clippy --workspace --all-targets -- -D warnings → exit 0
tests    cargo test --workspace → exit 0
image    docker build or repository image task → exit 0 when deploy config changed
```

Never publish crates, push images, or deploy from an agent verification gate. Build artifacts only; release belongs to the approved release path.

## Human Reference

For people, not for agents to recite.

- [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
- [Rust Style Guide](https://doc.rust-lang.org/style-guide/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
