```yaml
.dag: issue-dag/2
.id: flyingrobots/wesley#1110
.kind: task
.type: decision
.blocked_by: []
.size_hours: 2
```

# Decision

```text
You are the analyst for this issue. Read all sections of this issue.
Examine each option in section 2b. Cite the evidence for each consequence.
Do not make the decision yourself unless section 2d names you.
Record the decision and the rejected options where the next reader will find them.
Write the location of that record in a comment on this issue.
Run the project's checks from AGENTS.md. Do not use --no-verify.
Read AGENTS.md and the project's code conventions before you change code.
Open a draft pull request. Link this issue. Write progress comments on the pull request.
Make the pull request ready only when all items in the Definition of Done are true and CI passes.
```

## 1. Background Context

Draft pull request #1104 fixes `normalize_schema_sdl` and `wesley normalize-sdl` so they keep explicit GraphQL operation root bindings (`query`, `mutation`, `subscription`) from `schema` definitions and `extend schema` extensions. It writes them as a canonical `schema { ... }` block. Schemas that use the implicit roots are unchanged, so their normalized SDL and content hashes stay the same.

Schemas with explicit root bindings do change. Their normalized SDL gains a `schema { ... }` block, so their content hashes change. Today those bindings are dropped during normalization, so two schemas with different root bindings can normalize to the same SDL.

The pull request is still a draft. Its CI is green, but it has only a "start" commit. The fix itself is uncommitted in a worktree.

## 2. The choice

Should explicit root bindings be preserved in normalized SDL, accepting a content-hash change for schemas that use them, and if so, how is that change released?

## 2b. Options and consequences

- **A. Preserve explicit roots and accept the hash change.** Consequence: schemas with explicit root bindings get new hashes. Anything that pins those hashes must be updated. The change needs a changelog entry under a breaking or fixed heading, and a release decision.
- **B. Preserve explicit roots, but only behind an opt-in flag.** Consequence: default hashes stay stable. Two normalization paths remain, and the bug stays the default until the flag is flipped.
- **C. Keep dropping explicit roots and document the limitation.** Consequence: no hash change. Two schemas with different root bindings still normalize identically, so the hash does not identify the schema's operation roots.
- **D. Reject explicit root bindings with a clear error.** Consequence: no hash change and no silent loss. Schemas that use explicit roots can no longer be normalized, which may break current users.

## 2c. Rests on

- Repository fixtures: 2 files with a `schema { ... }` block and 6 with `extend schema`. Whether any of them has a pinned hash is not yet checked. Check this before deciding.
- Pull request #1104's diff and tests (uncommitted in its worktree at the time of writing).
- The CHANGELOG entry in that diff, which states that implicit-root hashes are unchanged.

Still open: the number of downstream schemas that use explicit roots, and whether any pins their hashes. Neither has been measured.

## 2d. Who decides, and by when

James Ross decides. Hash stability is a public contract.

## 2e. What is blocked until then

Pull request #1104 stays draft. Pull request #1105 and other schema work do not depend on this decision.

## 2f. Reversible

Option A is reversible only by another hash change. Options B and C are reversible. Option D is reversible by removing the error.

## 3. Prerequisites

- [ ] Count the downstream and fixture schemas that use explicit root bindings, and record which of them pin a hash.

## 4. Scope

In: choosing the option, the evidence behind it, and recording the decision.
Out: merging #1104, and any release.

## 5. Why now

Pull request #1104 is ready to merge on CI alone, but it changes hashes. Merging without a decision would change a public contract by default.

## 6. Risks

- Option A changes hashes for every schema that uses explicit roots. Pinned consumers break.
- Option C keeps a silent data loss that makes two different schemas hash the same.

## 7. Definition of Done

- Each option in 2b is evidenced: fixture and downstream counts, and pinned-hash checks.
- The decision and the rejected options are recorded in a comment on this issue, and in the CHANGELOG or docs where the next reader will look.
- If option A or B is chosen, a changelog entry names the affected hashes, and the release decision is recorded.

## 8. Stakeholders

- James Ross: owns the public hash contract and the decision.
- Consumers that pin normalized hashes: affected by option A.

## 9. Related Issues

- Pull request #1104 (draft)


---- comment by flyingrobots 2026-12-10T02:31:08Z
## Decision: option A, with a canonicalization contract

James Ross decided on 2026-12-10:

- **D1: Option A.** Preserve the meaning of explicit root bindings in normalized SDL, and accept the content-hash changes that follow, in `0.4.0-alpha.3`. Correctness takes precedence over hash stability.
- **D2: Wait.** Release `0.4.0-alpha.3` only after #1104 merges. #1104 and #1106 (root resolution) are joint release prerequisites.

### Rejected options

- **B (opt-in flag):** makes correctness optional.
- **C (keep dropping, document):** documents a broken guarantee instead of fixing it.
- **D (reject explicit roots):** rejects valid GraphQL to work around a limitation that can be fixed.

### The principle

**Canonicalization must never erase a semantic distinction.** Normalize meaning, not syntax. The normalized SDL, and so the digest, represents the schema's semantic identity.

### The contract #1104 must establish and test before it merges

| Invariant | Expected result |
| --- | --- |
| Implicit roots, and explicit bindings that mean the same thing (`schema { query: Query }` with no `Mutation` or `Subscription` type) | Same normalized bytes and digest |
| Different root bindings | Different digests |
| A root left out of an explicit `schema` block while a type of the default name exists (`schema { query: Query }` beside `type Mutation`) | The absence is preserved, and the digest differs from the implicit form |
| Reordered root declarations | Same digest |
| Normalizing already-normalized SDL | Identical bytes |
| Parse, normalize, parse again | Semantics preserved |
| Existing implicit-root fixtures | Digests unchanged |
| Schema extensions, schema-level directives and descriptions | No silent information loss |

The digest compatibility change is recorded in `CHANGELOG.md` for `0.4.0-alpha.3`. #1104 and #1106 get joint regression coverage for root resolution and normalization. Taskalisk now records `flyingrobots/wesley#1040 -> flyingrobots/wesley#1035`, and every release prerequisite blocks `flyingrobots/wesley#1112`.

The decision record is this comment. #1104 will also record the contract in `CHANGELOG.md` and the normalization docs.


---- comment by flyingrobots 2026-12-10T04:13:18Z
Decision (James): option A. Keep explicit GraphQL root bindings in normalized SDL and accept new content hashes for schemas that use them. Nothing in the repo is affected (no fixture or example binds an operation root). Recorded here; #1104 is updated from main to clear the yanked-serde advisory failure, and its preflight passes locally.
