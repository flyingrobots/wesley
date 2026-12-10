# HOLMES: initial inquiry, case bs-wesley-pr1106-r3-retro

Role: Holmes investigator (plain voice). Phase: initial inquiry. Tier: standard.
Subject: `git diff 4a9b8a91c79142d504bec45305dccf5e326c4072..dc4928fdcc1148c68827347b52df6a5600d79f5f` in flyingrobots/wesley (merge commit dc4928fd, base is its first parent).

This report holds claims (H-C-n) and findings (H-F-n). It issues no decision and no Repair Menu.

## 1. Reading and execution basis

### Read (SOURCE)

- The role packet, in full.
- The four changed files at dc4928fd, in full: `CHANGELOG.md` (the added entry), `crates/wesley-core/README.md` (the changed table and paragraph), `crates/wesley-core/src/adapters/apollo/schema_roots.rs`, `crates/wesley-core/tests/explicit_schema_roots.rs`.
- Callers and readers of the root model at dc4928fd: `crates/wesley-core/src/adapters/apollo.rs` L225-L330, `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs` L1-L140, `crates/wesley-bin/src/{schema.rs,emit.rs,operation.rs}` call sites, `crates/wesley-emit-rust/src/lib.rs`, `crates/wesley-emit-codec/src/lib.rs`, `xtask/src/bench_ir.rs` L240-L260. A repository-wide search for `RootTypes`, the resolver function names and the literals `"Query"`, `"Mutation"`, `"Subscription"` in Rust sources.
- `AGENTS.md`, `docs/testing-standard.md` and `docs/rust-standard.md` in the worktree, in full.
- Snapshots `front_office/issue-1040.json`, `issue-1115.json`, `issue-1110.json` (bodies).
- Commit messages of the eight non-merge commits in base..pr_head (`git log`).
- GraphQL specification, October 2021, section 3.3 (fetched to `spec-oct2021.html`, text extract in `spec-oct2021-3.3-extract.txt`).
- graphql-js v16.9.0 `src/utilities/buildASTSchema.ts`, `src/validation/rules/UniqueOperationTypesRule.ts`, `src/utilities/extendSchema.ts` (fetched to this directory).

### Ran (EXECUTED), all in the assigned worktree with the assigned `CARGO_TARGET_DIR` and `CARGO_INCREMENTAL=0`

| Run | Command | Source state | Exit | Output |
| --- | --- | --- | --- | --- |
| 01 | `cargo test -p wesley-core --test explicit_schema_roots` | head | 0 (9 passed) | `run-01-head-explicit_schema_roots.txt` |
| 02 | `cargo test -p wesley-core --test holmes_probe -- --nocapture --test-threads=1` | head + probe | 0 | `run-02-head-probe.txt` |
| 03 | `cargo test -p wesley-core --test explicit_schema_roots` | `schema_roots.rs` from base 4a9b8a91 | 101 (5 failed, 4 passed) | `run-03-base-explicit_schema_roots.txt` |
| 04 | probe as run 02 | `schema_roots.rs` from base | 0 | `run-04-base-probe.txt` |
| 05 | `explicit_schema_roots` | mutant `implicit-roots-ignore-type-extensions` | 101 (1 failed) | `run-05-...txt` |
| 06 | `explicit_schema_roots` | mutant `implicit-roots-always-default` | 101 (1 failed) | `run-06-...txt` |
| 07 | `explicit_schema_roots` | mutant `extension-counts-as-definition` | 101 (1 failed) | `run-07-...txt` |
| 08 | `git status --porcelain` after restoring head bytes and removing the probe | head | 0, empty output | `run-08-git-status-after-restore.txt` |
| 09 | `cargo test -p wesley-core` | head | 0 (all test binaries ok) | `run-09-head-wesley-core-all.txt` |

_Table 1. Executions performed in this case. Runs 02 to 09 come from `run_probes.sh`; its console log is `run_probes.log`._

The probe is `holmes_probe.rs`: 18 schema cases printed through the three public entry points, and a sweep that lists operations for all 47 `.graphql` files in the repository. It asserts nothing; this report reads its stdout. The three mutant sources and the base and head copies of `schema_roots.rs` are saved beside it. Mutants are calibration, not historical reproduction.

Isolation: a separate detached worktree only. Network was used for four `curl` fetches (specification and graphql-js sources). No credentials read. `schema_roots.rs` was overwritten four times and restored from `git show dc4928fd:`; the untracked probe was removed; a final `git status --porcelain` in the worktree printed nothing.

