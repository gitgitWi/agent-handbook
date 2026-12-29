# Orchestration — portable multi-agent reference architecture

This directory separates the durable agent contract from the harness that happens to launch it. A role document says what the agent owns, what it may not do, what evidence it owes, and when it stops. A harness document says which command launches, messages, inspects, or stops that agent in one runtime.

## Role and lens map

```text
role       lenses                                             owns
leader     —                                                  one task in one worktree, spec through merge-ready evidence
planner    —                                                  approved spec.md and executable plan.md
developer  impl · investigate · spike                         implementation, bounded investigation, or disposable proof of feasibility
reviewer   plan · quality · security · evidence · browser · doc  independent judgment in a fresh context
foreman    —                                                  bounded sub-coordination for a multi-slice or multi-PR package
modeler    —                                                  formal specification, model checking, proof, and replay evidence
```

Lens rules:

- `developer:impl` writes production or test code.
- `developer:investigate` reads and reports; it does not change product code.
- `developer:spike` proves feasibility in a bounded scratch or throwaway lane.
- `reviewer:plan` audits conformance to the approved spec and plan.
- `reviewer:quality` audits correctness and maintainability.
- `reviewer:security` audits abuse cases, trust boundaries, secrets, and data exposure.
- `reviewer:evidence` gathers and checks reproducible evidence without reinterpretation.
- `reviewer:browser` verifies rendered behavior in a real browser.
- `reviewer:doc` audits whether documentation matches the current contract.

## Boot contract

The launching side writes only:

```text
Your Role: orchestration/roles/<role>.md
harness: <harness-name>       # optional
predecessor: <id>             # optional handoff
```

The agent reads its role document first. Every role document starts with `## 0. Boot` and names inputs, required reads, ownership, and first action. If the boot prompt does not name a role, the agent asks before starting. Guessing a role means editing files owned by someone else.

## Contract versus harness

The contract is portable:

- Role ownership and non-ownership.
- Lane and blast-radius rules.
- Required evidence.
- Messaging and reporting shapes.
- Stop, defer, degrade, escalation, and human-review gates.
- Abstract capability tiers: `frontier`, `balanced`, `fast`, `cross-check`.

The harness is replaceable:

- Command used to launch an agent.
- Command used to send a message or wait for idle.
- Log and status inspection.
- Label, schedule, worktree, and terminal mechanics.

Do not put a harness command in a role contract unless the contract explicitly delegates that detail to `orchestration/harness/<name>.md`.

## Canonical reading order

- Leader: `roles/leader.md` + `protocol/reporting.md` + relevant harness file.
- Planner: `roles/planner.md` + `protocol/stop-overthinking.md`.
- Developer: `roles/developer.md` + applicable `skills/local/dev-*/SKILL.md` + guides linked there.
- Reviewer: `roles/reviewer.md` + `protocol/messaging.md` + `protocol/stop-overthinking.md`.
- Foreman: `roles/foreman.md` + `protocol/messaging.md` + `protocol/reporting.md`.
- Modeler: `roles/modeler.md` + `skills/global/spec-verify/SKILL.md` + `protocol/reporting.md`.

## Model selection

Use [models.example.md](./models.example.md) as the example roster shape. Do not pin minor model versions in durable orchestration documents. Map abstract tiers to current provider aliases in one project-local roster, and let the launcher read that roster.
