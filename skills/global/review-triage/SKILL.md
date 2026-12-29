---
name: review-triage
description: Triage all feedback accumulated on a PR, decide what is valid, write a fix plan, and after approval apply fixes. Use when a PR has review summaries, inline comments, threads, or conversation feedback that must be turned into ordered work.
---

# review-triage

Triage feedback before fixing. Do not treat every comment as valid. Do not apply large fixes before the user or orchestrator approves the plan.

## Collect everything

Pull all feedback forms:

- Review summaries.
- Inline review comments.
- Threads and discussions.
- Conversation comments.
- Failed checks or bot output when relevant.
- Reviewer identity, lens, timestamp, and target file or line.

Group duplicate comments. Preserve disagreement instead of flattening it.

## Classify each item

For each item record:

- Validity: valid, partially valid, invalid, needs clarification.
- Priority: blocking, high, medium, low, question, praise, or noise.
- Type: correctness, security, regression, spec mismatch, performance, maintainability, style, process, or unclear.
- Evidence: exact file, symbol, command, screenshot, log, or missing evidence.
- Action: fix now, follow-up, explain, challenge, ask reviewer, or ignore with reason.
- Owner: implementer, reviewer, user, or external dependency.

Do not reject a comment because it is inconvenient. Do not accept a comment only because it came from a strong model.

## Fix plan

Write once in the team language. The plan contains:

- Summary counts by action and priority.
- Ordered fix groups. Group by behavioral cause, not comment order.
- For each group: comments included, intended change, verification command, and whether it changes approved spec.
- Items needing user decision with recommendation and alternatives.
- Items disputed with evidence and proposed reply.
- Follow-up issues or accepted risks.

Get approval before broad or behavior-changing fixes. Mechanical typo fixes may proceed when the consuming project allows that.

## Apply fixes

After approval:

- Fix one behavioral cause at a time.
- Add or update regression coverage when the comment identifies a real behavior defect.
- Run the narrowest relevant checks, then the required final verification before push.
- Reply to threads with evidence: what changed, commit, command, or why no change was made.
- Resolve threads only when the consuming project's rules allow the implementer to resolve them.

## Completion report

Report:

- Fixed groups with commit references.
- Rejected or disputed items and evidence.
- Items waiting on user or reviewer.
- Verification commands and results.
- Remaining risk or follow-up work.
