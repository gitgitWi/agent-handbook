---
name: code-review-brief
description: Prepare a self-contained external code-review brief for an existing PR. Use after a PR opens or when the user asks to send a PR to independent reviewers. The skill writes review material only; it does not run reviewer tools or post reviews.
---

# code-review-brief

Write the base material for independent review. Do not run reviewer CLIs. Do not post the review. The user or orchestrator chooses the external reviewers.

## Inputs

- PR number or URL.
- Base branch and head commit.
- Approved intent, spec, plan, and known limitations when available.
- Risk areas requested by the author.
- Reviewer lenses to use: plan, quality, security, browser, evidence, or domain-specific.

## Gather facts

Inspect, do not infer:

- PR title, body, files, commits, diff, checks, comments, and review state.
- Linked issues or specs.
- Final verification evidence.
- Base repository conventions that affect review.

Do not paste large diffs into the brief. Point to exact files, symbols, line ranges, commits, and commands.

## Brief shape

Write once in the reviewer team's language. Keep it self-contained enough that a reviewer does not need the authoring session.

Sections:

- Purpose — one sentence.
- Review target — repository, PR, base, head commit, and scope.
- What changed — bullets grouped by behavior, not by file order.
- How to verify claims — exact commands and expected observations.
- Risk lenses — what each lens must inspect and why.
- Explicit questions — places where the author is uncertain or made a judgment call.
- Known limitations — copied or distilled from the PR, never hidden.
- Evidence pack — test output, screenshots, browser observations, migration or rollback notes.
- Output demanded from reviewer — verdict, severity findings, exact file evidence, simpler alternative, and uncertainty labels.

## Lens instructions

- Plan: does the implementation match the approved spec and slice boundaries.
- Quality: correctness, maintainability, failure handling, boundary ownership.
- Security: authentication, authorization, secrets, input validation, injection, data exposure, dependency risk.
- Browser: rendered behavior, user interaction, console and network evidence, accessibility where relevant.
- Evidence: whether claimed commands and outputs prove the behavior at final HEAD.

Use fresh-context or cross-check reviewers for high-risk work. Independence is part of the evidence.

## Handoff

Save the brief in the task workspace or PR-adjacent artifact location the consuming project uses. Never require a reviewer to read local private working memory. Do not include secrets, private machine paths, or translated duplicate copies.

Final response to the user or orchestrator:

- Brief path.
- Recommended lenses.
- Files or behaviors needing the closest review.
- Anything not included and why.