### Not inspected

- The pull request page #1106, its comments, any `baker-street/*` branch, sibling case directories, PR #1104. `front_office/pr-meta.json` was not opened: it is not in the listed snapshots and may carry the pull request body or review text.
- `cargo xtask preflight`, other crates' tests, Clippy, formatting, the Node package: not run (reserved to the front office).
- The `wesley` CLI binary was not built or run. CLI claims rest on source.

### Prior exposure

Commit messages f1568268 and 0bd489f7 (git history, which the packet authorizes) name round-1 finding labels F-1, F-2, F-3, F-5 and F-10 with one-line descriptions. I read those lines. I did not read any round-1 report. I am not a blind witness with respect to those five labels.

### Citation identities

Repository citations use the form `path#Lstart-Lend` at commit dc4928fd. Blob IDs: `schema_roots.rs` d0b2b0d07a042a09dc01e8814722300b5becbed8; `explicit_schema_roots.rs` ef8c87d7927ba5aea3c26de8fd82be39438bff1f; `CHANGELOG.md` f1f4f4eabd64d2cf592d5569d4788d6b97854132; `crates/wesley-core/README.md` 11ee6c6b1b8b0af013e5ac2337d79163a5e02917; `adapters/apollo.rs` 81cfe565b52e249d6bbf186f528c18150edaf4ce; `selection_coordinates.rs` 5b9baf0f12ae283dbda72568154339c77ad5c10e; `docs/rust-standard.md` 506a626ba0dc0794a31dce3acf30c89d6fb27002; `docs/testing-standard.md` e16d84e477a3692842335f94ad28d1887a68f2e8; `xtask/src/bench_ir.rs` 23596ed5faf461a0bbdb4a10617d135d8acdae19.

## 2. Claims

### Issue #1040 acceptance

**H-C-1.** A schema with an explicit query root and an ordinary object named `Mutation` does not list that object's fields as mutation operations.
Source: issue #1040 Acceptance. Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
Evidence: `crates/wesley-core/tests/explicit_schema_roots.rs#L8-L29` passes at head (run 01) and fails at base at L26 with `left: 2, right: 1` (run 03). Mechanism: `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L137-L150` starts from empty slots when a `SchemaDefinition` exists.
Limits: one fixture plus probe cases P08 and P12.

**H-C-2.** Compiling such a mutation returns a specific diagnostic.
Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
Evidence: `explicit_schema_roots.rs#L31-L41` passes at head; the message `Schema does not define a mutation root operation type` comes from `schema_roots.rs#L105-L114`. On base source the same compile succeeds (probe P08, run 04: `compile : mutation { a } => OK kind=Mutation`).
Limits: in run 03 the test stops at L26, so the base run never reaches L31-L54. Red for those later assertions is shown by the probe, not by the test itself.

**H-C-3.** A corresponding subscription omission control exists and passes.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `explicit_schema_roots.rs#L57-L104`; run 01 ok; run 03 red at L75.

**H-C-4.** A normal implicit-root control exists; schemas in the implicit form keep the standard implicit roots.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `explicit_schema_roots.rs#L142-L192` passes at head and at base (runs 01, 03). The fixture sweep gives an identical listing at base and head for all 47 repository `.graphql` files (`diff` of the `SWEEP` lines of runs 02 and 04 is empty).
Limits: the sweep covers operation listing only, on the repository's fixtures only.

**H-C-5.** Explicit roots and extension-declared roots are covered, and filling an omitted slot through an extension does not populate other slots.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: `explicit_schema_roots.rs#L194-L235` and `#L237-L291`; run 01 ok; the extension test is red at base at L262 (`left: 3, right: 2`).

**H-C-6.** The scope item "schema-aware selection where it shares the same root resolver" is met: selection resolution uses the same resolver.
Assessment: SUPPORTED. Basis: SOURCE, EXECUTED. Evidence: `selection_coordinates.rs#L60-L69` and `adapters/apollo.rs#L260-L266` both call `extract_root_types`, which calls `resolve_root_types` (`schema_roots.rs#L118-L121`); `list_schema_operations_sdl` calls it at `schema_roots.rs#L25`. Probe cases P04, P05, P08, P10, P11, P12 return the same diagnostic from compile and from selection.

### Specification

