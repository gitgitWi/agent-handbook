---
name: settle-spec
description: Intent briefing and spec consolidation. Use before starting any new task or changing the direction of one, and whenever a request has unresolved choices. Briefs the user on what the agent understood, waits for confirmation, and records it in exactly one intent.md in the user or team language — design-tree questioning with recommendation plus alternatives, agent facts separated from user decisions.
---

# settle-spec

Turn a user request into one shared `intent.md`. Do not jump to architecture. Do not maintain a translated copy.

## Output contract

Write exactly one file:

- `intent.md` in the user or team's language.

Retired outputs:

- a language-suffixed brief copy
- `brief.md` as a duplicate of the same facts
- any second language copy

## Intent briefing

Before work starts, tell the user what you understood and let them correct it. Read-only fact-finding may come first; edits, launches, and external actions may not.

```text
brief in the conversation:
  goal and priority order, in the user's terms
  what is in, out, and deferred
  facts you checked that change the task, including any that contradict the request or your own earlier statement
  your interpretations, labelled as yours and not as the user's words
  the decisions only the user can make, each with a recommendation
user confirms or corrects
  → write or update intent.md, record the confirmation date and the user's words
  → start work
```

- The briefing is the short form of `intent.md`, not a second document.
- Silence is not confirmation. Confirmation of one item does not confirm the others; keep unanswered items under open questions.
- Work that does not depend on an open question may start once the rest is confirmed. Name what stays blocked.
- When the user changes direction mid-task, brief the difference and update the same `intent.md`.
- Skip the file for a question, a lookup, or a trivial edit whose instruction leaves no choice open. One sentence of understanding is enough there.

## Operating rules

- Ask in rounds, not one giant question list.
- Each round follows the design tree: start with the decision that changes the most downstream choices.
- Every question carries a recommendation, one or more alternatives, and the reason.
- Separate facts the agent can look up from decisions only the user can make.
- Do not ask the user for facts available in the repository, tickets, logs, package metadata, or existing documentation. Look those up.
- Do not hide ambiguity. Name what is unknown and what each answer would unlock.
- Keep questions small enough to answer in one reply, but do not fragment one decision across many rounds.

## Round loop

```text
round:
  inspect repository, ticket, existing docs, and code facts first
  choose the next unresolved decision with the greatest leverage
  present:
    fact already established
    decision needed
    recommended answer
    alternatives and tradeoffs
    what this decision unlocks
  update intent.md after the user answers
```

Stop when the remaining unknowns no longer change scope, interface, state ownership, rollout, verification, or delivery order.

## `intent.md` shape

Use the user or team language for the headings and body. Start with a `status` line: `draft` until the user confirms, then `confirmed` with the date and the user's words. A practical shape is:

- 목적 — observable problem and desired outcome.
- 범위 — included, excluded, and explicitly deferred.
- 완료 조건 — deterministic evidence, command, metric, or human approval point.
- 결정 — each user decision with recommendation, chosen option, alternatives, and reason.
- 에이전트가 확인한 사실 — facts with path, command, ticket, or source.
- 미결 — remaining unknowns and what they unblock.
- 제약 — language, platform, compatibility, safety, and delivery constraints.

Do not turn every fact into a question. Do not turn user taste into an agent fact.

## Executor handoff

When the spec is settled, use the executor prompt shape from [guides/prompting.md](../../../guides/prompting.md). Do not duplicate the prompt-shape guide here.

## Stop conditions

Stop and ask the user when:

- Two acceptable answers imply different product behavior.
- The answer changes security, privacy, money, data retention, public API, or rollout order.
- The request conflicts with an explicit repository rule.
- A required fact is not present anywhere the agent can read.
