---
title: Writing style
when_to_read: writing any document, PR or issue body, review comment, commit message, or code comment
summary:
  - Write plainly; one idea per sentence; keep technical terms in English
  - Write each task document once in the user or team language; never maintain a translated copy
  - Show structure with the smallest view; do not use wide tables for people; no hard wrapping
---

# Writing style

## Tone

Use plain, direct language in every language. Avoid four failures:

1. **Mannered prose.** Use the literal statement, not a metaphor. Write “a parameter worth adjusting”, not “a dial worth turning”.
2. **Verbosity.** If removing a sentence does not change the reader's next action, remove it.
3. **Over-clipping.** Do not drop the words that carry the logic. A person who was not in the room must follow the text in one read.
4. **Over-translated technical terms.** Keep established development terms in English: `header`, `cache`, `stream`, `endpoint`, `payload`, `retry`, `throttle`, `polling`, `cookie`, `table`. Write the sentence around them in the reader's language.

Korean work documents use plain noun-form endings where natural. Do not use honorific narration in operating documents.

## Language — one document, one language, one copy

- Write shared agent-facing guides and skills in English.
- Write task documents (`intent.md`, `spec.md`, `plan.md`) once in the user or team's language.
- Never maintain a translated duplicate. Retired shapes are language-suffixed duplicates of briefs, plans, and task lists.
- A decision for a person keeps its options: recommendation, alternatives, and the reason for each.
- Do not rewrite old documents only for style. Fix style when touching the document for another reason.

## Show, do not narrate

When structure already exists, show it in that structure. Pick the single smallest view that carries the point.

```text
view                      form                                                   question it answers
algorithm or policy       pseudocode in a text fence                             what happens, in what order
runtime control flow      indented call tree in a text fence                     what fires next
UI structure              component tree                                         where state lives
change scope              shallow file tree with [ADD] [MODIFY] [DELETE]         what changed and why
interaction or branching  one Mermaid flowchart or sequenceDiagram               what calls what and where it branches
change to an existing     the same tree or list as a diff fence                  what moved
shape
```

Rules:

- A diagram is body text, not decoration. Do not repeat it in prose.
- Prose carries what a view cannot carry: why this option was chosen.
- Do not add a diagram that only says “A then B then C”; write one line instead.
- Put each view beside the text it supports.
- If the shape already exists and the point is what changed, use a `diff` fence.
- Verify Mermaid by rendering. See [mermaid.md](./mermaid.md).

## Tables — not for people

A document a person reads has no Markdown table of two or more columns and no space-aligned table inside a code block.

Use this instead:

- One list item per row.
- Other cells as sub-items in the form `<field>: <value>`.
- A shallow tree for containment or ownership.
- Pseudocode for sequence or policy.

Machine-generated output is exempt. The only planned human-facing exception is the AS-IS / TO-BE screenshot comparison in `pr-writer`.

Agent-only notes may use at most two columns. A third column means a bullet list.

## Guide compression

Guides and skills are read repeatedly. Keep only what a frontier model would not already know.

Keep:

- Project-specific decisions, ownership, commands, paths, ids, measured constraints, stop conditions, and exit codes.
- One-line directives where no tool enforces the practice.

Cut:

- General engineering education.
- Repeated self-check prose that duplicates the procedure.
- Style already enforced by a formatter or linter.
- Long examples for basic practice.

## Line breaks

No hard wrapping for column width. One paragraph, list item, PR body line, issue body line, or code comment is one line. Code fences follow the formatter of that language.
