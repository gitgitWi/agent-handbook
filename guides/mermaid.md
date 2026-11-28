---
title: Mermaid diagrams
when_to_read: choosing or checking a diagram for a technical document
summary:
  - Choose a diagram that exposes a branch, interaction, or relationship.
  - Render the diagram before you hand off the document.
---

# Mermaid diagrams

Use a diagram when the reader must see how parts relate. Use a sentence or list for a straight sequence with no branch.

- `flowchart`: show decisions and their outcomes.
- `sequenceDiagram`: show which actors send or receive messages and in what order.
- `erDiagram`: show relationships between data entities and their cardinality.
- `journey`: show what a user does across stages of a workflow.

Use stable diagram types. Give nodes short identifiers and put reader-facing labels in quotes when they contain punctuation or non-ASCII text. Close each `subgraph` with `end`. Place the diagram beside the text it supports. Explain the reason for a choice in prose; do not repeat the diagram.

Render the diagram in the target viewer before handoff. A syntax check does not confirm that the layout works. Check that labels, arrows, and branch outcomes are readable. See [writing style](./writing-style.md#show-do-not-narrate) for when to use a different format.

Adapted from the [Council Flow Mermaid reference](https://github.com/gitgitWi/council-flow/blob/667f4bbb6da125172abec827e82df8b6f092a5ab/references/mermaid.md).
