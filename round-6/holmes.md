# HOLMES: wesley-pr1104-r6, round 6, verification

Role: Holmes, fresh context, finding-aware for rounds 1 to 3 through `exhibits/prior-findings.md` only. Plain voice. I wrote none of the branch.

Subject: flyingrobots/wesley#1104 at sealed head `9990ec6c9652274682640b3d2498df6e3b1ba11a`, range `713a6cd0eee2cf7679d3d77de7baad80008f1822..9990ec6c9652274682640b3d2498df6e3b1ba11a`. `git rev-parse HEAD` in both of my trees printed the sealed head. The subject tree was not modified.

## 1. Reading and execution basis

Read in full: the role packet; exhibits `pr-body.md`, `issue-1035.md`, `issue-1110.md`, `prior-findings.md`; the diff of every production file (`apollo.rs`, `schema_roots.rs`, `schema_directive_spelling.rs`, `normalized_schema_definition.rs`, `normalized_literal.rs`, `normalized_sdl.rs` diff, `domain/mod.rs`); all four new or changed core test files; the CLI test diff; the two new fixtures; the diffs of `CHANGELOG.md`, `README.md`, `docs/architecture.md`, `docs/testing-standard.md`; `directive_value_to_json` and `schema_directive_applications` in `schema_directives.rs`; `parse_and_lower`/`lower_document`; sections 5 to 28 of `docs/rust-standard.md`. Not read: round 1 to 3 papers (the exhibit summary was enough for re-checking at this head), rounds 4 and 5 (forbidden), other roles' directories.

Executed (all `CARGO_TARGET_DIR=.../target-holmes`, `--locked`, debug profile, rustc from the host toolchain):

| Run | Tree | Result |
| --- | --- | --- |
| `cargo test -p wesley-core --test normalized_schema_roots --test normalized_schema_description --test normalized_schema_directive_arguments --test generated_contracts -- --nocapture` | subject | 15 + 6 + 12 + 9 passed; printed `343 rooted schemas: 118 meanings, 118 normal forms` and `2801 distinct descriptions from 4096 seeds: 2801 normal forms` |
| `cargo test -p wesley-bin --test cli normalize_sdl` | subject | 5 passed, including `normalize_sdl_keeps_the_schema_description_directives_and_root_bindings` |
| `cargo test -p wesley-core --test holmes_probes -- --nocapture` | fault tree, unpatched | 10 probes passed (section 4) |
| Five deliberate faults | fault tree | Section 5 |
| `wesley --human normalize-sdl [--hash] --schema <fixture>` for `composition/game`, `composition/protocol`, `cli-canon/qw`, `operation-artifacts/workspace_schema`, `extension-generation/schema` | run from my write directory, binary built from the subject tree | Section 3 |

Not run: `cargo xtask preflight`, clippy, `--release` tests, the full workspace suite, the `main` binary (so the 29/11/6 differential in the description is checked only in part; see H-C-12). Controls: no sandbox; macOS user account; network was not blocked, and one cargo run downloaded 13 crates (`fault-5-result.md`), at locked versions. Disk: `df -g` showed 115, 112, 110, 120, 159, 182, 202 and 226 GiB available before builds; 228 GiB after `cargo clean` (9,624 files, 1.7 GiB removed).

## 2. Evidence manifest (my write directory)

| Path | SHA-256 |
| --- | --- |
| `holmes_probes.rs` (copy of the probe file left untracked in the fault tree) | `73b02b3c7f6069a19522bb8f35f692d2da1f84aafffd5639387ddbb9cf0a5680` |
| `faults/schema-definition-refusal-ignores-extension-bindings.patch` (setup failure, archived) | `f93476aaa650823dafc10d95a9c1129e193da565f56845c2806f61696d1ebc4b` |
| `faults/schema-definition-refusal-counts-only-its-own-bindings.patch` | `fe38518da3d04d2af1f92590141af7f2f2080fcd7c6195c79008887c49be93e0` |
| `faults/description-block-form-admits-control-characters.patch` | `b9062597a204a957c34b103b1d1b1dfb93b67e27d31765c62f387300fda9f6f9` |
| `faults/empty-schema-description-dropped.patch` | `f4d204b0c93489766ee59352ce68d8a3fcabbfacc09cd9d0fadc02aa1e748079` |
| `faults/implicit-root-comparison-ignores-subscription.patch` | `837fc70bed8b7656adef449b2a554f27ae80abefa2421ff35ba217707b62f397` |
| `faults/schema-directives-kept-in-source-order-r6.patch` | `d7cf27170e3fc93898b93f2341bc25229548b9babfcf16224f9d3380abcb510d` |
| `faults/fault-1-result.md` to `fault-5-result.md` | command, exit and output excerpts for each fault |

