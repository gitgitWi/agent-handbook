# Harness adapters

A harness adapter maps portable orchestration verbs to concrete commands. Keep this layer thin. Role contracts must not depend on one vendor's terminal, label, or scheduling implementation.

## Required verbs

```text
verb              meaning
launch            start an agent with role, lens, model tier, task directory, workspace, labels
send              send a message, preferably idle-aware
logs              inspect recent output or tool activity
status            inspect running, waiting, failed, or completed agents
stop              stop one agent or a bounded set of children
archive           archive a finished agent and optionally its children
schedule          create or inspect recurring agent launches
whoami            identify actual provider, model alias, effort, and runtime id
```

## Adapter contract

Each adapter file documents:

- Prerequisites.
- Launch command shape.
- Message command shape.
- Inspection command shape.
- Stop and archive command shape.
- Scheduling command shape.
- Known degradation or missing verbs.

Do not include private machine paths, company repositories, or project-specific scripts. Use placeholders such as `<task>`, `<role>`, `<id>`, and `<path>`.
