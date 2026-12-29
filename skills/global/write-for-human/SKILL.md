---
name: write-for-human
description: Write a document a person will read and act on — a decision request, proposal, technical overview, report, retrospective, or release note. Conclusion first, then the smallest view that carries each point. Write once in the reader's language; never maintain a translated copy. Use whenever the reader is a human, even for a two-paragraph note.
---

# write-for-human

The reader was not in the room. They read once, stop at the first heading that answers their question, and decide.

Tone, language, the View catalogue, tables, and line breaks: [guides/writing-style.md](../../../guides/writing-style.md). Mermaid rules: [guides/mermaid.md](../../../guides/mermaid.md). Do not duplicate those rules here.

## 0. Which document, which shape

- **decision request** — conclusion → what happened → decisions → reasons → omissions — [templates/decision.md](./templates/decision.md)
- **proposal** — one-line summary → background → structure → scope → effect → schedule and cost → risk → decision — [templates/proposal.md](./templates/proposal.md)
- **technical overview** — architecture → flow → boundaries → terms — [templates/tech-overview.md](./templates/tech-overview.md)
- **report, retrospective, audit** — conclusion → changes → measurements → omissions → waiting decisions — [templates/report.md](./templates/report.md)
- Anything else: use the decision-request shape — conclusion, evidence, choice, omissions.

## 1. Non-negotiables

1. Put the conclusion in the first sentence: recommendation, verdict, or state.
2. Every heading answers one reader question in reading order.
3. Show structure; do not narrate it. A paragraph is at most three sentences and holds only what a view cannot: why this option.
4. Use the smallest view that carries the point.
5. A decision keeps its options. Each option is a list item with cost, risk, and reason. Do not drop an alternative to steer the reader.
6. Write once in the reader's language. Never write a translated duplicate.
7. Use no Markdown table of two or more columns in a human-facing document. Machine output is exempt. The PR screenshot comparison is the only planned exception.
8. Numbers carry source and date. A number without a source is labelled a preference.
9. One paragraph or list item per line; no hard wrapping.

## 2. Procedure

```text
write(doc)
  reader   = one person or role, one action they must take
  outline  = headings phrased as the reader's questions
  for each heading
    pick the smallest view from the writing-style View catalogue
    write prose only for why this option
  decisions → recommendation first, alternatives kept, cost and risk explicit
  omissions → name what was not done and why
  numbers   → source plus date
```

Concrete gates before hand-off:

- Every Mermaid block renders. Use `ap mermaid-check` where available.
- Every decision has recommendation and at least one alternative or an explicit reason there is none.
- Every measurement names source and date.
- Every table-shaped section has been rewritten as bullets unless it is the PR screenshot exception.