**H-C-7.** For valid schemas, root resolution follows GraphQL October 2021 sections 3.3.1 and 3.3.2.
Assessment: SUPPORTED for the cases examined. Basis: SOURCE, INFERENCE, EXECUTED.
Reasoning: section 3.3.1 lets the schema definition be omitted when the roots are named `Query`, `Mutation`, `Subscription`, and makes mutation and subscription optional; section 3.3.2 lets an extension add operation types (`spec-oct2021-3.3-extract.txt`). Head gives: implicit form, default-named object types are roots; explicit form, only bound kinds; extension adds a kind (tests above; probe P07, P16).
Limits: finite cases. Invalid schemas are accepted in several forms (H-F-1, H-F-5); the criterion is scoped to valid schemas.

**H-C-8.** The quotations in the test comments at `explicit_schema_roots.rs#L334-L340` match the specification text.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: section 3.3.2 reads "Schema extensions are used to represent a schema which has been extended from an original schema. For example, this might be used by a GraphQL service which adds additional operation types".

### README (`crates/wesley-core/README.md#L52-L52`)

**H-C-9.** "An operation kind it leaves out has no root, even when a type named `Query`, `Mutation` or `Subscription` exists."
Assessment: SUPPORTED. Basis: EXECUTED (tests; P08, P10, P12).

**H-C-10.** "Without a `schema` definition, the roots are the object types named `Query`, `Mutation` and `Subscription` that the document defines or extends, and `extend schema` bindings can add the kinds those types leave out."
Assessment: SUPPORTED. Basis: EXECUTED, SOURCE. Evidence: `schema_roots.rs#L181-L199`; P04 (an interface named `Mutation` is not a root), P16 (extension-only `Query` is a root), test at `explicit_schema_roots.rs#L332-L389`.

**H-C-11.** "A binding for a kind that already has a root replaces it: it replaces an implicit default wherever that type appears, and among several bindings for one kind the last in document order wins."
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: P01 (implicit `Mutation` replaced by `Other`), P02 (extension after definition wins), P03 (definition after extension wins), P15.
Limits: no maintained test pins this; that is consistent with #1115 planning to change it.

**H-C-12.** "graphql-js does not accept this: it rejects a second binding of a kind, and without a `schema` definition it keeps the type of the default name."
Assessment: SUPPORTED. Basis: SOURCE (graphql-js v16.9.0, not executed).
Evidence: `graphql-js-UniqueOperationTypesRule.ts` reports "There can be only one ${operation} type in schema." for a second binding in one document; `graphql-js-buildASTSchema.ts` L59-L79 assigns the types named `Query`, `Mutation`, `Subscription` over any extension binding when `config.astNode == null`.
Limits: one graphql-js version; read, not run.

**H-C-13.** "This is a known gap: flyingrobots/wesley#1115 tracks rejecting the implicit case."
Assessment: SUPPORTED. Basis: SOURCE (`front_office/issue-1115.json`). The issue also tracks duplicate bindings, undefined or non-object bindings and a missing query root; the sentence understates but does not misstate it.

### CHANGELOG (`CHANGELOG.md#L70-L70`)

**H-C-14.** The three named entry points honor omitted kinds; implicit defaults apply only without a `schema` definition and only to object types the document defines or extends; the stated diagnostic is returned, including for a shorthand query.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: H-C-1 to H-C-6; P10 for the shorthand query through both compile and selection.

**H-C-15.** "On an implicit-root schema they add roots; a binding for a kind that already has a root replaces it, and flyingrobots/wesley#1115 will make this an error."
Assessment: SUPPORTED with a limit. Basis: EXECUTED. Limit: with a `schema` definition, an `extend schema` binding placed before the definition does not replace the definition's binding (P03). The README states the document-order rule exactly; the CHANGELOG sentence is looser. #1115 is PLANNED work.

**H-C-16.** "The output of `wesley schema operations` and `wesley emit` changes the same way for these schemas."
Assessment: SUPPORTED. Basis: SOURCE only. Evidence: `crates/wesley-bin/src/schema.rs#L94-L95` and `crates/wesley-bin/src/emit.rs#L65-L66` call `list_schema_operations_sdl`. Not executed through the CLI. See H-F-6 for the command the sentence leaves out.

### Callers

**H-C-17.** Every caller of the root model inside wesley-core is consistent with it, and no other wesley-core entry point assumes default root names.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: the only non-test occurrences of the default names in `crates/wesley-core/src` are `schema_roots.rs#L194-L196`; the only constructors of `RootTypes` are `schema_roots.rs#L142-L147` and `#L193-L198`; the three users are listed in H-C-6. `domain::schema_delta` uses "root type" to mean every object type, which is a different concept and does not read root bindings.
Limits: outside wesley-core, `xtask/src/bench_ir.rs#L252-L254` still counts operations by default name (H-F-7).

