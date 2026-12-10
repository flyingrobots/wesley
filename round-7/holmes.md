# Holmes report, case wesley-pr1104-r7

Role: Holmes (verification), round 7, fresh context, finding-aware for round 6 only. Plain voice.
Target: flyingrobots/wesley#1104 at sealed head `05f574c0e53d8d68bc42e6d016e943fa1cce66b7` (base and merge base `713a6cd0eee2cf7679d3d77de7baad80008f1822`).
Recorded: 2026-12-10 (local time, macOS).

## 1. What I read, ran and did not do

Read in full: the role packet; exhibits `pr-body.md`, `issue-1035.md`, `issue-1110.md`, `prior-findings.md`; the product sources in scope (`adapters/apollo.rs` diff, `adapters/apollo/schema_roots.rs`, `adapters/apollo/schema_directive_spelling.rs`, `domain/normalized_schema_definition.rs`, `domain/normalized_literal.rs`, the `normalized_sdl.rs` diff); the test files `normalized_schema_description.rs`, `normalized_schema_directive_arguments.rs` and the `generated_contracts.rs` diff, and parts of `normalized_schema_roots.rs`; the diffs of `CHANGELOG.md`, `docs/architecture.md`, `docs/testing-standard.md`, `crates/wesley-core/README.md`, `crates/wesley-bin/tests/cli/schema.rs` and the two new fixtures. From round 6 I read only the one patch file `evidence/holmes/faults/empty-schema-description-dropped.patch` named by the exhibit (the directory listing showed other roles' patch names; I opened none of them).

Not read: `docs/rust-standard.md` and `docs/testing-standard.md` in full (only the diffed section of the latter); the round 6 CASE_FILE; any other role's evidence for this round.

Executed (all with `CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r7/target-holmes`, `--locked`):

| Run | Tree | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| 1 | subject | `cargo test -p wesley-core` on the 4 changed test files | 0 | 9 + 7 + 12 + 15 passed |
| 2 | subject | `cargo test --workspace` | 0 | 57 result lines, all ok, 0 failed, 0 ignored; `cli` 82 passed |
| 3 | subject | `cargo fmt --all --check` | 0 | no output |
| 4 | subject | `cargo clippy --workspace --all-targets -- -D warnings` | 0 | clean |
| 5 | subject | `cargo test -p wesley-core --test generated_contracts share_a_normal_form -- --nocapture` | 0 | prints `343 rooted schemas: 118 meanings, 118 normal forms` and `2801 distinct descriptions from 4096 seeds: 2801 normal forms` |
| 6 | fault | probe `holmes_r7_probe` (untracked) | 0 | 29 cases, no problem found |
| 7 | subject build, run from write dir | `wesley --human normalize-sdl` on 4 fixtures | see 3.4 | |
| 8-12 | fault | four deliberate faults, section 4 | | |

Not run: `cargo xtask preflight` as a whole (its docs-check, lean-core-check, CLI smoke and docs-replay steps; fmt, clippy and workspace tests were run separately); `cargo test --release`; the 46-file base-versus-head digest comparison in the PR body (needs a second build at the base; REPORTED only).

Environment: macOS Darwin 25.6.0. No host sandbox, no network restriction enforced beyond cargo's cached dependencies; separation is by directory only. Disk: 227 GiB free before the first build, 218 GiB after `cargo clean` (which removed 19,098 files, 3.3 GiB). The subject worktree's `git status --short` is empty at the end. The fault tree's tracked files are clean; it holds the one untracked probe `crates/wesley-core/tests/holmes_r7_probe.rs`.

## 2. Evidence manifest

| ID | Item | Location | SHA-256 |
| --- | --- | --- | --- |
| H-E-1 | Runs 1 and 2 summary | `run-1-results.txt` | n/a (transcription of tool output) |
| H-E-2 | Probe source | `probes/holmes_r7_probe.rs.txt` (identical to the fault-tree file) | `85cca69f2846e4c1091026501edf335bada1c9bf5d8f7f353cc93496e7338cf6` |
| H-E-3 | Probe, CLI, count and static-gate results | `probes/holmes_r7_probe.result.txt` | n/a |
| H-E-4 | Fault `empty-schema-description-dropped` | `faults/empty-schema-description-dropped.patch`, `.result.txt` | `f4d204b0c93489766ee59352ce68d8a3fcabbfacc09cd9d0fadc02aa1e748079` (byte-identical to the round 6 patch) |
| H-E-5 | Fault `literal-depth-bound-refuses-at-limit` | `faults/literal-depth-bound-refuses-at-limit.patch`, `.result.txt` | `9a0355efbcff064cac020f684ecce94923124caaab709c7af60729de9886a056` |
| H-E-6 | Fault `description-quoted-when-a-line-is-blank` | `faults/description-quoted-when-a-line-is-blank.patch`, `.result.txt` | `be01f89d2d7a15889aae4e429ac6cbbe0067b2b6c8802d11007c77fe2c50ed8d` |
| H-E-7 | Fault `literal-depth-ignores-object-levels` | `faults/literal-depth-ignores-object-levels.patch`, `.result.txt` | `2cecf403bafd278e6b3b7ff4771ced965d79fa07a54ff8bf52c60aea15fbb147` |

Both worktrees were at `05f574c0e53d8d68bc42e6d016e943fa1cce66b7` (`git rev-parse HEAD`). Toolchain per header: rustc 1.100.1.

## 3. Claims

### 3.1 Round 6 required repairs

**H-C-1.** Commit `05f574c0` changes the CHANGELOG sentence so that only `normalize_schema_sdl` and `wesley normalize-sdl` are said to refuse repeated directive argument names, repeated object field names and nesting past 64 levels. Assessment: SUPPORTED. Basis: SOURCE. The `CHANGELOG.md` bullet "Breaking, new refusals" now reads "`normalize_schema_sdl` and `wesley normalize-sdl` also fail, with a lowering error in the `directive` area, for a schema-level directive that repeats an argument name ...", and it then says the other commands still keep the last value (#1138) and that lowering has no depth bound (#1140). Limits: none material. Round 6 F-1 is repaired.

**H-C-2.** The new test `empty_schema_description_and_no_description_each_read_back_as_themselves` fails when `""` is read as no description. Assessment: SUPPORTED. Basis: EXECUTED (H-E-4). With the round 6 patch applied (same SHA-256), it fails at `normalized_schema_description.rs:111` on `assert_ne` ("an empty schema description and no description share the normal form"). The other 6 tests in that file and all 9 in `generated_contracts` pass with the fault applied, so this test is the only one that detects it. It passes at the sealed head (runs 1 and 2). This reproduces the author's report independently. Round 6 F-6 is repaired.

### 3.2 The #1110 contract rows

| ID | Row | Assessment | Basis | Note |
| --- | --- | --- | --- | --- |
| H-C-3 | Implicit roots and equivalent explicit bindings: same bytes | SUPPORTED | SOURCE, EXECUTED | `schema_definition_form` returns `ImplicitRoots` when the resolved roots equal `implicit_root_types` and there is no description. The core tests and the 343-document family pass. Probe case E1 (brace-less `schema @wes_a` plus `extend schema { query: Query }`) gives `extend schema @wes_a` |
| H-C-4 | Different bindings: different digests | SUPPORTED | EXECUTED | 118 meanings give 118 normal forms (run 5) |
| H-C-5 | Omitted root beside a default-named type is preserved | SUPPORTED | SOURCE, EXECUTED | The `Definition` form lists only the effective roots. Probe C2 shows this also holds when the types exist only through `extend type` (round 6 F-8 shape) |
| H-C-6 | Reordered root declarations: same digest | SUPPORTED | SOURCE, EXECUTED | The fixed order query, mutation, subscription is set in `render_schema_definition`, and the test passes |
| H-C-7 | Normalizing normalized SDL: identical bytes | SUPPORTED within the tested families | EXECUTED | Fixed-point tests: 343 rooted documents, 4096 description seeds, 30 named values, the 69 directive pairings, and my 29 probe cases |
| H-C-8 | Parse, normalize, parse again: semantics preserved | SUPPORTED within the tested families | EXECUTED, INFERENCE | Root operations and IR are equal before and after, in the family and in my probes. The argument that descriptions read back unchanged combines the fixed point with the fact that `render_description` is injective (block and quoted forms differ, and either form of two different texts differs). That injectivity comes from source inspection, not from the finite distinctness test alone |
| H-C-9 | Existing implicit-root fixtures: digests unchanged | SUPPORTED for the pinned goldens | EXECUTED | The CLI goldens and the pinned digest pass. The 46-file differential is REPORTED, not rerun |
| H-C-10 | Extensions, schema-level directives and descriptions: no silent loss | SUPPORTED within the tested families | SOURCE, EXECUTED | Probe D covers Boolean, escaped string, block string, `""`, `{}`, `[[]]` and nested null (round 6 F-10 shapes); all are fixed points with equal IR. A string, an enum and a block string of one spelling give `"X"`, `X` and `"X"`. Probe F: a repeatable directive on an extension placed before the definition is written in document order |

### 3.3 Other acceptance criteria

**H-C-11.** Issue 1035 acceptance (custom query root plus mutation root from an extension; operations and IR preserved; idempotent; implicit control; hash effect documented). SUPPORTED. Basis: SOURCE, EXECUTED. `normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent` checks the operations, the IR, the second normalization and both hashes. `implicit_root_schema_normalizes_without_a_schema_definition` is the control. `CHANGELOG.md` documents the digest effect.

**H-C-12.** There is joint #1104/#1106 regression coverage. SUPPORTED. Basis: SOURCE, EXECUTED. The new tests call the #1106 resolver (`list_schema_operations_sdl`, and operation compilation in `operations_compile_the_same_against_normalized_custom_roots`) on the normalized text. #1106's own `explicit_schema_roots.rs` (9 tests) passes at the head.

**H-C-13.** A repeated argument name or object field name is refused; nesting is bounded at 64 and refused beyond it; the order is pinned by a test. SUPPORTED. Basis: SOURCE, EXECUTED. Both refusals have tests. The bound is enforced in `ArgumentSite::nested`. Faults H-E-5 and H-E-7 show that the at-limit test and the past-limit test each detect a broken bound. The at-limit test had never been calibrated against a fault before this round. Order: `schema_directives_and_their_arguments_are_written_in_name_order`.

**H-C-14.** The new tests execute code and do not search text. SUPPORTED for the four test files I read and the CLI golden. Basis: SOURCE.

**H-C-15.** The PR body's counts are correct: 15, 7, 12 and 4 new family tests; 343 documents; 118/118; 2,801 descriptions from 4,096 seeds. SUPPORTED. Basis: EXECUTED (runs 1 and 5). Not checked: the count of 69 accepted pairings, which comes from source and is unverified.

### 3.4 CHANGELOG and documentation claims checked against execution

| ID | Claim | Assessment | Basis |
| --- | --- | --- | --- |
| H-C-16 | `1e2` becomes `100.0`, `-0` becomes `0` (CHANGELOG) | SUPPORTED | EXECUTED (probe A) |
| H-C-17 | `composition/game` and `protocol` do not lower (`duplicate non-repeatable directive '@wes_import'`) | SUPPORTED | EXECUTED: exit 2 with that message for both |
| H-C-18 | `qw.graphql` and the composition files change through a description or a schema directive, not a root | SUPPORTED for `qw` and `collision` at the head | EXECUTED: the head output shows the description plus `@cliTool` in a `schema` block, and `extend schema @wes_import(...) @wes_package(...)`. The digest change against base is REPORTED |
| H-C-19 | The description is a block string when a block string holds the value as written | SUPPORTED as behavior; weakly guarded, see H-F-1 | SOURCE, EXECUTED |
| H-C-20 | Workspace tests, fmt and clippy pass at the head | SUPPORTED | EXECUTED (runs 2 to 4). The full `cargo xtask preflight` was not run |

Number observation (scope ruling i, out of scope): `1.5e400` is refused with "Invalid finite float directive argument". `-99999999999999999999` keeps its digits. I found no number behavior that this pull request changed at a site that existed before it.

Round 6 follow-ups F-2 and F-7: I saw no change. `docs/architecture.md` still says "the object types of those names the document declares", where the code also counts `extend type`. They stay batched.

## 4. Deliberate faults

Each fault was applied alone in the fault tree, followed by `touch` on the patched file, then the narrowest test command, then `git apply -R`. After each, `git status --short` showed only the untracked probe.

| Name | Mutation | Command | Outcome | Detected by |
| --- | --- | --- | --- | --- |
| `empty-schema-description-dropped` (round 6 patch, same SHA-256) | `""` description filtered to `None` | `cargo test -p wesley-core --test normalized_schema_description --test normalized_schema_roots --test generated_contracts` | FAILED, exit 101: KILLED | `empty_schema_description_and_no_description_each_read_back_as_themselves` only |
| `literal-depth-bound-refuses-at-limit` | `<=` becomes `<` in `ArgumentSite::nested` | `--test normalized_schema_directive_arguments` | FAILED, exit 101: KILLED | `schema_directive_argument_nested_to_the_limit_normalizes` |
| `literal-depth-ignores-object-levels` | object literals do not add depth | same | FAILED, exit 101: KILLED | `schema_directive_argument_nested_past_the_limit_is_refused` |
| `description-quoted-when-a-line-is-blank` | quoted form also chosen when any later line is blank | the 4 core test files, then `-p wesley-bin --test cli normalize_sdl` | PASSED, exit 0 both: SURVIVED | none; see H-F-1 |

## 5. Findings

### H-F-1. The documented spelling rule for schema descriptions is pinned for only a few shapes

- Related: H-C-19; #1110 ("the normalized SDL, and so the digest"); the CHANGELOG, architecture and PR text "a block string when a block string holds the value as written".
- Status: CONFIRMED. Basis: EXECUTED (H-E-6) and SOURCE.
- Mechanism: the description tests check meaning (fixed point, distinctness, `""` against no description). The exact bytes are pinned for only four shapes: one-line block, two-line block, ending in a quote, and indented later lines, plus the single-line CLI golden. A change that keeps meaning but picks the quoted form for any description with an inner blank line passes every test that touches the path. Such values are in the tested sets, for example `"blank\n\nline in the middle"` and generated values like `a\n\na`.
- Impact: a later edit to `block_string_holds` that keeps meaning → schema owners whose description has a blank line → their normalized-SDL digest changes, the documented rule becomes false, and CI stays green. Nothing is wrong at this head; the probe shows the head follows the rule.
- Severity: LOW. This is a regression-guard gap on a public digest, not a present defect.
- Prevalence: any schema description that contains a blank line. Counts are UNKNOWN.
- Origin: INTRODUCED, since the spelling is new in this pull request. Intentionality: NO stated intent. Disclosure: UNDISCLOSED. Round 6 F-5 (no test that a control character forces the quoted form) is a related gap of the same class, about a different rule.
- Disposition: FOLLOW_UP. It fails the adverse-consequence test for REQUIRED_REPAIR: there is no present contract violation and no audience misled at this head.
- Decision relevance: it does not prevent the requested decision.
- Proposed repair (TEST, FOLLOW_UP, PROPOSED): a change-detection test that pins the normal form of one description with an inner blank line (block form). It could sit beside F-5's control-character case. Acceptance check: the fault `description-quoted-when-a-line-is-blank` (SHA-256 `be01f89d...`) fails it.

No other findings. I found no product-code defect at the sealed head within the scope I examined.

## 6. Probe dispositions

- H-P-1, `holmes_r7_probe` (H-E-2, H-E-3): ARCHIVE. It is investigative, with a broad oracle and no single contract. Cases C2 (root type only through `extend type`), D (Boolean, escaped string) and E (brace-less `schema @d` bound by an extension) match round 6 follow-ups F-8, F-10 and F-4. If those follow-ups are taken up, MINIMIZE_THEN_PROMOTE each case into `normalized_schema_roots.rs` or `normalized_schema_directive_arguments.rs`. Each would still need calibration against a fault, which I did not do.
- H-P-2, the fault patches: ARCHIVE as calibration evidence. Faults H-E-5 and H-E-7 serve as calibration records for the two depth tests.

## 7. Coverage limits and next checks

- Base-versus-head digest differential over 46 files: REPORTED only (PR body and issue 1110 comment). Next check, if wanted: build at `713a6cd0` and compare `normalize-sdl --hash` outputs.
- `cargo xtask preflight` steps other than fmt, clippy and workspace tests were not run. That includes docs-check and docs-replay, which touch the edited Markdown.
- I did not read `docs/rust-standard.md` in full, so compliance-ledger and ratchet items there are unexamined, apart from clippy and fmt.
- Round 6 follow-ups F-2, F-4, F-5, F-7, F-8 and F-10 are unchanged at this head. My probe exercised F-4, F-8 and F-10 and found the behavior correct; they remain test gaps.
- Out of scope by header: #1115, #1121, #1119, #1133, #1128, #1129, #1139, #1140, #1134, #1135, #1138, #1141, number semantics (#1137).
