# MORIARTY: case wesley-pr1104-r6, round 6, initial inquiry (falsification)

Role: Moriarty. Fresh agent context (Claude, Opus 5.5). Plain voice. Sealed head
`9990ec6c9652274682640b3d2498df6e3b1ba11a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`,
review basis FULL. I read no other role's directory and no earlier case directory.

## What I read

- Packet `packets/moriarty.md` in full.
- Exhibit `exhibits/issue-1110.md` (decision and invariant table). Not read: `pr-body.md`, `issue-1035.md`.
- The diff `713a6cd0..9990ec6c` for `crates/wesley-core/src`, `CHANGELOG.md`, `crates/wesley-core/README.md`,
  `docs/architecture.md`, `docs/testing-standard.md`, `crates/wesley-bin/tests/cli/schema.rs`,
  `test/fixtures/normalized-sdl/schema-definition*`, `crates/wesley-core/tests/generated_contracts.rs`.
- Whole or in part at the head: `adapters/apollo/schema_roots.rs` (L1-340), `schema_directives.rs` (L40-190),
  `schema_types.rs` (L80-280), `apollo.rs` (L98-260), `domain/normalized_sdl.rs` (L270-354),
  `tests/normalized_schema_directive_arguments.rs` (L240-318), test names in the three new test files.
- apollo-parser 0.8.7 from the local cargo registry: `src/cst/node_ext.rs` L150-400 (string and block-string
  value decoding), lexer surrogate handling (grep), parser default recursion limit 500 (grep).

Already known before this case: nothing about this repository beyond the packet.

## Execution basis

- All builds and tests ran in the fault tree `tree-moriarty-faults` (detached at the sealed head, verified
  with `git rev-parse HEAD`), with `CARGO_TARGET_DIR=.../target-moriarty`, `--locked --offline`.
  The subject worktree was only read.
- The CLI binary built from the fault tree ran from my write directory with `--human` first.
- Isolation: separate directories only. No network sandbox beyond `--offline`; no credential protection
  beyond not using any. Shared cargo registry under `~/.cargo`.
- `df -g` available: 112 GiB before the first build; 114, 130, 157, 202, 214 GiB before later builds;
  **230 GiB after `cargo clean`** (which removed 8860 files, 1.6 GiB).
- Setup failure during the run: midway, the shared cargo registry lost the source and `.crate` of
  `chacha20 0.10.2` and `rand_core 0.10.1`, both compiled successfully earlier in this case. I deleted
  nothing; the cause is outside my directories and UNKNOWN. After that, every `cargo test --offline`
  failed with `failed to download chacha20 v0.10.2 ... --offline was specified`. One fault was therefore
  BLOCKED (M-A-12).
- Probe file: `crates/wesley-core/tests/moriarty_probes.rs` in the fault tree (untracked, left there),
  copy at `evidence/moriarty/probes/moriarty_probes.rs`, sha256
  `fa024c1b579a3fa2a21fedb85d6756d8719b182360c8143273bf859a3383fdc7` (both copies).
- Fault patches in `evidence/moriarty/faults/`. Each was applied with `git apply`, tested, and reverted
  with `git apply -R`; `git status --short` showed only the untracked probe file after each revert.

## Attempts

### M-A-1 README Listing 3 normalizes to Listing 4

- Hypothesis: the README example output is not what the code produces.
- Method: probe `m_a_1`, normalize Listing 3, compare with Listing 4 bytes; check fixed point, root
  operations and IR equality.
- Outcome: NOT_REPRODUCED. Output equals Listing 4 exactly; fixed point holds.

### M-A-2 Empty schema description against no description

- Hypothesis: `"" schema { query: Query }` normalizes to the same text as no description (an erased
  distinction), or the output `""""""` does not read back.
- Method: probe `m_a_2`; also a blank block string `"""   \n   """`, which decodes to the empty string.
- Outcome: NOT_REPRODUCED. Empty description gives `""""""` + `schema { query: Query }`; absent gives no
  schema block; both are fixed points; the two spellings of the empty value share one normal form.

### M-A-3 Default-named root type known only through `extend type`

