---
title: Mermaid diagrams
when_to_read: writing or reviewing a Mermaid diagram in a document, issue, or PR body
summary:
  - Use the smallest diagram that carries one claim
  - Keep the happy path unbranched; put exceptions in inline alt blocks at the failing request
  - Quote labels, use br for line breaks, color terminal states, and validate by rendering
---

# Mermaid diagrams

## Choose the diagram

Use one diagram for one claim. If a diagram only says “A then B then C”, write one line instead.

- `flowchart` for branching, gates, dependency, or a race.
- `sequenceDiagram` for hand-off, ordering, attack paths, or who sends what to whom.
- `stateDiagram` for a state machine.
- `timeline` for deployment or rollout skew.
- An indented tree or pseudocode when Mermaid adds no information.

AS-IS and TO-BE are separate blocks with the same participants and node names. The difference should be the only thing that moves.

## sequenceDiagram failure cases

Draw the happy path as the unbranched main line, top to bottom. Directly under the request that can fail, add an `alt` block that contains only that step's exceptions. Continue the happy path after `end`.

```mermaid
sequenceDiagram
  participant U as User
  participant A as App
  participant S as Server
  U->>A: submit
  A->>S: save
  alt exception — timeout
    S--xA: no response
    A-->>U: retryable error
  else exception — validation failure
    S-->>A: 422
    A-->>U: field error
  end
  S-->>A: saved
  A-->>U: success
```

Never wrap the happy path in `alt normal`. Never collect every exception at the bottom. Skipping every `alt` block must leave the happy path.

## Labels and syntax

- Quote labels with punctuation: `A["save (retry) · audit"]`.
- Use `<br/>` for a line break inside a node or label.
- Use `→`, not LaTeX arrows.
- Avoid `|` inside sequence-diagram message text.
- Use `[("name")]` for storage or queues, `{"name"}` for decisions, and `["name"]` for steps.
- In `timeline`, do not quote `section` labels. A colon separates events, so write each event deliberately.

## Terminal colors

Use the same terminal palette everywhere:

- Failure: `style N fill:#ffebee,stroke:#c62828,color:#c62828`
- Success: `style N fill:#e8f5e9,stroke:#2e7d32,color:#2e7d32`
- Degraded or recoverable: `style N fill:#fff3e0,stroke:#e65100,color:#e65100`

Mark blocked and surviving paths with `✅` or `❌` when the distinction carries the claim.

## Render validation

Validate by rendering every block before hand-off. Syntax parsing is not enough.

Preferred command when the handbook `ap` CLI is installed:

```bash
ap mermaid-check <file.md> [...]
ap mermaid-check --pr <owner/repo> <N>
```

It renders blocks in parallel (`--jobs`, default 4) with `mmdc`, or `npx @mermaid-js/mermaid-cli` when `mmdc` is absent, and passes only when each block produces a non-empty SVG within 180 seconds.

Fallback with the official CLI in real headless Chrome:

```bash
npx -y @mermaid-js/mermaid-cli@latest -i block.mmd -o block.svg
```

Do not rely on `mermaid.parse()` under jsdom. It checks grammar but cannot prove that the diagram renders.
