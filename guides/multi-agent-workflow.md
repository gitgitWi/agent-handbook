---
title: Multi-agent workflow
when_to_read: designing or running a multi-agent implementation pipeline
summary:
  - Pipeline intent to spec to plan to develop to verify to review to PR
  - Flowchart, task lifecycle statechart, and skill/role artifact ERD
  - Choose S/M/L lanes by shape and blast radius, not by file count alone
  - Isolate writers, verify independently, and use abstract capability tiers
---

# Multi-agent workflow

## Pipeline

```text
intent → spec → plan → develop → verify → review → PR
```

```mermaid
flowchart TD
  IntentBriefing["Intent briefing<br/>(settle-spec)"] --> ConfirmIntent{"User confirms<br/>intent.md?"}
  ConfirmIntent -->|no| IntentBriefing
  ConfirmIntent -->|yes| Lane{"Lane S / M / L"}
  Lane -->|S| DevSolo["Developer impl + tests"]
  DevSolo --> Verify["Leader independent VERIFY"]
  Lane -->|"M / L"| Spec["Planner pass 1<br/>spec.md"]
  Spec --> FVGate{"spec-verify<br/>triggered?"}
  FVGate -->|yes| FormalLoop["Modeler + cross-check<br/>Design → HR1 → TLA+/Lean → HR2"]
  FormalLoop --> ApproveSpec{"User approves<br/>spec.md?"}
  FVGate -->|no| ApproveSpec
  ApproveSpec -->|revise| Spec
  ApproveSpec -->|yes| Plan["Planner pass 2<br/>plan.md"]
  Plan --> DevSlice["Developer per slice<br/>(1 writer / worktree)"]
  DevSlice --> Verify
  Verify --> Review["Fresh-context Reviewer<br/>(matched lenses)"]
  Review --> ReviewGate{"Verdict?"}
  ReviewGate -->|approve| PR["PR package + evidence<br/>(pr-writer)"]
  PR --> MergeReady["merge_ready<br/>(explicit human merge)"]
  ReviewGate -->|"revise / fail"| Rework["Rework smallest writer<br/>(PREV..HEAD)"]
  Rework --> Verify
  ReviewGate -->|"blocked / escalate"| Blocked["blocked<br/>(human decision)"]
  style MergeReady fill:#e8f5e9,stroke:#2e7d32,color:#2e7d32
  style Rework fill:#fff3e0,stroke:#e65100,color:#e65100
  style Blocked fill:#ffebee,stroke:#c62828,color:#c62828
```

- Every task starts with an intent briefing: the agent states what it understood, the user confirms or corrects it, and only then does work start. See [settle-spec](../skills/global/settle-spec/SKILL.md).
- `intent.md` records problem, outcome, scope, done-when, open questions, and decisions once in the user or team language.
- `spec.md` records observable behavior and decisions for approval.
- `plan.md` records slices, facts, quantitative completion criteria, and rejected alternatives.
- Development happens slice by slice.
- Verification is independent of implementation.
- Review happens in fresh context, with lenses matched to risk.
- The PR is the durable package of commits, evidence, limitations, and decisions.

## Task lifecycle

```mermaid
stateDiagram-v2
  [*] --> IntentBriefing
  IntentBriefing --> IntentConfirmed : user confirms intent.md
  IntentBriefing --> Blocked : missing authority or premise
  IntentConfirmed --> Developing : Lane S fast-path
  IntentConfirmed --> SpecDrafting : Lane M or L
  SpecDrafting --> FormalDesign : spec-verify triggered
  SpecDrafting --> SpecApproved : no trigger + user approval
  FormalDesign --> FormalModeling : HR1 approved
  FormalDesign --> Blocked : HR1 rejected or mismatch
  FormalModeling --> SpecApproved : HR2 accepted
  FormalModeling --> Blocked : counterexample unresolved
  SpecApproved --> Planning : planner pass 2
  Planning --> Developing : slices ready
  Developing --> Verifying : slice gates reported
  Verifying --> Reviewing : independent VERIFY passed
  Verifying --> Reworking : check failed
  Reviewing --> MergeReady : lenses approve
  Reviewing --> Reworking : revise finding
  Reviewing --> Blocked : reject or round cap
  Reworking --> Verifying : delta updated
  MergeReady --> Merged : explicit human merge
  Blocked --> SpecDrafting : scope reset
  Blocked --> Developing : blocker resolved
  Merged --> [*]
```

