# Herdr harness adapter

Portable command shapes for a Herdr-like herd or fleet runtime. Adjust command names to the installed version; inspect its help before scripting.

## Prerequisites

- Herd runtime CLI available in `PATH`.
- Agent workspace and task directory prepared.
- Role prompt file readable.
- Message routing identity configured.

## Verb map

```text
verb     command shape
launch   herdr spawn --role <role> --lens <lens> --model <tier-alias> --effort <effort> --cwd <workspace> <prompt-or-file>
send     herdr send <agent-id> <message-file>
logs     herdr logs <agent-id> --tail <n>
status   herdr ls --json
stop     herdr stop <agent-id>
archive  herdr archive <agent-id>
schedule herdr schedule ls --json
whoami   inspect runtime metadata or emitted provider/model identity
```

## Notes

- If the runtime lacks a dedicated idle-aware send, queue messages externally and deliver them between turns.
- If it lacks archive semantics, record terminal state and leave cleanup to the owning project.
- Keep herd-specific IDs out of portable role contracts.
