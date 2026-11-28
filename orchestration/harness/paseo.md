# Paseo harness adapter

Portable command shapes for a Paseo-like multi-agent runtime. Adjust flags to the installed CLI version; inspect `paseo --help` before scripting.

## Prerequisites

- Paseo CLI available in `PATH`.
- A project or workspace registered in the harness.
- Role prompt files readable by the launching agent.
- A parent or reply identifier exported when messages are expected.

## Verb map

```text
verb     command shape
launch   paseo run --provider <provider> --model <tier-alias> --thinking <effort> --label role=<role> --label lens=<lens> --cwd <workspace> <prompt-or-file>
send     paseo send <agent-id> <message-file>
logs     paseo logs <agent-id> --tail <n>
status   paseo ls --json
stop     paseo stop <agent-id>
archive  paseo archive <agent-id>
schedule paseo schedule ls --json
whoami   inspect launch metadata or runtime identity exposed by the CLI
```

## Notes

- Prefer an idle-aware wrapper for routine messages when the project provides one. Interrupt only for stop orders or urgent correction.
- Labels must match the orchestration role and lens exactly, or fleet inspection cannot see the agent.
- Runtime identity must be verified when a provider silently substitutes a model. Record degraded evidence if the actual model differs from dispatch.