### Tests and standards

**H-C-18.** The new tests execute behavior through the public crate API and search no document, workflow or source text.
Assessment: SUPPORTED. Basis: SOURCE. Evidence: `explicit_schema_roots.rs#L3-L6` imports only public `wesley_core` items; every assertion reads a return value.

**H-C-19.** The regression tests fail on the unfixed code for the reason they name.
Assessment: SUPPORTED. Basis: EXECUTED. Evidence: run 03: five tests fail on base source at assertions on listing length or on the diagnostic (L26, L75, L124, L262, L308); the four that pass on base are the two controls and two behavior pins.
Limits: the base run swaps only `schema_roots.rs`, which is the only production file in the diff. In the three omission tests the first failing assertion strands the later ones; see H-C-2.

**H-C-20.** The two behavior-pin tests that pass on base can fail.
Assessment: SUPPORTED. Basis: EXECUTED (mutation calibration). Evidence: mutant `implicit-roots-ignore-type-extensions` fails only `implicit_root_schema_counts_extension_only_mutation_type_as_root` at L420 with the listing missing the `Mutation` entry (run 05), which matches the result recorded in commit 0bd489f7. Mutant `extension-counts-as-definition` fails only `schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots` at L370 (run 07). Mutant `implicit-roots-always-default` fails only `implicit_root_schema_without_mutation_type_has_no_mutation_root` (run 06).
Limits: the two controls at `#L142-L192` and `#L194-L235` were not mutation-calibrated in this case.

**H-C-21.** The pull request shows the red observation (testing standard rule 12) and declares its kind of change (rule 3, rust standard section 22).
Assessment: UNRESOLVED. Basis: NONE for the pull request body, which I did not read. Commit messages 8be8a707, d6397e57 and 0bd489f7 record red observations for two tests; commit 2c36ccd3, which adds the first six tests, records none.

**H-C-22.** `cargo test -p wesley-core` passes at the merged commit.
Assessment: SUPPORTED. Basis: EXECUTED (run 09, exit 0).

**H-C-23.** Nothing on the default branch breaks: build, tests, lint, `cargo xtask preflight`.
Assessment: UNRESOLVED. Basis: only H-C-22 was run here. Other crates, Clippy, formatting and preflight are outside my assigned execution.

**H-C-24.** The rustdoc on `implicit_root_types` (`schema_roots.rs#L172-L175`): comparing the two maps slot by slot "tells whether a document's root bindings mean the same as the implicit form".
Assessment: SUPPORTED for documents whose schema definition binds at least one kind; see H-F-1 for the one form where "differs" cannot be written back as valid SDL. Basis: INFERENCE from `schema_roots.rs#L137-L199`. No code at the sealed head performs this comparison, so nothing executes the claim. It bears on PR #1104, which the commit message f1568268 names as the intended consumer.

## 3. Findings

### H-F-1. A `schema` definition with directives and no root block now removes every root, silently

- Related: H-C-7, H-C-24; rust standard section 28 ("they mean what the schema says, or Wesley refuses. No silent fallback"), `docs/rust-standard.md#L355-L361`; acceptance criterion "Nothing on the default branch breaks" in the sense of unannounced behavior change.
- Status: CONFIRMED.
- Basis: EXECUTED, SOURCE.
- Evidence: probe P13, schema `directive @mark on SCHEMA schema @mark type Query { q: String }`. Base (run 04): `list: OK [Query:Query.q]`, `compile { q } => OK`, `select => OK ["Query.q"]`. Head (run 02): `list: OK []`, compile and select fail with `Schema does not define a query root operation type`. Mechanism: `schema_roots.rs#L138-L147` treats any `SchemaDefinition` node as the explicit form, and the parser accepts this definition without a `{ ... }` block (no parse error in either run). By contrast `schema { }` is a parse error in both (P14).
- Impact: trigger, a schema file that applies schema directives with `schema @x` and no root block (the specification grammar requires the block, so the document is invalid, but Wesley parses and lowers it) → users of `wesley schema operations` and `wesley emit`, and callers of `list_schema_operations_sdl` → the operation list is empty with a success result, so emitted bindings lose every operation without a diagnostic; compile and selection fail, with a message that does describe the cause.
- Severity: LOW. Rationale: the input is invalid SDL and the correct outcome is refusal, which neither base nor head gives; head changes a working lenient reading into a silent empty catalog. If such files exist downstream the effect on `emit` is a silent loss of all operation bindings, which is why this is not INFORMATIONAL.
- Prevalence: UNKNOWN. No repository fixture has this form (the sweep is unchanged; `test/fixtures/cli-canon/qw.graphql` uses `schema @cliTool(...) { query: Query }`, with a block).
- Origin: EXPOSED (parser leniency is pre-existing; the consequence is new in this change).
- Intentionality: UNKNOWN. Disclosure: UNDISCLOSED to README and CHANGELOG readers; not in #1115's acceptance list.
- Disposition: FOLLOW_UP.
- Decision relevance: does not contradict a #1040 acceptance item; relevant to the follow-up issue list and to #1115 (rejecting invalid root declarations). Bears on PR #1104: for this document the resolved map (all absent) differs from the implicit map (`Query`), and the difference cannot be written as a valid `schema { ... }` block.
- Next check: decide whether a `SchemaDefinition` with no root block is a parse or lowering error; add the case to #1115 or a new issue; a regression test through `list_schema_operations_sdl`.

