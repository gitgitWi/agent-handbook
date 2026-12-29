---
name: dev-kotlin-spring
description: Activate locally when implementing or reviewing a Kotlin Spring service in the current repository. Covers Gradle discipline, migration slices, secrets hygiene, Mockito-Kotlin style, and build/test/image gates.
---

# dev-kotlin-spring

## 1. Architecture & Folder Conventions

- Use the repository's Gradle Kotlin DSL layout. Invoke `./gradlew --no-daemon`; do not rely on a daemon in verification evidence.
- Keep production code in `src/main/kotlin` and tests in `src/test/kotlin` unless the repository uses a module layout that already maps those paths.
- A database schema migration is its own slice with an explicit ship order: expand, migrate or backfill, deploy code, then contract. Do not hide it inside unrelated product behavior.
- Authentication, authorization, payment, secrets, and personal-data changes are blast-radius slices. State the boundary and rollback plan in the implementation plan.

## 2. Implementation & Code Style

- Never put secrets in code, tests, fixtures, configuration, logs, or shell history. Reference the secret store by name.
- Test placement: follow the Kotlin and Spring boundary in [guides/testing.md](../../../guides/testing.md). Use MockMvc or WebTestClient for web slices and Testcontainers for persistence, lock, transaction, migration, and messaging behavior.
- Mockito-Kotlin style:
  - Use `whenever(mock.call()).thenReturn(value)` for ordinary stubs.
  - Use `thenAnswer` or `thenThrow` when behavior depends on invocation or failure.
  - Use `doNothing().whenever(mock)`, `doThrow(...).whenever(mock)`, `doReturn(...).whenever(mock)`, or `doAnswer(...).whenever(mock)` only for `Unit` methods, spies, or cases where the direct form cannot compile.
  - Use `a to b` pairs for simple data.
  - Introduce a named data class when pairs or triples become nested.
- Keep framework annotations at boundaries. Domain logic should remain testable without a Spring context where practical.

## 3. Delivery & Verification

Minimum gates:

```text
tests      ./gradlew test --no-daemon → exit 0
build      ./gradlew build --no-daemon → exit 0
image      repository image build task → exit 0 when deploy config changed
```

Never run deployment workflows, publish images, or apply infrastructure changes from an agent gate. Build evidence only; release belongs to the approved deployment path.

## Human Reference

For people, not for agents to recite.

- [Android (Google) Kotlin Style Guide](https://developer.android.com/kotlin/style-guide)
- [Kotlin Coding Conventions](https://kotlinlang.org/docs/coding-conventions.html)
