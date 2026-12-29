# Messaging

Shape of every message between agents, independent of harness.

## 1. Envelope

Use YAML front matter, then a Markdown body. A harness sender may overwrite transport fields; it must not change the conclusion or evidence.

```yaml
---
from: leader
from_id: <short-runtime-id>
to: planner:<task-label>
kind: request
re: <task-id> — <subject>
reply_to: <literal harness command or address that answers this message>
---
```

Fields:

- `from` — role plus lens when relevant, such as `reviewer:security`, `developer:impl`, `foreman`, or `modeler`.
- `from_id` — sender runtime id, short form when available.
- `to` — `<role>[:<lens>]:<task-label>`, a coordinator role, or a bare runtime id.
- `kind` — `request`, `report`, `decision`, or `fyi`. Requests and reports expect a reply.
- `re` — one line identifying task and subject.
- `reply_to` — literal route or command that replies.

If a message is not for you, do not act on it. Reply naming the intended recipient when routing is clear.

## 2. Body

1. First line is the conclusion: ask, verdict, or state. Keep it under 120 characters. A request names the action there.
2. Use the recipient team's language. Write plainly; smaller executor models read literally.
3. No pleasantries. Do not restate what the recipient already knows.
4. Evidence is inline and concrete: short id, commit SHA, path, PR number, command, exit code, observed value.
5. Use the sender role's exact verdicts, states, severities, and JSON schema.

## 3. Length

- At most 40 lines, envelope excluded.
- Research, plans, investigations, and review results use at most 3 summary lines plus `Full: <path>`.
- Spend lines on what cannot be re-derived: missing evidence, lost properties, judgment still owed, conflicting ownership.
- Do not paste a full document into every turn; transport cost and context noise compound.

## 4. Required boot check

Every agent checks its parent or reply route at boot. If `PARENT_AGENT_ID` or the harness equivalent is absent, say so in the final message. Never guess an id, use your own id as parent, or silently drop the report.

## 5. Sending discipline

- Send as the last action on every terminal outcome, including inability to complete the assignment.
- A silent stop looks like a hang.
- Use the harness idle-aware route when available. Interrupt a running recipient only for a stop order or urgent correction.
- If delivery appears asynchronous, do not resend unless the harness reports failure.
- Validate kind, recipient, first line, lens schema, and length before sending where tooling exists.
