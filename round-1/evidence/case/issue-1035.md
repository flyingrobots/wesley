```yaml
.dag: issue-dag/2
.id: flyingrobots/wesley#1035
.kind: task
.type: bug
.blocked_by: [flyingrobots/wesley#1040]
.size_hours: 4
```

## Outcome
Preserve GraphQL operation root bindings in Wesley normalized SDL.

## Scope
The cited behavior and its focused regression or contract witness.

## Out of scope
Changes outside the cited interface.

## Prerequisites
None.

## Safe intermediate state
Exercise the focused fixture against the supported entry point.

## Acceptance
- [ ] Normalize a schema with an explicit custom query root and a mutation root added by an extension. Re-lowering or listing operations preserves both bindings, and a second normalization is byte-identical. Include an implicit-root schema as a control and document the effect on normalized hash evidence.

## Background
[Review finding](https://github.com/flyingrobots/wesley/pull/389#discussion_r2794892506).

## Observed
The native normalizer accepts schema definitions and extensions without panicking, yet drops their operation bindings. A custom query and mutation fixture listed two operations before normalization and zero after re-reading the normalized output. Existing work covers directive declarations in flyingrobots/wesley#1030 and diff reporting in flyingrobots/wesley#1032. [Source](https://github.com/flyingrobots/wesley/blob/6b2c4814dafaa81a6db12c6e4a3576ca5cb6eea1/crates/wesley-core/src/adapters/apollo.rs#L109).

## Expected
Normalize a schema with an explicit custom query root and a mutation root added by an extension. Re-lowering or listing operations preserves both bindings, and a second normalization is byte-identical. Include an implicit-root schema as a control and document the effect on normalized hash evidence.

## Reproduction
Current source was inspected at the linked revision. A focused fixture independently verifies the behavior.

## Blast radius
The cited implementation or contract. Production exposure is unmeasured.

## Hypothesis
Retain a fixture for the cited boundary.

## Diagnosis

## Contracts touched
The cited behavior. Determine any version implications during diagnosis.

## Docs and changelog
Record verified behavior changes as the repository requires.

## Risks
A check may pass without observing the reported behavior. Require a witness that distinguishes the expected outcome.

## Definition of Done
The finding has a retained disposition and the acceptance witness passes.

