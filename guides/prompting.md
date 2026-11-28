---
title: Prompting models and agents
when_to_read: writing an agent prompt, choosing a model tier, or rewriting a user ask for execution
summary:
  - State outcome, constraints, evidence, output shape, and stop conditions
  - Use abstract capability tiers rather than minor model versions
  - Use the executor shape GOAL / CONTEXT / CONSTRAINTS / OUTPUT / DONE WHEN
---

# Prompting models and agents

## Universal principles

- Write the observable outcome first.
- Give pointers to context instead of pasting large context.
- State hard constraints separately from preferences.
- Reserve `always` and `never` for safety, required fields, and hard bans.
- Name the evidence required before completion.
- Define the output shape and stopping condition.
- Prefer fewer, clearer tools with explicit routing rules.
- Do not pin minor model versions in durable guidance. Use capability tiers:
  - `frontier` — hardest abstraction, judgment, planning, final review.
  - `balanced` — ordinary implementation, search, proof completion, and bounded analysis.
  - `fast` — mechanical transformation, triage, summaries, and cheap fan-out.
  - `cross-check` — independent review in a fresh context, preferably a different vendor or model family where available.
- Choose effort separately from capability: `medium`, `high`, `xhigh`.

## Claude family — frontier and balanced

- Claude models handle nuanced constraints, layered instructions, repository-scale coding, and careful writing well.
- Put durable rules in the project instruction files. Put the task-specific outcome in the user turn.
- Use explicit sections for constraints, examples, context, and output.
- For implementation work, emphasize verification evidence and stopping conditions rather than step-by-step tool choreography.
- For review work, demand exact file or symbol evidence and require uncertainty to be labelled.
- If a model pauses because of a skill or instruction conflict, require it to name the instruction it followed.

## OpenAI family — reasoning and Codex

- Keep prompts outcome-first and lean. Remove repeated rules, unused examples, and tools that do not change behavior.
- State autonomy and approval boundaries explicitly.
- For reasoning models, leave the solution path open unless the path is a true invariant.
- For Codex-style agents, stress persistence, repository verification, exact patch discipline, and completion evidence.
- Do not assume API parameters transfer across generations. Check the current migration notes before relying on sampling or reasoning parameters.

## Other frontier models

Use other frontier models as cross-checks or specialized workers, not as a reason to weaken the contract.

- Give the same goal, constraints, evidence bar, and output shape.
- Do not outsource the decision of what counts as done.
- Treat disagreement as evidence to inspect, not as a majority vote.
- For a cross-vendor review, say that independence is part of the purpose and ask for places where the primary model may have rationalized a defect.

## Executor prompt shape

Use this shape when rewriting a user ask for an executor. See [prompting references](../references/prompting/README.md) for dated vendor mirrors.

```text
GOAL        one sentence, the observable outcome
CONTEXT     paths, issue or PR numbers, base ref — pointers, never pasted content
CONSTRAINTS what must not change; language rules; no hard wrapping; write plainly
OUTPUT      exact files, report block, PR shape, or decision record
DONE WHEN   deterministic checks only: test name, command plus expected exit, browser observation, metric plus baseline
```

`DONE WHEN` must not say “works correctly”, “looks good”, “handles errors”, or “is reasonable”. If a judgment is qualitative, name the human judge and do not treat it as an automatic gate.
