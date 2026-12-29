---
name: dev-go
description: Activate locally when implementing or reviewing a Go service or command in the current repository. Covers Go layout, module hygiene, race-aware tests, container handoff, and verification gates.
---

# dev-go

## 1. Architecture & Folder Conventions

- Follow the repository layout. When none exists, use `cmd/` for entry points, `internal/` for application code, `deploy/` for deployment assets, and `Taskfile.yml` for repeatable tasks.
- Keep `main` thin. Wiring belongs in an internal package that can be tested.
- If a change touches `deploy/`, read [../dev-container-k8s/SKILL.md](../dev-container-k8s/SKILL.md) before editing.
- Keep public API small. Prefer unexported types inside `internal/` unless a package boundary requires export.

## 2. Implementation & Code Style

- Run `go mod tidy` when dependencies change and commit `go.mod` plus `go.sum` in the same commit as the source change.
- Test placement: follow the Go boundary in [guides/testing.md](../../../guides/testing.md). Use `httptest` for HTTP boundaries and real containers for persistence, queues, locks, transactions, and migrations. Never mock types you do not own.
- Return errors with context at boundaries; do not swallow them or convert everything into strings deep inside the domain.
- Keep concurrency explicit. Name ownership of channels, cancellation, and cleanup.
- Do not add global mutable state unless the approved design requires it.

## 3. Delivery & Verification

Minimum gates:

```text
build      go vet ./... && go build ./... → exit 0
tests      go test -race ./... → exit 0
format     gofmt or repository formatter check → exit 0
lint       repository lint command when present → exit 0
coverage   project threshold when defined → pass
image      docker build or repository image task → exit 0 when deploy config changed
```

Never publish, release, or deploy from an agent verification gate. Build artifacts only; a human or approved deployment workflow performs release.

## Human Reference

For people, not for agents to recite.

- [Google Go Style Guide](https://google.github.io/styleguide/go/)
