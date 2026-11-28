# Reporting

State words and report blocks for coordinator upward reporting. Envelope rules live in [messaging.md](./messaging.md).

## 1. Degraded or missing execution

- `DEFER` — every candidate in the assigned role row is unavailable or quota-deferred. Nothing launches. Do not substitute a different row silently.
- `ABSENT <role> — <pool or reason>` — a required independent reviewer or checker could not run. The task remains unverified for that property.
- `DEGRADED <property lost, and how>` — the agent ran, but not with the requested capability, vendor independence, tool, browser, or evidence property. State what survived.

Never treat `DEFER`, `ABSENT`, or `DEGRADED` as a pass.

## 2. Leader report block

At `merge_ready`, `blocked`, or unrecoverable error, send this as the final action. Use paths rather than pasted logs.

```text
STATE     merge_ready | blocked | verifying
PR        <url> | none
AUTOMERGE yes | no (<condition>) | not-applicable
FLAGGED   <what needs a human decision> | none
NOTDONE   <scope dropped, and why> | none
VERIFY    <path to observed completion-criteria evidence>
ABSENT    <role> — <pool or reason>        # only when present
DEGRADED  <property lost, and how>         # only when present
REVIEW    <lenses run and verdict paths>
PLAN      kept-larger: <reason> | split: <shape> | none
SPLIT     slice <i>/<n>, base=<branch>     # only when applicable
```

## 3. Coordinator-to-user turn report

Use a compact fenced block. One fact per line. Never omit `BLOCK`; write `none` when empty.

```text
▶ BOARD
  <n> todo · <n> in flight · <n> merge ready · <n> blocked
▶ DID
  · <what changed> — <evidence: commit · PR · command · observed state>
▶ NEXT
  · <single next action>
▶ BLOCK
  · <what could not be done, and why> | none
```