Probe and test console output is quoted in this report and the result files; it was not saved as separate raw logs.

## 3. Claims

Repository citations are at the sealed head.

| ID | Proposition | Source | Assessment | Basis | Evidence and reasoning |
| --- | --- | --- | --- | --- | --- |
| H-C-1 | `normalize_schema_sdl` lowers exactly as before: the new `parse_document` + `lower_document` path is equivalent to `lower_schema_sdl` | PR body (implicit) | SUPPORTED | SOURCE | `lower_schema_sdl` is `ApolloLoweringAdapter::new(0).parse_and_lower(sdl)`, and `parse_and_lower` is `self.lower_document(&parse_document(sdl)?)` (schema_types.rs L107-109). |
| H-C-2 | A schema with implicit roots, or explicit bindings equal to them, and no schema-level directive or description, normalizes to the same bytes as before | CHANGELOG, #1110 row 7 | SUPPORTED | SOURCE, EXECUTED | `render_schema_definition` returns `None` for `ImplicitRoots` with no directives, and the chain otherwise is unchanged. The moved `render_graphql_value`/`list_item_type_reference` in `normalized_literal.rs` is equivalent to the removed code (`[1..]` became `.get(1..)`; the empty and non-empty branches are the same). `workspace_schema.graphql` and `extension-generation/schema.graphql` (explicit default bindings) normalize with no `schema` line. The pinned CLI digest test passed. |
| H-C-3 | #1035 acceptance: custom query root plus extension-added mutation root keep both bindings on re-lowering and listing, second normalization byte-identical, implicit control included | #1035 | SUPPORTED | EXECUTED | `normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent` and `implicit_root_schema_normalizes_without_a_schema_definition` passed. Probe p01 reproduces README Listings 3 and 4 byte for byte. |
| H-C-4 | #1110 rows 1 to 6 (equivalent bindings share bytes; different bindings differ; omitted root beside default-named type preserved; reorder invariant; idempotence; parse-normalize-parse preserves semantics) each have an executing test | PR body Table 2 | SUPPORTED | EXECUTED | The named tests passed, and the 343-document family reported 118 meanings with 118 normal forms. Fault 4 (subscription slot ignored) was killed by the family: 107 normal forms for 118 meanings, plus lost operations at seed 326. |
| H-C-5 | #1110 row 8, no silent loss of extensions, schema-level directives and description | #1110 | SUPPORTED, with the test gaps in H-F-2 and H-F-3 | EXECUTED, SOURCE | Directive and description tests passed. Probe p02 shows repeated directives across `extend schema` and `schema` keep source order and the re-lowered IR is equal. Probe p05 shows the literal kinds, signs and wide integers read back to the same IR. |
| H-C-6 | Root resolution from #1106 and normalization have joint regression coverage | Acceptance 4 | SUPPORTED | EXECUTED | The family test compares `list_schema_operations_sdl` before and after normalizing; `operations_compile_the_same_against_normalized_custom_roots` compiles against both. |
| H-C-7 | A repeated argument name, or a repeated object field name, in a schema-level directive is refused | Acceptance 6, r3 H-F-3 | SUPPORTED | EXECUTED, SOURCE | `schema_directive_spelling.rs` L97-102 and L171-173; both refusal tests passed with exact errors. |
| H-C-8 | Literal nesting is bounded at 64 and refused past it | Acceptance 6, r3 H-F-1 | SUPPORTED within the normalizer's own recursion | EXECUTED, SOURCE | `nested()` uses `checked_add(1)` filtered by `<= 64`, and lists and objects both count. Tests at 64 and 65 passed. Lowering's own recursion, which runs first, is not bounded here; that is #1140, excluded and disclosed. |
| H-C-9 | Directive and argument order in the output is pinned by a test | Acceptance 6, r3 H-F-2 | SUPPORTED | EXECUTED | Fault 5 (sort removed) was killed by `schema_directives_and_their_arguments_are_written_in_name_order`. Arguments and object fields are `BTreeMap`s. |
| H-C-10 | The schema description reads back unchanged | CHANGELOG, architecture.md | SUPPORTED for apollo-parser as the reader | EXECUTED, SOURCE | `block_string_holds` matches the October 2021 BlockStringValue algorithm (common indent over later non-blank lines, blank first and last lines removed, `\"""` escape). The fixed point together with distinctness implies read-back, because `render_description` is injective (block and JSON forms cannot coincide). The family covers 2,801 values. Probe p09 (BOM, NBSP, ideographic space) is a fixed point. |
| H-C-11 | CHANGELOG: `game` and `protocol` do not lower on their own (`duplicate non-repeatable directive '@wes_import'`) | CHANGELOG | SUPPORTED at head | EXECUTED | Both exit 2 with `Lowering error: duplicate non-repeatable directive '@wes_import' at SCHEMA 'schema' in directive`. "Before" was not run. |
| H-C-12 | Of the 46 tracked GraphQL files, 6 change digest; none without a `schema` definition or extension changes | PR body, CHANGELOG | SUPPORTED in part | SOURCE, EXECUTED, INFERENCE | `git grep` finds `schema` or `extend schema` in exactly 10 tracked `.graphql` inputs (plus the new golden). By H-C-2 the other 36 cannot change. Of the 10: `qw` (description and `@cliTool`, normal form verified) and the four composition files with `@wes_package`/`@wes_import` change by construction; `game` and `protocol` are refused; the two default-binding files are unchanged. The `main` side of the differential was not run. |
| H-C-13 | Size figures: 565 added and 107 removed in 7 production files, 1,118 test and fixture lines, 71 documentation lines | PR body | SUPPORTED | EXECUTED | `git diff --numstat` sums match. |
| H-C-14 | Counts in the description: 15/6/12/4/1 tests, 343 documents, 69 accepted pairings, 4,096 seeds giving 2,801 descriptions | PR body, testing-standard.md | SUPPORTED | EXECUTED | Test counts from the runs. 69 of 176 from probe p08. 2,801 from the family's own output. |
| H-C-15 | Schema-level float literals that overflow binary64 are refused, not written as `null`; variables are refused | Implicit | SUPPORTED | EXECUTED | p06: `1e400` gives `Invalid finite float directive argument '1e400'`, and `$v` gives a parse error (Const context). |
| H-C-16 | Number spellings: `1e2` becomes `100.0` and `-0` becomes `0` | CHANGELOG | SUPPORTED | EXECUTED | p05 output `a: 100.0, b: 0, c: -0.0, d: 0.0`. Under ruling (i), out of decision scope. This PR did not change number behavior at a pre-existing site: the moved renderer is equivalent (H-C-2). |
| H-C-17 | README says the normalizer refuses a `schema` definition "when neither it nor any `extend schema` binds a root" (r3 H-F-4 reworded) | README | SUPPORTED | EXECUTED | p07: brace-less `schema @a` with `extend schema { query: Query }` normalizes and reads back with the same operations. Without the extension it is refused (maintained test). |
| H-C-18 | r3 H-F-5: indexing in the moved literal code is gone | Author | SUPPORTED | SOURCE | `normalized_literal.rs` L75-79 uses `.get(1..)`, with no slice indexing. |
| H-C-19 | The digest compatibility change is disclosed in CHANGELOG.md | Acceptance 3 | SUPPORTED | SOURCE | CHANGELOG lists the changed and unchanged digests, the five repository files, the new refusals and the open questions. The wider-than-roots scope (ruling ii) is stated. |

