# Watson first deposition: bs-wesley-pr1106-r1

- Case: `bs-wesley-pr1106-r1`, round 1, review basis FULL
- Target: flyingrobots/wesley PR #1106, range `4a9b8a91c79142d504bec45305dccf5e326c4072..e909533f881c777deea7a3e4e4f129080cdd75c8`
- Phase: first deposition (blind reader assessment). No execution.
- Written: 2026-12-10T02:50Z (UTC)
- Voice: plain

## 1. Declarations

Prior exposure: none to this PR, its branch or its sibling testimony. I had no
knowledge of the wesley codebase in this context beyond what is listed below.

I read:

- The role packet (`packets/watson.md`).
- `git log` and `git diff` of the range; the full head versions of
  `crates/wesley-core/src/adapters/apollo/schema_roots.rs` and
  `crates/wesley-core/tests/explicit_schema_roots.rs`; the README and CHANGELOG
  hunks.
- Callers of the root model at head: `crates/wesley-core/src/adapters/apollo.rs`
  (`compile_operation_artifact`, lines 245-300) and
  `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs` (lines 50-90).
- Downstream consumers of `list_schema_operations_sdl`, found by `git grep`:
  `crates/wesley-bin/src/emit.rs` (lines 55-90), `crates/wesley-bin/src/schema.rs`
  (lines 85-100), `crates/wesley-bin/src/doctor.rs` (minimal SDL), and
  `crates/wesley-emit-rust/src/lib.rs` (lines 50-80). I saw by grep, but did not
  read in full, the same root-type filter in `wesley-emit-typescript` and
  `wesley-emit-codec`.
- Front-office snapshots: `pr-body.md`, `pr-comments.json`, `issue-1040.json`,
  `issue-1110.json`, `issue-1115.json`, `pr-checks-0248.txt`,
  `hygiene-48458881142-failed.log` (searched, not read in full), and the
  `prettier/` probe directory (`COMMANDS.md`, `prettier.diff`). I did not open
  `pr.diff`; I used `git diff` on the same range instead.

I ran no probes, builds or tests. I did not read the GraphQL specification or
graphql-js in this phase; where I mention the specification I am relying on the
issue and PR text and on my general knowledge, and I label that.

Not read: anything under `evidence/holmes`, `evidence/moriarty`, or other
`bs-wesley-*` directories.

## 2. Evidence manifest

Repository objects at head `e909533f881c777deea7a3e4e4f129080cdd75c8`:

| Path | Blob |
| --- | --- |
| `crates/wesley-core/src/adapters/apollo/schema_roots.rs` | `a30f184c1ec4a835afdddb3a969e5dea5af66f49` |
| `crates/wesley-core/tests/explicit_schema_roots.rs` | `48f6efa2e1f2a568e930cc9dd9d9d5c108c15fec` |
| `crates/wesley-core/README.md` | `e79d5b34865f62dc4932fdcff32d06aedcad69a2` |
| `CHANGELOG.md` | `606725699f4286f16b5c7c60fbcea5f47c347c2a` |
| `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs` | `5b9baf0f12ae283dbda72568154339c77ad5c10e` |
| `crates/wesley-core/src/adapters/apollo.rs` | `81cfe565b52e249d6bbf186f528c18150edaf4ce` |
| `crates/wesley-emit-rust/src/lib.rs` | `4cb074241d9eeca70ecaf181b0b7766f8189c8da` |
| `crates/wesley-bin/src/emit.rs` | `c13fb525363acdfc47b9e272ff90e8be696fd7ca` |
| `crates/wesley-bin/src/schema.rs` | `68846197f7fe9e6062f7e8591941e0b5177d84a3` |

Front-office files (SHA-256), retrieved by the front office around 2026-12-10T02:47Z:

| File | SHA-256 |
| --- | --- |
| `pr-body.md` | `9d2901f8b8b26af0bf8daa3510c6d395e08ab46deedd51b58e90422b60a4a15b` |
| `pr-comments.json` | `225dd51845a4bf2cb691533b7d2e0a23bf31dd31c20001a42c09e29a08b88021` |
| `issue-1040.json` | `a9c920999050825161a6eff391d137cc92d0714abed63f3e3e952f2ab1f6a32d` |
| `issue-1110.json` | `7101df690533d375efd55645a9561a7340332eb4fdd5190a373bc648ef839afb` |
| `issue-1115.json` | `5527b6e00824476b96eee789b1704d1707d5f50c97a374917390b4df5b422760` |
| `pr-checks-0248.txt` | `cd6e456f1819a5fc160c15c0bd5ad006b7894620ff55499c6bba67f868aef3a4` |
| `hygiene-48458881142-failed.log` | `275cbed776d7d18d7563f959a36c902b3964142d7ea4daa9295c8ddf767ba4c5` |
| `prettier/COMMANDS.md` | `820e8acfa27d92123bb170c51d0dfbc356ec4df394a47f6c6da09aa4ba95a0a9` |
| `prettier/prettier.diff` | `0de12eba18083abe394aa4d629cb45121d598ffced8cb405abb5d072d3994ca6` |