- Hypothesis: normalization changes meaning when `Subscription`/`Mutation` exists only as an orphan
  `extend type` (the implicit-default set could differ between source and output).
- Method: probe `m_a_3`; `schema { query: Query }` + `type Query` + `extend type Subscription`; and an
  implicit-root document with `extend type Mutation`. Oracle: fixed point, same root operations, same IR.
- Outcome: NOT_REPRODUCED. Lowering turns an orphan extension into a type of the same kind
  (`schema_types.rs` L152-156, L243-253), so the implicit set is stable across normalization.

### M-A-4 Extension before definition; non-object type with a default name

- Method: probe `m_a_4`; `extend schema { mutation: M }` written before `schema { query: Q }`; and
  `scalar Mutation` beside `schema { query: Query }`.
- Outcome: NOT_REPRODUCED. Both are fixed points with unchanged operations; the scalar case writes no
  schema block, which matches the implicit form.

### M-A-5 Schema directive literal spelling

- Hypothesis: a block string and a quoted string of one value get different normal forms; enum and string
  merge; comments or commas leak into the output.
- Method: probe `m_a_5`.
- Outcome: NOT_REPRODUCED. `"""a\n  b"""` and `"a\nb"` both give `"a\nb"`; `X` and `"X"` stay distinct;
  comment ignored; object fields sorted. Observation only (numbers are out of scope, #1137): `1e2` gives
  `100.0`, `-0` gives `0`, `2.50` gives `2.5`, `1.0` stays `1.0`. These match the CHANGELOG's number
  sentence.

### M-A-6 Depth bound far past 64

- Hypothesis: the 64-level bound is enforced only at 65; deeper input crashes (stack) before the bound.
- Method: probe `m_a_6`, nested lists at depths 65, 300, 490, 499, 500, 501, 2000.
- Outcome: NOT_REPRODUCED. 65 to 500 give the `directive` lowering error "nests a literal more than 64
  levels deep"; 501 and 2000 give the parser's "parser recursion limit reached". No crash. Lowering runs
  first without its own bound (#1140, excluded), but the parser limit of 500 caps it.

### M-A-7 Description with implicit roots and extension directives

- Method: probe `m_a_7`; `"d" schema { query: Query mutation: Mutation }` + `extend schema @wes_a`.
- Outcome: NOT_REPRODUCED. Output `"""d"""` / `schema @wes_a { query: Query mutation: Mutation }`, fixed
  point, operations unchanged.

### M-A-8 Repeats that lowering lets through; brace-less schema

- Hypothesis: a repeated object field nested inside list and object, under a declared directive whose
  argument is a custom scalar (lowering keeps the last value there), escapes the speller's refusal.
- Method: probe `m_a_8`; `@d(v: [{ k: [{ a: 1, a: 2 }] }])` with `directive @d(v: JSON) on SCHEMA`.
  Control: `lower_schema_sdl` of the same document succeeds. Also brace-less `schema @wes_a`.
- Outcome: NOT_REPRODUCED. Normalizer refuses "schema directive '@d' argument 'v' repeats input field 'a'".
  Brace-less alone: lowering accepts, normalizer refuses "schema definition binds no root operation type",
  as the CHANGELOG says. Brace-less plus `extend schema { query: Query }` normalizes to
  `schema @wes_a { query: Query }`, a fixed point.

### M-A-9 CLI claims about composition fixtures

- Method: built `wesley`, ran `wesley --human normalize-sdl --schema <fixture>` from the write directory on
  `test/fixtures/composition/game.graphql` and `core.graphql`; `cargo test -p wesley-bin --test cli
  normalize_sdl` (5 passed).
- Outcome: NOT_REPRODUCED. `game` exits 2 with "duplicate non-repeatable directive '@wes_import' at SCHEMA
  'schema'"; `core` prints `extend schema @wes_package(name: "test.core")` first. Both match CHANGELOG.
  I did not build the base, so the "digest changed / unchanged" table in the CHANGELOG and issue comment
  remains REPORTED, not reproduced. Source inference: `render_normalized_sdl` only prepends an optional
  schema block, and the moved `render_graphql_value`/`list_item_type_reference` are equivalent to the
  removed code (the only edit replaces indexing with `get(1..)`/`first()` on a list known non-empty), so a
  document that yields `ImplicitRoots` with no schema directives renders the same bytes as before.

### M-A-10 Fault `implicit-roots-ignore-type-extensions`

- Patch `faults/implicit-roots-ignore-type-extensions.patch`, sha256
  `8c0751599b62fe49f182ff8897a4f1af5a509138e5ce96d4cfe49b0131765091`: `implicit_root_types` stops
  counting `ObjectTypeExtension` names (shared by root resolution from #1106 and the normalizer).
- Command: `cargo test --locked --offline -p wesley-core --no-fail-fast`.
- Expected red: an extension-only default-named type is no longer a root.
- Result: KILLED by `explicit_schema_roots::implicit_root_schema_counts_extension_only_mutation_type_as_root`
  (a #1106 test) and by my probe `m_a_3`. **None of the PR's own normalizer tests failed**
  (`normalized_schema_roots` 15/15, `normalized_schema_description` 6/6,
  `normalized_schema_directive_arguments` 12/12, `generated_contracts` 9/9 passed).

### M-A-11 Fault `form-ignores-description-for-implicit-roots`

- Patch sha256 `5d4df7d169dd632a62c5d1680bf2866b382816bbc8d5db989c7155031641b1fb`: the `ImplicitRoots`
  choice ignores the description, so a described schema with default roots loses its description.
- Result: KILLED. 4 tests in `normalized_schema_description`, `schema_description_survives_normalizing`,
  and `generated_contracts::described_schemas_share_a_normal_form_only_when_their_descriptions_are_equal`
  failed.

### M-A-12 Fault `form-skips-implicit-comparison-without-definition`

- Faulty first attempt, archived: `form-trusts-extension-bindings-without-definition.patch` (sha256
  `1696dd2a35a0289e79a783e18a0061cac87d4cb6f6bef64aac31ed343c5e12d8`) did not compile (E0382, use of moved
  `definition`). Failed setup, not a result. Reverted.
- Corrected patch, new name, sha256 `fa932ee841377befd88dacc2b2220e8de00de12d8807ff8c53668b842f7e5a57`:
  without a `schema` definition, always choose `ImplicitRoots`, dropping `extend schema` bindings that
  replace or add roots.
- Result: KILLED by both root-family tests in `generated_contracts`. Failure output checked against the
  expected red: seed 150, `extend schema { query: CustomQuery subscription: CustomSubscription }` beside the
  default types; source operations `Query CustomQuery.inCustomQuery`, normalized operations
  `Query Query.inQuery`. The hand-written `normalized_schema_roots` suite (15/15) did not detect it; only the
  generated family does.

### M-A-13 Fault `form-implicit-defaults-ignore-type-extensions`

- Patch sha256 `32d8dd73ccf4302a4e687eaf126da36e9114eb57bebe6b43e91353daca1f8fa8`: the normalizer computes
  its own implicit set from `ObjectTypeDefinition` only, leaving the shared #1106 function intact.
- Outcome: BLOCKED. Applied, then the cargo registry lost `chacha20 0.10.2` (see Execution basis); the build
  could not start offline. Reverted; tree clean.
- Source inference in its place: `grep "extend type"` over `normalized_schema_roots.rs`,
  `normalized_schema_description.rs`, `normalized_schema_directive_arguments.rs` and
  `generated_contracts.rs` finds nothing, and the root family in `generated_contracts.rs` defines every
  type with `type`. So no normalizer test feeds an extension-only default-named root type. Probe `m_a_3`
  would detect this fault by its operations oracle (first input: source has no subscription root, output
  would gain one). Survival against the PR's tests is a HYPOTHESIS until run.

## Findings

### M-F-1 No normalizer test covers a default-named root type that exists only through `extend type`

- Related contract: #1110 rows "Implicit roots, and explicit bindings that mean the same thing: same
  bytes" and "A root left out ... while a type of the default name exists: absence preserved"; README and
  architecture doc state the implicit defaults are object types "the document defines or extends".
- Status: CONFIRMED for the coverage gap (SOURCE: grep above; EXECUTED: M-A-10, where the PR's own suites
  all passed under the shared-function fault). HYPOTHESIS that a normalizer-local fault survives the PR's
  tests (M-A-13 BLOCKED).
- Basis: SOURCE, EXECUTED, INFERENCE.
- Evidence: `repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L242-L260@9990ec6c` (the
  extension clause at L247); `repo:crates/wesley-core/tests/generated_contracts.rs` root family
  (`rooted_schema`, all `type` definitions); M-A-10 output; probe `m_a_3`.
- Impact: trigger: a later change to `schema_definition_form` or `implicit_root_types` that drops the
  extension case only in the normalizer → consumers storing normalized-SDL digests → a schema such as
  `schema { query: Query } type Query extend type Subscription {...}` would normalize to text that reads
  back with a subscription root, erasing the distinction the #1110 contract protects, with no failing
  normalizer test. Today the code is correct (M-A-3) and the shared function is guarded by the #1106 test.
- Severity: LOW. No present defect; a regression guard is missing for one input shape.
- Prevalence: UNKNOWN for downstream schemas; none in the repository's normalizer tests.
- Origin: INTRODUCED (the normalizer tests are new in this range). Intentionality: UNKNOWN.
- Disclosure: UNDISCLOSED to maintainers.
- Disposition: FOLLOW_UP (no recorded acceptance criterion names extension-only types; the joint #1106
  test covers the shared function).
- Decision relevance: does not by itself prevent the scoped decision; it bears on the acceptance item
  "every row of its invariant table is established and tested" only for this input variant.
- Next check: run M-A-13 when the registry is restored; if it survives, add an extension-only case
  (probe `m_a_3`'s first input) to the root family or to `normalized_schema_roots.rs`.

### M-F-2 Hand-written root tests do not cover an `extend schema` binding without a `schema` definition

- Status: CONFIRMED (EXECUTED, M-A-12: the fault passed all 15 `normalized_schema_roots` tests and was
  killed only by `generated_contracts`).
- Impact: none today; the generated family kills the fault. Recorded so that a later reduction of that
  family is not mistaken for redundant coverage.
- Severity: INFORMATIONAL. Origin: INTRODUCED. Disposition: FOLLOW_UP (no repair required).
- Decision relevance: none for the scoped decision; the contract row is tested by an executing test.

## Claims I attacked that held

- README Listing 3 → Listing 4: SUPPORTED (EXECUTED, M-A-1).
- Normalizer refuses brace-less `schema @directive` with no binding while lowering accepts it: SUPPORTED
  (EXECUTED, M-A-8).
- Repeated object field is refused even where lowering keeps the last value: SUPPORTED for the nested
  custom-scalar case (EXECUTED, M-A-8).
- 64-level bound refuses, and deeper input errors rather than crashes: SUPPORTED for nested lists up to
  2000 (EXECUTED, M-A-6).
- CHANGELOG number examples (`1e2` → `100.0`, `-0` → `0`): SUPPORTED (EXECUTED, M-A-5).
- `game.graphql` refused by lowering for a duplicate `@wes_import`: SUPPORTED (EXECUTED, M-A-9).
- Schema description reads back for block-string edge cases: the PR's 4,096-seed family and M-A-2
  agree; I found no counterexample by reading `block_string_holds` against apollo-parser's
  `unescape_block_string` (SOURCE).

## Limits and untried vectors

- Not built: the base commit. The digest comparison over the 46 tracked GraphQL files is REPORTED.
- Not run: `cargo xtask preflight`, the full workspace test suite, Windows.
- M-A-13 BLOCKED by the registry loss; four faults run (three KILLED, one BLOCKED), one archived faulty
  patch.
- Not attacked: emitter and registry paths (IR unchanged by this range, by source), performance, the
  exhibits `pr-body.md` and `issue-1035.md`.
- Out of scope and only observed: number spelling (#1137), lowering's missing depth bound (#1140),
  replaced root bindings in invalid documents (#1115).
- Stateful code review reference: not applicable; the change has no polling, retries, saved evidence or
  readiness decisions.
