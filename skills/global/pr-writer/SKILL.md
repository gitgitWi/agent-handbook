---
name: pr-writer
description: Author or rewrite a PR title and body so a reviewer with zero context can review it in one pass. Diagram-first, Korean when the team reads Korean, AS-IS/TO-BE comparison for behavior changes, explicit limitations, verification evidence, and out-of-spec decisions.
---

# pr-writer

Write for a reviewer who was not in the room. Mermaid and file trees carry structure. Prose is the caption. Follow [guides/writing-style.md](../../../guides/writing-style.md) and [guides/mermaid.md](../../../guides/mermaid.md).

## Inputs to collect

- Final diff, commit list, and base branch.
- Approved intent, spec, and plan when present.
- Behavior before and after.
- Verification commands, outputs, screenshots, browser evidence, and remaining gaps.
- Deploy, migration, feature-flag, rollback, and compatibility notes.
- Decisions made outside the approved spec.

Do not copy private local task paths into the PR body.

## Title

Use Conventional Commits shape: `<type>(optional scope): <short subject>`.

The subject says the user-visible or system-visible result, not the implementation step.

## Body shape

Write once in the team language. For Korean teams, write Korean body text while keeping technical terms in English.

```markdown
<plain opening line: what this PR does and why now.>

## AS-IS / TO-BE

<diagrams or screenshots; see rules below.>

## 변경 내용

- <one behavior or structural change>
  - 근거: <commit, file, or spec line>

## 검증

- <command or observation>: <result> · <date or commit>

## 한계

- <limit condition, affected case, and follow-up or reason accepted>

## 스펙 밖 결정

- <decision>: <why it was needed> · <options considered> · <rollback or revisit condition>
```

Adapt headings to the team's existing PR convention, but keep the same information order.

## Opening line

Start with one plain sentence. Do not start with a badge, template heading, apology, or process narration.

Example shape: `Google 로그인 취소를 실패가 아니라 취소로 처리해 홈으로 튀는 문제를 막습니다.`

## Prose ceiling

The whole body has at most five lines of ordinary prose, excluding bullets, diagrams, code fences, headings, and image captions. If more explanation is needed, turn it into a view or a bullet with evidence.

## AS-IS / TO-BE

For a behavior change, show both sides. For a new build with no meaningful prior behavior, omit AS-IS and say `AS-IS 없음 — 신규 구축`.

- Use the same participants, nodes, and labels on both sides.
- Let the difference be the only thing that moves.
- Prefer one misconception-vs-reality diagram when the bug came from a wrong mental model.
- Use a compatibility branch or rollout timeline when deploy order matters.
- Use screenshots when pixels, layout, copy, or platform chrome are the claim.

Screenshot comparison is the only allowed wide-table exception: columns `화면 · AS-IS · TO-BE` (one row per view or theme/viewport variant). Add `<!-- prettier-ignore -->` above the table if preserving compact column width matters.

## Diagrams

Every Mermaid block must render before submission. Use `ap mermaid-check` where available. Do not add a diagram that only restates linear prose. Rules and validation: [guides/mermaid.md](../../../guides/mermaid.md).

## Bullet lists, not tables

Use bullets for changes, verification, risks, and decisions. Do not use two-or-more-column Markdown tables except the screenshot comparison above.

## Five limit conditions

For non-trivial (M/L) PRs, check all five operational boundary axes:

- Time bound — calls, waits, retries, or startup paths with no upper limit.
- Size or count bound — unbounded payloads, collections, or pagination.
- Concurrency — overlapping requests, tabs, or workers racing on shared state.
- Midway failure — partial write inside a transaction, or one of N calls failing and breaking the flow.
- Environment change — viewport resize, network loss, deploy skew, or process restart.

Each limitation entry names the trigger, impact, why it stays unresolved, and ends with `→ 후속 <id/설명>` or `→ 안 함 <사유>`. Write `없음` only when no limit condition applies.

## Out-of-spec decisions

Use the `3-3` shape for each decision made outside the approved spec:

- Decision — what was chosen.
- Reason — what fact forced it.
- Options — three options when available, or fewer with why.
- Tradeoff — what the chosen option gives up.
- Revisit — the condition that should reopen it.
- Evidence — file, command, measurement, or spec line.

If there are none, write `없음`.

## Stacked PR callout

For a stacked PR, add one line near the top: base PR, position in the stack, and what this PR adds. Do not retell the whole stack.

## Authoring loop

Use this order instead of filling a template top to bottom:

```text
inspect final diff and commits
write the plain opening line
choose the smallest AS-IS and TO-BE views
group changes by behavior
attach verification evidence to each behavior group
write limitations before polishing wording
surface out-of-spec decisions
only then adjust headings to the team template
```

Do not start from the diff file list. Start from what a reviewer must understand. File order is an accident of implementation; behavior order is reviewable.

## Evidence discipline

Verification evidence must be specific enough to reproduce:

- Command, arguments, and relevant environment when a command matters.
- Final commit or head SHA when the evidence belongs to a PR.
- Browser or device state when the claim is visual or interactive.
- Before and after measurement when the claim is performance.
- Exact fixture, account role, feature flag, migration state, or seed data when those change the result.

If evidence comes from an earlier commit and the final push changed behavior, rerun it. If the final push changed only docs or comments, say why the old evidence still applies.

## Screenshot rules

Use screenshots for claims about pixels, layout, copy, empty state, loading state, error state, platform chrome, or responsive behavior.

- Capture the same viewport, account state, locale, and data shape on both sides when comparing.
- Crop tightly enough that the difference is visible.
- Label what the reviewer should inspect.
- Do not use a screenshot as a substitute for an automated assertion when the behavior can be tested deterministically.

## Before submitting

- Base branch and stack position are correct.
- Diff and body describe the same change.
- Every diagram renders.
- Verification evidence matches final HEAD, not an intermediate commit.
- Screenshots are current and legible.
- No private machine path, local working-memory path, secret, or internal-only incident narrative appears.
- Limitations and out-of-spec decisions are explicit.