The diff stat for the range is four files: `CHANGELOG.md` (+2),
`crates/wesley-core/README.md` (+3/-1), `schema_roots.rs` (+94/-53 net 147
lines touched), and the new test file (+389). The merge of `origin/main` brought
no other files into the range.

## 3. Audiences

- Maintainer deciding the merge (needs: does it do what #1040 asks, is it
  honestly described, is CI clean, what follow-ups exist).
- Author of PR #1104 (needs: a root model to build normalized SDL on, and a
  correct statement of when a `schema` block can be omitted, consistent with the
  #1110 contract).
- Users of `wesley-core` (library callers of `list_schema_operations_sdl`,
  `compile_operation_artifact`, `resolve_operation_selections_with_schema_input`)
  and, one step out, users of the `wesley` CLI and the emitter crates, whose
  output is derived from `list_schema_operations_sdl`.

## 4. Per-perspective answers

### Maintainer

Can I tell what changed? Yes. The PR body states the problem, the rule it
adopts, the new error text, and which tests were red where. The code matches the
description: `resolve_root_types` starts from no roots when any `SchemaDefinition`
exists and from object types named `Query`/`Mutation`/`Subscription` otherwise,
then applies `schema` and `extend schema` bindings in document order
(`schema_roots.rs` lines 138-165, 167-187). `root_for_operation` now returns
`Schema does not define a <kind> root operation type` for an absent slot (lines
around 96-115). Both callers I checked go through it.

Do I need to do anything? Three things a careful maintainer would want to know
and cannot learn from the PR body:

1. CI at head is not green. `pr-checks-0248.txt` shows "Repository hygiene
   preflight: fail", and the log shows Prettier rejecting
   `crates/wesley-core/README.md`. The front office's own Prettier run (REPORTED,
   `prettier/COMMANDS.md`) attributes it to the Table 1 column width, which the
   PR changed by replacing the widest cell. The PR body ticks "`cargo xtask
   preflight` passes" and the second comment says the pre-push hook passed. Both
   may be true locally; neither tells the reader that the repository hygiene
   check fails. Two other checks (Rust product preflight, CodeQL Rust) were
   still pending at the snapshot. See W-F-1.
2. The known invalid-schema gap is tracked as #1115, but the PR body does not
   link it, and its checklist line says follow-on work: "none identified". See
   W-F-6.
3. Whether a `schema` definition that omits `query` is meant to be accepted.
   See W-F-5.

The red evidence for the first four tests is the original author's report, not
replayed; the body says so plainly ("They were not replayed in this update").
I could tell that from the text. Whether it satisfies the "RED/GREEN evidence"
acceptance criterion is for the front office.

### Author of PR #1104

Can I tell how to build on this? Mostly. The body names `resolve_root_types`
and `RootTypes::root_type_name`, both `pub(super)` in
`adapters::apollo::schema_roots`. `normalize_schema_sdl` lives in
`adapters/apollo.rs`, the parent module, so it can call them.

The body also gives me a rule: "A schema needs no `schema` block in normalized
SDL exactly when, for every kind, that slot equals the default name if an object
type of that name exists, and is `None` otherwise." If I followed that rule
literally I could do the wrong thing:

- It is stated as "exactly when" but considers only root bindings. The #1110
  decision says schema-level directives and descriptions must not be silently
  lost, and the CHANGELOG at head records that `schemaDirectives` are preserved
  in the IR (#1079). A `schema @something { query: Query }` block meets the
  stated condition and still carries information. See W-F-4.
- "If an object type of that name exists" is not something `RootTypes` exposes.
  The resolver's actual rule is "defined or extended in the document"
  (`implicit_root_types`, object definitions and object extensions only). I
  would have to recompute it, and the shortened wording ("exists") does not tell
  me whether an `extend type Mutation` with no base definition counts. The code
  says it does.

### wesley-core library user

Can I tell whether my results change? Partly. The CHANGELOG says explicit
schemas no longer pick up unbound `Query`/`Mutation`/`Subscription` objects and
that "a mutation or subscription against a schema without that root now fails"
with the new message. Two gaps:

- Queries are affected too, and the CHANGELOG does not say so. An explicit
  `schema { mutation: ... }` with an ordinary `type Query` now fails a
  shorthand query (`explicit_mutation_only_schema_omits_ordinary_query_object`,
  test file lines 106-140). An implicit schema with no `Query` type also now has
  no query root. See W-F-2.
- The README says that without a `schema` definition, `extend schema` bindings
  "add to or replace" the default roots. The CHANGELOG says only that they "add
  to the default roots". The replacement case is the one #1115 says the
  specification forbids and plans to reject. See W-F-3.

### wesley CLI and emitter users

Can I tell whether my generated output changes? No. `wesley schema operations`,
`wesley emit *` and the emitter crates take their operation list from
`list_schema_operations_sdl` (`wesley-bin/src/emit.rs` around line 65,
`schema.rs` around line 94). The Rust emitter skips any IR type whose name
appears as a `root_type_name` in that list (`wesley-emit-rust/src/lib.rs` lines
61-69), and grep shows the same pattern in the TypeScript and codec emitters.
For an explicit schema with an unbound `type Mutation`, after this PR the
mutation operations disappear from the output and `Mutation` is emitted as an
ordinary struct/type instead. That follows from the fix and is arguably correct,
but the CHANGELOG entry names only three `wesley-core` functions, and the PR's
"Format and API compatibility" section names only catalog listing and artifact
compilation. See W-F-7. Basis: source reading plus inference; not executed.

## 5. Findings

Severity and disposition below are my reader assessment for the front office to
adjudicate; I prescribe no repairs.

### W-F-1: CI hygiene failure is not visible from the PR text

- Status: CONFIRMED (that CI reported a failure at the snapshot; the cause is REPORTED by the front office probe)
- Basis: REPORTED (`pr-checks-0248.txt`, `hygiene-48458881142-failed.log` lines 510-519, `prettier/COMMANDS.md`, `prettier/prettier.diff`); SOURCE (PR body checklist)
- Impact: maintainer reads "`cargo xtask preflight` passes" and the comment's "pre-push hook passed" → may believe the branch is clean → merges with a failing required check, or is surprised by it. Acceptance criterion "Nothing on the default branch breaks (build, tests, lint)" is implicated.
- Severity: LOW (formatting only; no behavior), but it bears directly on an acceptance criterion.
- Origin: INTRODUCED (README table cell change)
- Disclosure: UNDISCLOSED to the maintainer in the PR text
- Suggested disposition: front office to decide; the criterion makes it decision-relevant.
- Next check: confirm the current check state at head and whether "Rust product preflight" completed.

### W-F-2: CHANGELOG understates the new failure to mutation and subscription

- Status: CONFIRMED (text versus tests)
- Basis: SOURCE (`CHANGELOG.md` new entry; test file lines 106-140; `schema_roots.rs` `implicit_root_types`)
- Impact: a library user with an explicit schema that binds only `mutation` (or an implicit schema without `type Query`) reads that only mutations and subscriptions are affected → does not check query compilation before upgrading → queries that previously compiled now fail.
- Severity: LOW
- Origin: INTRODUCED
- Disclosure: UNDISCLOSED in CHANGELOG; the test name shows it to a code reader.
- Next check: none needed beyond reading.

### W-F-3: README documents "replace" for implicit roots, which #1115 treats as invalid

- Status: CONFIRMED (text)
- Basis: SOURCE (README new paragraph: "`extend schema` bindings add to or replace them"; CHANGELOG: "add to the default roots"; `issue-1115.json`; PR body "Failure modes")
- Impact: a schema author reads the README as permission to rebind an implicit root with `extend schema { mutation: Other }` while keeping `type Mutation` → writes such schemas → they break when #1115 lands. README and CHANGELOG also disagree.
- Severity: LOW
- Origin: INTRODUCED (the README text is new; the behavior is pre-existing and out of scope per the header)
- Disclosure: the PR body discloses the behavior as unhandled; the README presents it as a rule.
- Relevance to scope: #1115 is excluded "unless this PR makes it worse". Documenting the forbidden case as supported is the one way this PR touches it.

### W-F-4: Guidance to #1104 says "exactly when" but ignores schema directives and descriptions

- Status: CONFIRMED that the text omits them; HYPOTHESIS that #1104 would act on it
- Basis: SOURCE (PR body "Approach" last paragraph; `issue-1110.json` decision table row "Schema extensions, schema-level directives and descriptions: No silent information loss"; CHANGELOG #1079 entry at head)
- Impact: #1104 author follows the stated condition → omits a `schema` block that carries a directive or description → loses information and changes semantic identity, contrary to the #1110 contract. Also the "exists" wording differs from the code's "defined or extended" rule, which `RootTypes` does not expose.
- Severity: MODERATE if acted on (hash contract is public per #1110); likelihood unknown, since #1104 is excluded from scope.
- Origin: INTRODUCED (PR body text)
- Disclosure: N/A (it is the guidance itself)
- Next check: whether #1104's own contract tests cover schema directives independently of this guidance.

### W-F-5: Unclear whether a schema definition without a query root is meant to be accepted

- Status: HYPOTHESIS (reader cannot tell intent)
- Basis: SOURCE (test file lines 106-127 lists operations successfully for `schema { mutation: RootMutation }`); my general knowledge that GraphQL (October 2021, section 3.3.1) requires a query root operation type. I did not re-read the spec text in this phase.
- Impact: maintainer and #1104 author cannot tell whether accepting a query-less explicit schema is intended, a known gap, or an oversight; the new test pins the acceptance as behavior. The acceptance criterion says root resolution follows the specification. Before this PR such a schema still had a `Query` default slot; after it, Wesley represents a schema with no query root and accepts it.
- Severity: UNKNOWN
- Origin: UNKNOWN (validation was never present; the state is newly reachable)
- Disclosure: UNDISCLOSED
- Next check: Holmes or the front office to check the spec text and whether lowering elsewhere rejects a missing query root.

### W-F-6: Follow-up #1115 not linked; checklist says none identified

- Status: CONFIRMED
- Basis: SOURCE (PR body checklist "Follow-on work is filed as issues (none identified)"; "Failure modes" describes the #1115 case; `issue-1115.json` says it was found on PR #1106)
- Impact: maintainer reading only the PR cannot tell the gap is tracked.
- Severity: INFORMATIONAL
- Origin: INTRODUCED

### W-F-7: Generated output and CLI changes not mentioned

- Status: CONFIRMED by source reading of the consumers; the output change itself is INFERENCE, not executed
- Basis: SOURCE (`wesley-bin/src/emit.rs`, `schema.rs`, `wesley-emit-rust/src/lib.rs` lines 61-69) + INFERENCE
- Impact: CLI or emitter user with an explicit schema and an unbound `type Mutation`/`Subscription` regenerates code → operations vanish and a new ordinary type appears → unexplained diff; CHANGELOG names only `wesley-core` functions.
- Severity: LOW (change is toward correct behavior; affects only schemas that relied on the bug)
- Origin: EXPOSED (downstream behavior follows from the core fix)
- Disclosure: UNDISCLOSED to CLI and emitter users
- Next check: a run of `wesley emit rust` on such a schema at base and head would turn the inference into evidence.

### W-F-8: Stale function name in the first progress comment

- Status: CONFIRMED
- Basis: SOURCE (`pr-comments.json` first author comment names `extract_root_types_from_doc`; it exists at `8a610a9c` and is `resolve_root_types` at head)
- Impact: a reader of comments only might look for a function that no longer exists. The PR body and the later comment use the current name.
- Severity: INFORMATIONAL

### W-F-9: "Merged with a merge commit" line in a draft PR body

- Status: CONFIRMED (text); meaning ambiguous
- Basis: SOURCE (last line of `pr-body.md`)
- Impact: a skimming reader could take it as a statement that the PR has been merged, or as a merge-method instruction. It appears to describe how `origin/main` was brought in.
- Severity: INFORMATIONAL

### Observation (not a finding): blame attribution for a missing query root

In `resolve_operation_selections_with_schema_input`, a missing root of any kind
is reported as `SelectionInput::Operation`. For a missing mutation or
subscription root that is reasonable. For an implicit schema with no `type
Query`, the schema is arguably the faulty input. The PR body states the
Operation attribution, so it is disclosed. I note it only because a consumer
routing errors by input would blame the operation. Basis: SOURCE
(`selection_coordinates.rs` lines 67-69).

## 6. What I could follow cleanly

- The core rule and its implementation match each other and the PR body.
- The tests execute the public APIs (`list_schema_operations_sdl`,
  `compile_operation_artifact`, `resolve_operation_selections_with_schema_input`)
  and assert on exact error area and message. None is a string search over
  source.
- Each #1040 acceptance item has a named test: explicit query-only with ordinary
  `Mutation` (lines 8-55), the subscription control (57-104), the implicit
  control (142-192), explicit custom roots (194-235), extension filling one slot
  without populating others (237-291), and extension on an implicit schema
  keeping defaults (332-389).
- No existing test file is edited; the range diff confirms only the new test
  file changed under `tests/`.
- The PR body is candid about which red runs were replayed and which were
  reported.

## 7. Limits

- Reader simulation, not a usability study, and not a correctness review against
  the specification or graphql-js.
- No execution: I did not confirm the test results, the emitter output change
  (W-F-7), or the CI cause (W-F-1 relies on the front office probe and CI log).
- I did not read `wesley-emit-typescript` or `wesley-emit-codec` beyond grep hits.
- CI state is as of the snapshot; two checks were pending.
