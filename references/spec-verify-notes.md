# spec-verify notes

Portable benchmark and model-sizing notes distilled from local formal-verification practice. These notes are advisory; the executable contract is the six-step loop in `skills/global/spec-verify/SKILL.md`.

## Model sizing

- Start with the smallest state space that exposes the ordering or ownership rule.
- Make bounds explicit: actors, retries, messages, sequence numbers, clock ticks, and outstanding operations.
- Increase one bound at a time. A sudden state explosion usually means the model carries implementation detail rather than protocol state.
- Keep symmetry reduction, constraint, or view configuration beside the model so a reviewer can reproduce the exact run.
- A small exhaustive run that covers the adversarial interleaving is stronger evidence than a large shallow run.

## Benchmark interpretation

- Record tool version or commit, host class, worker count, memory limit, model file, configuration file, and elapsed time.
- Distinguish states generated, distinct states, queue depth, and wall-clock time. Do not report only one number.
- A vacuous pass is a failed result. Every liveness or safety claim needs a non-vacuity check or a deliberate reason it cannot apply.
- Counterexamples are design evidence. Minimize them before asking a human to review.
- Replay a counterexample against the implementation when feasible. A replay failure is stronger evidence than a model-only mismatch.

## Role sizing

Use abstract tiers:

- `frontier` for choosing abstractions, invariants, theorem shape, and interpreting surprising results.
- `cross-check` for fresh-context review of whether the model says what the design says.
- `balanced` for bounded code search, proof completion, mechanical counterexample minimization, and reproducibility checks.

Do not treat proof search output as trusted without independent artifact review. Rebuild delegated proof artifacts and inspect claims, assumptions, and generated files.