### H-F-2. Six of the nine new tests name no oracle

- Related: testing standard rule 6, `docs/testing-standard.md#L140-L152`; acceptance criterion "docs/testing-standard.md ... hold for the new code".
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `explicit_schema_roots.rs#L8-L291` (six tests) carry no statement of where the expected values come from; the three tests at `#L293-L437` each open with an `// Oracle:` comment.
- Impact: trigger, a later failure of one of the six → the maintainer reading it → cannot tell from the test whether the expectation is the specification (class 1) or pinned current behavior (class 5); for example the listing order asserted at `#L160-L162` and `#L218-L220` is document order, an implementation property.
- Severity: LOW. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNKNOWN (pull request body not read).
- Disposition: FOLLOW_UP. Decision relevance: a recorded acceptance criterion is not fully met; no behavioral consequence.
- Next check: add one oracle sentence per test (issue #1040 acceptance and specification section 3.3.1 serve for all six).

### H-F-3. Three test names join two behaviors with "and"; each test drives up to three entry points

- Related: testing standard rule 3, `docs/testing-standard.md#L96-L98` ("Needing 'and' in a name means two tests").
- Status: CONFIRMED. Basis: SOURCE, EXECUTED.
- Evidence: `explicit_schema_roots.rs#L143`, `#L195`, `#L333`. Consequence observed in run 03: in the three omission tests the listing assertion fails first, and the compile and selection assertions in the same test are never reached on base source.
- Impact: trigger, a regression in one entry point → reader of the failure → sees only the first failing assertion; a second regression behind it stays hidden until the first is fixed.
- Severity: INFORMATIONAL. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNKNOWN.
- Disposition: ACCEPTED is open to the front office; I propose FOLLOW_UP at most. Decision relevance: none identified beyond the rule text.
- Next check: none required.

### H-F-4. Internal rustdoc cites the specification for rules that are Wesley's own

- Related: H-C-12; rust standard section 27 ("no claim is stronger than its evidence").
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `schema_roots.rs#L125-L131` ends "(GraphQL specification, October 2021, sections 3.3.1 and 3.3.2)" after a sentence that includes "that type is defined or extended in the document, and `extend schema` bindings replace or add to those defaults". The README at the same commit says graphql-js does not accept replacement, and the test at `explicit_schema_roots.rs#L393-L397` says the extension-only rule is "Wesley's rule, not GraphQL's". The README was corrected for this (commit f1568268); the rustdoc was not.
- Impact: trigger, a maintainer or the author of PR #1104 reading the resolver's rustdoc → takes "replace" and "extended" as specified behavior → may preserve or build on them when #1115 intends to remove one.
- Severity: INFORMATIONAL (LOW if #1104 relies on it; not examined). Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: the README discloses the gap to users; the rustdoc does not.
- Disposition: FOLLOW_UP. Next check: reword the rustdoc when #1115 is implemented.

### H-F-5. Explicit bindings are still not validated, and entry points disagree on a non-object root

- Related: H-C-17; #1115 (known gap).
- Status: CONFIRMED. Basis: EXECUTED.
- Evidence: P17, `schema { query: Q } interface Q { a: String }`: listing is empty, compile fails with `Schema root operation 'a' not found for Query`, selection succeeds with `["Q.a"]`. P06, undefined root: listing is empty with success. P09, one type bound to `query` and `mutation`: accepted and listed twice, although section 3.3.1 says the root types "must all be different types". Results are identical on base source (run 04), so this change did not make them worse.
- Impact: trigger, an invalid root binding → user of selection resolution versus compile → different answers for the same schema.
- Severity: INFORMATIONAL for this change. Origin: PRE_EXISTING. Intentionality: N/A. Disclosure: DISCLOSED in #1115 for undefined and non-object bindings; the "must all be different types" rule (P09) is not in #1115's acceptance list.
- Disposition: ACCEPTED for this change (in scope only if made worse or misdescribed; neither holds). Next check: add the shared-type case to #1115.

### H-F-6. The CHANGELOG names two affected CLI commands and omits the third

- Related: H-C-16; AGENTS.md "taking every claim from the code".
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `CHANGELOG.md#L70-L70` ends "The output of `wesley schema operations` and `wesley emit` changes the same way". `crates/wesley-bin/src/operation.rs#L32-L47` shows `wesley operation selections --schema` calls `resolve_operation_selections_with_schema_input`, which now fails for an omitted kind (P08, P10 through the core function).
- Impact: trigger, a user of `wesley operation selections --schema` with an explicit schema that omits a kind → reads the CHANGELOG → finds the core function named but not the command; the changed result is a new error where output was produced before.
- Severity: INFORMATIONAL. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: partly DISCLOSED (the core function is named in the same entry).
- Disposition: FOLLOW_UP. Next check: run the command at head to confirm through the CLI; not executed here.

### H-F-7. `cargo xtask bench-ir` still counts operations by default root names

- Related: H-C-17 (scope: other users of default root names in the repository).
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `xtask/src/bench_ir.rs#L252-L254` adds a type's field count to `operation_count` when its name is `Query`, `Mutation` or `Subscription`.
- Impact: trigger, a benchmark fixture with custom or omitted roots → reader of the advisory report → an operation count that disagrees with `list_schema_operations_sdl`.
- Severity: INFORMATIONAL (the benchmark is advisory and gates nothing, `docs/testing-standard.md#L228`). Origin: PRE_EXISTING. Disclosure: UNDISCLOSED. Disposition: FOLLOW_UP. Next check: none required for this decision.

### H-F-8. The new diagnostic begins with a capital letter

- Related: rust standard section 9.5, `docs/rust-standard.md#L175` ("Messages begin lowercase"); acceptance criterion "docs/rust-standard.md hold for the new code".
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: `schema_roots.rs#L111-L113`, "Schema does not define a {kind} root operation type". The neighboring pre-existing messages in the same file also begin with capitals (`#L102`, `#L313`, `#L317`), so the new message is consistent with its surroundings and inconsistent with the rule. The tests match the message text exactly (`explicit_schema_roots.rs#L36-L38`), because the error type carries only `area` and `message`.
- Impact: trigger, a later cleanup to section 9.5 → consumers and tests that match the string → break on a wording change.
- Severity: INFORMATIONAL. Origin: INTRODUCED (the style is inherited). Disposition: FOLLOW_UP or ACCEPTED at the front office's choice. Next check: none.

## 4. Material omissions

None beyond the findings. The change adds no CLI-level test for the CHANGELOG's CLI sentence; the CLI commands are thin calls to the tested functions (H-C-16), so I record this as a coverage note, not a finding.

## 5. Coverage limits

- Pull request body and review history not read by rule; H-C-21 is unresolved for that reason.
- `cargo xtask preflight`, Clippy, formatting, other crates' tests, release-profile tests and the `--no-default-features` build were not run (H-C-23).
- CLI behavior is established from source only.
- graphql-js was read at one version and not executed.
- The base comparison replaces only `schema_roots.rs`; this equals the base for production code because no other source file is in the diff.
- The probe covers 18 hand-chosen documents and the repository's 47 fixture files. It is not a property test; no claim is made about schemas outside those cases.
- Whether the registry hash or normalized SDL distinguishes schemas that differ only in root bindings was not examined (issue #1040 places it out of scope under #1035; #1110 covers the decision).
- PR #1104 was not opened. Bearing on it is stated only from the sealed head: H-F-1 (a document whose root map cannot be rendered as valid SDL), H-F-4 and H-C-24 (the documented comparison has no caller or test at this commit), and the last-wins rebinding that #1115 plans to change.

## 6. Next checks

1. Front office: run or cite preflight for H-C-23, and read the pull request body for H-C-21.
2. H-F-1: confirm through the CLI (`wesley schema operations` on the P13 document) and decide where rejection belongs.
3. H-F-6: one CLI run of `wesley operation selections --schema` on an explicit query-only schema.