## 4. Probes (fault tree, untracked `crates/wesley-core/tests/holmes_probes.rs`)

All 10 probes passed at the sealed head.

- p01: README Listing 3 normalizes to Listing 4 exactly.
- p02: `extend schema @tag(b)` before `schema @tag(a) {query: Query}` gives `extend schema @tag(name: "b") @tag(name: "a")`, and the re-lowered IR is equal.
- p03: `"" schema {query: Query}` gives `""""""` plus a `schema` block, distinct from the no-description form and a fixed point.
- p04: an extension-only `Mutation` beside `schema {query: Query}` keeps the omission.
- p05: number, string, wide-integer, boolean and null literals give an equal IR and a fixed point.
- p06: refusals as in H-C-15.
- p07: as in H-C-17, including a decoy `Mutation` type and a described variant.
- p08: 69 of 176 pairings lower.
- p09: Unicode whitespace and BOM descriptions are fixed points.
- p10: `extend schema { subscription: Subscription query: Query }` over default types has the same content hash as the implicit form.

## 5. Deliberate faults (one at a time; status clean between them)

| # | Name | Target | Outcome | Detected by |
| --- | --- | --- | --- | --- |
| 0 | `schema-definition-refusal-ignores-extension-bindings` | schema_roots.rs | Setup failure: did not compile (`deny(warnings)`, dead code). Archived, not diagnostic | none |
| 1 | `schema-definition-refusal-counts-only-its-own-bindings` | schema_roots.rs L164 | SURVIVED all maintained wesley-core tests (full `-p wesley-core`) | only Holmes p07 |
| 2 | `description-block-form-admits-control-characters` | normalized_schema_definition.rs L142 | SURVIVED (description, family and roots suites) | none |
| 3 | `empty-schema-description-dropped` | schema_roots.rs L171 | SURVIVED (description, family and roots suites) | only Holmes p03 |
| 4 | `implicit-root-comparison-ignores-subscription` | schema_roots.rs L172 | KILLED | two generated_contracts family tests |
| 5 | `schema-directives-kept-in-source-order-r6` | normalized_schema_definition.rs L96-97 | KILLED | `schema_directives_and_their_arguments_are_written_in_name_order` |

