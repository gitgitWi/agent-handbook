# Example model roster

This is a shape, not a universal vendor endorsement. Copy it into a project-local roster and edit only that copy when provider aliases change.

## Durable rule

Use abstract capability tiers in contracts:

- `frontier` — hardest abstraction, planning, final judgment, high-risk review.
- `balanced` — ordinary implementation, bounded search, proof completion, verification.
- `fast` — cheap collection, classification, summaries, mechanical transforms.
- `cross-check` — independent review in fresh context, preferably across vendors or model families when available.

Omit minor version numbers. Rely on latest tier aliases such as `claude/opus`, `claude/sonnet`, and `claude/haiku`. Pin a specific version only temporarily on a measured regression, and record an expiry date plus the measurement that justifies the pin.

## Example mapping

```text
role or lens              tier         example provider alias             effort
leader                    frontier     claude/opus                        xhigh
planner                   frontier     claude/opus                        xhigh
developer:impl            balanced     claude/sonnet                      high
developer:investigate     balanced     claude/sonnet                      high
developer:spike           balanced     claude/sonnet                      high
reviewer:plan             cross-check  openai/codex or claude/opus        high
reviewer:quality          frontier     claude/opus                        high
reviewer:security         cross-check  openai/codex or claude/opus        high
reviewer:evidence         fast         claude/haiku                       medium
reviewer:browser          balanced     claude/sonnet                      high
reviewer:doc              fast         claude/haiku                       medium
foreman                   frontier     claude/opus                        high
modeler author A          frontier     claude/opus                        xhigh
modeler reviewer B        cross-check  openai/codex or claude/opus        xhigh
```

## Selection procedure

1. Read the role row and select the first candidate.
2. Check the project quota or availability gate.
3. If the candidate is unavailable, use the next candidate in the same row.
4. If every candidate is unavailable, report `DEFER` or `ABSENT` according to [protocol/reporting.md](./protocol/reporting.md). Do not substitute a weaker row silently.
5. Record the actual provider alias, effort, and degradation in the launch or report evidence.

## Independence rule

A `cross-check` reviewer must run in a fresh context. If the provider inventory cannot supply a different vendor or model family, say so explicitly. Fresh-context independence is still required; vendor independence is then degraded evidence, not a silent pass.