## Artifact data model

Each global skill and role emits one durable artifact without translated duplicates. Role ownership and dispatch links live in [orchestration/README.md](../orchestration/README.md).

```mermaid
erDiagram
  INTENT_MD ||--o| SPEC_MD : scopes
  INTENT_MD ||--o| HUMAN_DOC : summarizes
  SPEC_MD ||--o| FORMAL_REPORT : verifies
  SPEC_MD ||--o| PLAN_MD : approved_for
  PLAN_MD ||--o{ IMPL_EVIDENCE : assigns_slices
  PLAN_MD ||--o{ COORD_REPORT : tracks
  FORMAL_REPORT ||--o{ REVIEW_VERDICT : audited_by
  IMPL_EVIDENCE ||--o{ REVIEW_VERDICT : reviewed_by
  IMPL_EVIDENCE ||--o| PR_PACKAGE : packaged_in
  REVIEW_VERDICT ||--o| PR_PACKAGE : gates
  PR_PACKAGE ||--o| REVIEW_BRIEF : briefed_as
  PR_PACKAGE ||--o{ TRIAGE_PLAN : triaged_in
  TRIAGE_PLAN ||--o{ IMPL_EVIDENCE : triggers_fix

  INTENT_MD {
    string status "draft or confirmed"
    string goal_outcome "observable problem and outcome"
    string scope "in, out, deferred"
    string done_when "deterministic evidence"
    list user_decisions "recommendation, choice, alternatives"
    list verified_facts "sources and dates"
    list open_questions "unblocks next step"
    list constraints "language, safety, delivery"
  }
  SPEC_MD {
    string s1_decisions "user and agent choices"
    string s2_behavior "normal, edge, failure"
    string s3_logic_state "ownership, retry, concurrency"
    string s4_changed_files "ADD, MODIFY, DELETE"
    string s5_impact_rollback "users, API, data, security"
    string spec_verify_flag "required or none"
  }
  PLAN_MD {
    string approved_scope "locked spec reference"
    list slices "owner, inputs, outputs, deps"
    list criteria "quantitative >=85pct"
    list baselines_commands "exact commands and exits"
    list evidence_paths "logs and artifact destinations"
    list risks_rollback "open risks and rollback"
    list rejected_alternatives "why discarded"
  }
  FORMAL_REPORT {
    string design_doc "actors, state, omissions"
    string tla_spec_cfg "model and config"
    string non_vacuity_witness "reachability evidence"
    string lean_proof_audit "toolchain, axioms, sorry check"
    string replay_traces "counterexample replay"
    string human_reviews "HR1 and HR2 cards"
    list unproven_claims "follow-up owner"
  }
  IMPL_EVIDENCE {
    list changed_files "paths and reasons"
    list test_coverage "level, behavior claims"
    list commands_exits "exact commands and exits"
    string browser_cleanup "resources opened and closed"
    list deviations "spec drift options"
    list uncovered_behavior "remaining gaps"
  }
  REVIEW_VERDICT {
    string verdict "approve, revise, reject, blocked"
    string lens "plan, quality, security, evidence, browser, doc"
    list findings "severity, path, symbol, defect, fix, evidence"
    list uncertainty "unverified items"
    string simpler_alternative "required on revise or reject"
    list operational_limits "5 boundary axes"
  }
  PR_PACKAGE {
    string opening_line "plain result sentence"
    string as_is_to_be_views "diagrams or screenshots"
    list behavior_changes "grouped by behavior"
    list verify_evidence "HEAD SHA and commands"
    list five_limits "trigger, impact, follow-up"
    list out_of_spec_3_3 "decision, reason, options, tradeoff, revisit, evidence"
  }
  REVIEW_BRIEF {
    string target_ref "PR, base, head"
    list behavior_changes "grouped summary"
    list verify_commands "reproduction checks"
    list risk_lenses "lens focus areas"
    list explicit_questions "uncertainty or judgment calls"
    list known_limitations "unhidden gaps"
    string evidence_pack "test and visual paths"
  }
  TRIAGE_PLAN {
    list classified_items "validity, priority, type, action"
    list ordered_fix_groups "by behavioral cause"
    list user_decisions "recommendation and alternatives"
    list disputed_items "evidence and reply"
    string completion_report "commits and results"
  }
  HUMAN_DOC {
    string doc_shape "decision, proposal, overview, report"
    string conclusion_first "first sentence verdict"
    list smallest_views "diagram or tree"
    list options_cost_risk "preserved alternatives"
    list dated_numbers "source and date"
    list omissions "excluded items and why"
  }
  COORD_REPORT {
    string envelope "from, to, kind, re, reply_to"
    string state_and_pr "merge_ready, blocked, PR URL"
    string flagged_notdone "human items and drops"
    list verify_review_paths "artifact links"
    string degraded_absent "DEFER, ABSENT, DEGRADED"
    string slice_conflict_status "package progress and overlap"
  }
```