Five faults counted against the budget of 5; fault 0 was a non-compiling first attempt at fault 1, recorded separately.

## 6. Findings

### H-F-1: the documented acceptance of a brace-less `schema @d` whose roots come from `extend schema` has no maintained test

- Related: H-C-17; CHANGELOG ("with a `schema` definition and no root binding anywhere in the document"); README.
- Status: CONFIRMED. Basis: EXECUTED (fault 1).
- Evidence: `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L163-L169@9990ec6c`; `faults/fault-1-result.md`.
- Impact: if a later edit narrows the refusal to the definition's own bindings, a user with a `schema @d` plus `extend schema { query: ... }` document gets a new refusal, contradicting CHANGELOG and README, and no test notices. Today's behavior is correct (p07).
- Severity: LOW. A coverage gap for a documented boundary, with no present defect.
- Prevalence: UNKNOWN. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED (the description says each refusal is tested, which is true; the acceptance side is not).
- Disposition: FOLLOW_UP. Decision relevance: not an acceptance criterion and no wrong action today.
- Next check: add a test that `schema @d` + `extend schema { query: Q }` normalizes, reads back with the same operations and is a fixed point; calibrate it with fault 1.

### H-F-2: no test pins "a control character other than tab or line feed forces the quoted form", and the oracles cannot see a spec-invalid block string

