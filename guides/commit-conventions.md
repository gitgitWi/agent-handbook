---
title: Commit conventions
when_to_read: ending a work unit, writing a commit message, reviewing a branch, or deciding whether to push
summary:
  - Atomic Conventional Commits; subject plus at most four bullet lines
  - Tests and e2e use test(scope); UI work carries screenshots in the PR
  - Push according to the consuming project's delivery rule and never rewrite pushed history casually
---

# Commit conventions

## Delivery

- End each logical work unit with a commit.
- Commit messages describe what changed and why, not a diary of steps.
- Follow the consuming project's delivery rule for pushing. If unclear, ask once.
- Do not skip hooks, force-push shared branches, or rewrite pushed commits without explicit approval.

## Conventional Commits

Format: `<type>(optional scope): <short subject>`.

Types:

- `feat` — new user-facing capability.
- `fix` — behavior correction.
- `docs` — documentation or comments.
- `style` — formatting or visual-only change with no behavior change.
- `refactor` — same behavior, changed structure.
- `perf` — performance improvement.
- `test` — tests only.
- `build` — build system or dependency packaging.
- `ci` — CI configuration.
- `chore` — mechanical maintenance.
- `revert` — reverts a previous commit.

Use `test(e2e): …` for end-to-end tests. Scope is optional but should help history filtering.

## Message cap

Every commit message is at most five lines, excluding trailers:

- Subject line.
- At most four bullet lines beginning with `- `.
- No prose paragraphs.
- No pasted logs or command output.
- Trailers such as `Co-Authored-By` and `Refs` do not count.

Check a branch with `ap commit-check <base>` or one message with `ap commit-check --msg <file>`. Exit 1 means a violation; merge, `fixup!`, `squash!`, and `amend!` commits are skipped.

Example:

```text
fix(auth): Google 로그인 취소가 홈 이동 대신 취소로 처리되게

- 취소 반환값을 취소 에러로 변환한다
- 기존 예외 처리는 그대로 둔다
```

## Atomic commits

- One logical behavior per commit.
- Do not mix unrelated refactors, formatting, and behavior changes.
- A test that defines intended behavior lands before or with the implementation, following the project's test policy.
- Do not use `git add -A` by habit. Stage explicit paths.
- Each commit should leave the branch buildable when practical.

## Agent hygiene

- Check which account is active before `gh` calls.
- Never commit secrets or local credential files.
- Do not amend or rebase pushed commits unless the user explicitly approves history rewriting.
- Leave the working tree in the state the project role requires: clean, or clearly handed off with uncommitted paths named.