## Lanes

Choose by shape, not file count alone.

- **S** — trivial and local; no contract, security, rendered-output, or shared-state impact. One implementer can carry it.
- **M** — bounded design judgment; a planner may separate spec and implementation.
- **L** — cross-module, new architecture, large blast radius, or any trigger below.

Blast-radius triggers:

- Authentication, authorization, sessions, tokens, secrets, payments.
- Database migrations, backfills, public API contracts, event shapes.
- Shared state or a new module boundary.
- Deploy, CI, container, or infrastructure configuration.
- Concurrent ordering, retries, rollback, or state machines across requests, tabs, processes, or services.

## Ownership and isolation

- One writer owns one worktree or workspace. Never let two writers edit the same checkout concurrently.
- A coordinator may dispatch work but does not silently rewrite a worker's branch.
- A foreman is a sub-coordinator for one bounded package. It may fan out small workers, gather evidence, and report upward, but it does not replace independent verification.
- Every agent writes only inside its assigned workspace and task directory unless its role explicitly says otherwise.

## Capability tiers

Use abstract tiers rather than minor model versions.

- `frontier` — intent clarification, abstraction selection, hard planning, final judgment, high-risk review.
- `balanced` — ordinary implementation, bounded search, proof completion, mechanical verification.
- `fast` — cheap fan-out, summaries, classification, mechanical transforms.
- `cross-check` — independent review in fresh context; preferably a different vendor or model family when independence matters.

Set effort separately: `medium`, `high`, `xhigh`.

## Verification and review

- The Leader or verifier independently checks the worker's claims. “Passed” is a verifier decision, not a worker assertion.
- Use fresh-context review lenses: plan, quality, security, browser, evidence, or domain-specific lenses.
- Cross-vendor review matters when independent judgment is part of the evidence. Do not treat a same-family review as cross-vendor.
- A review must verify exact files, symbols, commands, and outputs. A report without evidence is incomplete.
- Rework returns to the smallest capable writer; verification happens again after behavior changes.

## Formal verification gate

Use formal verification when a stateful rule is security-sensitive or shared across features, or when an M/L spec has ordering, concurrency, retry, rollback, or cross-boundary state.

Six-step loop:

```text
1 design document    author A writes rules, actors, state, actions, omissions, policies, expected results, non-vacuity plan
2 design review      reviewer B checks the document against code in fresh context; A revises
3 human review 1     a person approves the design direction before formalization
4 model              A writes TLA+ and TLC configs, non-vacuity checks, Lean 4 proof obligations, and replay tests where feasible
5 model review       B checks model fidelity, result interpretation, and vacuity
6 human review 2     a person reviews results and decision cards
```

Use `frontier` for abstraction and theorem-shape decisions, `cross-check` for independent review, and `balanced` for proof completion or bounded code search. Rebuild and audit delegated proof artifacts independently.

## Deploy configuration discipline

Put deploy, container, CI, or infrastructure behavior in its own slice when it changes. That slice needs explicit evidence: build command, configuration validation, dry run or local run where possible, and rollback notes. Do not hide it inside a product behavior slice.