- Related: H-C-10; CHANGELOG ("holds a carriage return or a control character other than a tab or line feed").
- Status: CONFIRMED. Basis: EXECUTED (fault 2), SOURCE.
- Evidence: `crates/wesley-core/src/domain/normalized_schema_definition.rs#L140-L145@9990ec6c`; `faults/fault-2-result.md`.
- Impact: under the fault, normal forms contain a raw U+0007, which is not a GraphQL SourceCharacter (October 2021 §2.1). Readers stricter than apollo-parser, such as graphql-js, would refuse Wesley's own canonical text, while every maintained test passes, because the fixed-point and distinctness oracles read only through apollo-parser. The code at head is correct.
- Severity: LOW. Prevalence: UNKNOWN. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Decision relevance: test sufficiency only.
- Next check: a pinned-text test like `description_ending_in_a_quote_is_written_as_a_quoted_string` for `"bell \u{7} inside"`, asserting `\u0007` in the output.

### H-F-3: the distinctness oracles never compare a described schema with the same schema without a description

- Related: H-C-5, H-C-10; #1110 principle "never erase a semantic distinction".
- Status: CONFIRMED. Basis: EXECUTED (fault 3).
- Evidence: `crates/wesley-core/tests/normalized_schema_description.rs#L79-L97@9990ec6c`; `generated_contracts.rs` (the described family); `faults/fault-3-result.md`.
- Impact: erasing `""` into "no description" passes every maintained test. GraphQL introspection distinguishes `description: ""` from `null`, so such a regression would merge two schemas' digests with no test failing. At head the distinction is kept (p03).
- Severity: LOW. Prevalence: UNKNOWN. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Decision relevance: test sufficiency only. Whether `""` and absent are one meaning is the owner's call; the code treats them as two.
- Next check: include the undescribed schema in the distinctness set, or assert `""` ≠ absent directly.

### H-F-4: architecture.md says the implicit defaults are the default-named object types the document "declares"; the code also counts types that only appear as `extend type`

- Status: CONFIRMED. Basis: SOURCE, EXECUTED (p04).
- Evidence: `docs/architecture.md#L71@9990ec6c`; `schema_roots.rs#L242-L260@9990ec6c`. README and CHANGELOG say "defines or extends", which is accurate.
- Severity: INFORMATIONAL. A reader could misread "declares", but the PR's other pages are exact. Disposition: FOLLOW_UP (wording), optional.

## 7. Prior findings re-checked at this head

| Prior | Statement then | Now |
| --- | --- | --- |
| r3 H-F-1 | Stack overflow on deep nesting in the speller | Repaired in the speller (H-C-8); the lowering recursion remains, #1140, excluded |
| r3 H-F-2 | No order test | Repaired; fault 5 killed (H-C-9) |
| r3 H-F-3 / M-F-1 / B-F-1 | Repeated names silently resolved | Repaired in the normalizer (H-C-7); lowering unchanged, #1138, excluded |
| r3 H-F-4 | README too broad | Repaired (H-C-17) |
| r3 H-F-5 | Indexing; size unexplained | Repaired (H-C-18, H-C-13) |
| r2 F-20 | Floats rounding alike share a form | Out of scope by ruling (i); observed in p05, no change at a pre-existing site |
| r1 F-8 | Digest change wider than roots | Accepted by ruling (ii); disclosure accurate (H-C-19, H-C-12) |
| r1/r2 required repairs (description read-back, nested enum, single enum for a list) | | Their tests pass; H-C-10 reasoning holds |

## 8. Coverage limits and unexamined contracts

- Not run: preflight, clippy, release-profile tests, MSRV, the full workspace suite, CI. The front office re-verified CI; I did not.
- The `main`-side digest differential was not reproduced.
- Read-back is verified against apollo-parser only; no second GraphQL implementation was used.
- Not examined: rust-standard function-size and complexity limits for the new functions; `wesley-bin` callers other than `normalize-sdl` (`emit.rs`, `doctor.rs`, `schema.rs` call sites of `normalize_schema_sdl`), which inherit the new refusals. The CHANGELOG states these refusals for `normalize-sdl` and the library; I did not check whether `doctor` or `emit` surface them differently.

No finding above MODERATE. No finding is REQUIRED_REPAIR under the adverse-consequence rule: H-F-1 to H-F-3 are test-sufficiency gaps whose correct behavior at head I verified by execution, and H-F-4 is wording.
