# Moriarty: under what conditions does it fail?

Case `wesley-pr1104-r1`, round 1. Target: pull request flyingrobots/wesley#1104 at `4ca023d30aff46613a1502fcdc534c741f9a4d8a`, base `713a6cd0eee2cf7679d3d77de7baad80008f1822`. Role: falsification. This is testimony only: no verdict, no repair menu.

The root-binding logic was the strongest hinge and I attacked it first. It held. The weaker hinge is the one the change borrowed: the schema description and the schema-level directives are written by renderers that predate this change, and those renderers do not round-trip. The contract in flyingrobots/wesley#1110 names descriptions, schema-level directives and idempotence explicitly, so their defects are now this change's defects on the new surface.

## Basis, execution and isolation

- **Read:** the packet; the three exhibits; `AGENTS.md`; the diff of the sealed range for all source, test, fixture and documentation files; `adapters/apollo/schema_roots.rs` in full; the base version of `normalize_schema_sdl` and `push_description` (through `git show`, read-only).
- **Not read:** `docs/rust-standard.md` and `docs/testing-standard.md` beyond the changed hunks; other investigators' directories; `wesley-bin` sources beyond a search for callers.
- **Ran, in the assigned worktree at the sealed head:** `cargo build --locked -p wesley-bin`; `cargo test --locked` on one scratch probe file and on the pull request's own test targets; the built `wesley` binary on two scratch inputs. No network beyond cargo's cache. No isolation beyond the separate worktree.
- **Worktree state after the work:** `git status --short` shows two untracked entries and no modified tracked file: `crates/wesley-core/tests/moriarty_probe.rs` and `moriarty-scratch/` (four small GraphQL files). The CLI runs wrote receipts under `.parley-vous` in the worktree root; nothing was deleted.
- **No product source was edited at any time.** No deliberate mutant was run (see M-A-9).
- **Handling event:** midway, a message from the commissioning agent replaced the permission to mutate source in place with a throwaway-worktree procedure and set a shell-script form. Commands issued before it used the `cd X && ...` form; commands after it follow the new form.
- **Redaction:** the saved cargo outputs had the worktree's absolute path replaced with `<worktree>`. Nothing else was altered.

### Evidence files (this directory)

| File | SHA-256 | Content |
| --- | --- | --- |
| `moriarty_probe.rs` | `43c0d4cf9e2570bc44cf49b8b3974307a8e18417e9efe4ea3c7724ef884783a8` | The probe, copied from `crates/wesley-core/tests/moriarty_probe.rs` in the worktree |
| `probe-run-1.out` | `74ad693748debe7758594f7e22c3ccfd83a98c8964b5631e5fec40786a6f2f6a` | Tests `a_`, `b_`, `c_`: descriptions, root shapes, schema directives |
| `probe-run-2.out` | `a2a54afcd0b0a7dd8660d67971485311647c14f61e138f16d51249f9708457b3` | Test `d_`: type-level controls and narrowing |
| `probe-run-3.out` | `b705c4e5beb8daed2ee7e62d29ab9388db2eebffcf42e3967dfc67f9173fa04b` | Test `e_`: operation entry points before and after normalizing |
| `cli-quoted.graphql`, `cli-indented.graphql` | `fe53e4c6...f9b614`, `96a5aaf9...9a3e5d` | CLI inputs |
| `cli-run.out` | `998d1b3d1009378610146efe06b79cd63eaec5809ac2d5d8fba253cdd9f2035b` | CLI commands, output and exit codes |
| `suite-run.out` | `4f11ff1c0bd461231bfd2df3179edf21f9adb0bc90dd0d19a943b973b585c755` | The pull request's own tests |

_Table 1. Saved evidence. All commands ran from the worktree root._

Commands:

```text
cargo test --locked -p wesley-core --test moriarty_probe -- --nocapture --test-threads=1     (probe-run-1; exit 0)
cargo test --locked -p wesley-core --test moriarty_probe d_controls -- --nocapture --test-threads=1   (probe-run-2; exit 0)
cargo test --locked -p wesley-core --test moriarty_probe e_operation -- --nocapture          (probe-run-3; exit 0)
cargo test --locked -p wesley-core --test normalized_schema_roots --test generated_contracts -- --nocapture   (suite-run; exit 0)
cargo test --locked -p wesley-bin --test cli normalize_sdl                                    (suite-run; exit 0)
target/debug/wesley --human normalize-sdl [--hash] --schema moriarty-scratch/<name>.graphql   (cli-run)
```

The probe tests assert nothing; they print. "Exit 0" means the probe ran, not that the product passed. Each printed block shows the source, `N1 = normalize(source)`, whether `normalize(N1) == N1`, the listed root operations of both, and whether `lower(source) == lower(N1)`.

## Findings

### M-F-1. A schema description is written in a form that does not read back

- **Related contracts:** #1110 rows "Normalizing already-normalized SDL: identical bytes", "Parse, normalize, parse again: semantics preserved", "Schema extensions, schema-level directives and descriptions: no silent information loss", and the principle that distinct meanings get distinct bytes. Pull request description: "Normalizing stays idempotent". `docs/testing-standard.md` line 134 lists "`normalize_schema_sdl` is idempotent" among Wesley's promises.
- **Status:** CONFIRMED. **Basis:** EXECUTED (M-A-1, M-A-2), SOURCE.
- **Mechanism:** `schema_definition_form` takes the decoded description (`repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L171-L177@24c3f47c20ec1e6e5ed58596da897ae2fe263618`), and `render_schema_definition` hands it to `push_description` (`repo:crates/wesley-core/src/domain/normalized_schema_definition.rs#L55@3e1776095e279b152bfc7dbcfb6dcea35dd8bedb`). `push_description` wraps the decoded value in `"""` after replacing `"""` with `\"\"\"` (`repo:crates/wesley-core/src/domain/normalized_sdl.rs#L455-L460@5eda51b0d953ee25f06aec195d43eb0c92cfc0cf`). A block string is not a faithful container for an arbitrary decoded value: reading it strips common indentation and blank first and last lines, a quote before the closing delimiter makes four quotes, a backslash before it makes the `\"""` escape, and `\"\"\"` is not an escape at all.
- **Evidence, all valid input:**

| Schema description (decoded value) | What happens | Probe label |
| --- | --- | --- |
| Ends with a quote: `The API we call "storefront"` | `N1` begins `"""The API we call "storefront""""`. `normalize(N1)`, `lower(N1)` and operation listing all fail: `ParseError "expected definition"` at 1:1. Through the CLI: first run exit 0 with digest `af75f6a0...`, second run exit 2. | `desc-block-ends-with-quoted-word`, `desc-ends-with-quote`, `cli-run.out` |
| Ends with a backslash: `path C:\` | `N1` unparseable: `unterminated string value` | `desc-ends-with-backslash` |
| A later line indented: `Storefront API` / `  - indented note` | Not idempotent. `N1` keeps the indent, `N2 = normalize(N1)` loses it, `N3 == N2`. CLI digests: `bf0c4ef2...` for the source, `08feb649...` for its own output. | `desc-block-indented-continuation`, `desc-all-lines-after-first-indented`, `cli-run.out` |
| Ends with a line feed, or begins with blank lines | Not idempotent; the second pass drops them | `desc-trailing-newline`, `desc-leading-blank-line` |
| Contains a carriage return | Not idempotent; the second pass gives a line feed | `desc-carriage-return` |
| Contains `"""`, against a different description that contains the six characters `\"\"\"` | **Same normalized bytes** for two different descriptions. Reading `N1` back gives the second description, not the first. | pair `desc-triple-quote-vs-literal-backslashes` |

_Table 2. Schema descriptions that break a contract row. Outputs are in `probe-run-1.out` and `probe-run-2.out`._

- **Controls:** a single-line description, one with two leading spaces, and an empty one are idempotent (`desc-leading-spaces`, `desc-empty`). The same defects appear on a type description at the sealed head (`control-type-desc-block-indented-continuation`, `control-type-desc-ends-with-quote`), a path the change did not touch.
- **Impact:** a schema whose `schema` definition carries a multi-line description with an indented line, or a description ending in a quote → a consumer who stores the normalized text or its digest, or who feeds normalized text back to Wesley → the digest of the normalized text is not the digest of that text's own normal form; or the stored "canonical" text cannot be parsed at all; or two schemas that differ in their description share a digest.
- **Severity:** MODERATE. It is a direct failure of two rows of the decision table and of the stated idempotence, on valid and ordinary input (an indented list in a description is common), but it is bounded to schemas whose description has one of these shapes, and root bindings are unaffected. I leave to the front office whether the non-negotiable principle makes the collision row weigh more.
- **Prevalence:** UNKNOWN downstream. In this repository the one schema description (`test/fixtures/cli-canon/qw.graphql`) is a single line and is not affected (SOURCE).
- **Origin:** the renderer is PRE_EXISTING: `push_description` has the same body at the base. The schema-description surface is INTRODUCED: at the base `normalize_schema_sdl` called `render_normalized_sdl(&ir, &directive_argument_types)` and wrote no schema description, so these inputs normalized to text that read back. For them, read-back and idempotence regress. The base behavior is SOURCE and INFERENCE; I did not execute the base.
- **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED to all three audiences; the pull request description and `CHANGELOG.md` state that the description is kept and that normalizing stays idempotent.
- **Test coverage:** the description row rests on `schema_description_survives_normalizing` and the CLI golden, both with the single-line value `Storefront API`. The generated family has no descriptions. No test would fail for any row of Table 2 (SOURCE; `suite-run.out` shows the suite passing at the sealed head).
- **Disposition (suggested):** REQUIRED_REPAIR. **Decision relevance:** acceptance criterion 2, "every row of its invariant table is established and tested".
- **Next check:** a property over description values (round trip of the decoded description, and `normalize(normalize(x)) == normalize(x)`), for the schema and for types; decide whether type descriptions are in this change or a filed follow-up.

### M-F-2. A schema-level directive with an enum inside an input object normalizes to text that Wesley rejects

- **Related contracts:** the same idempotence and read-back rows; "schema-level directives: no silent information loss".
- **Status:** CONFIRMED. **Basis:** EXECUTED (M-A-3), SOURCE.
- **Mechanism:** `render_graphql_value` renders the fields of an object value with no expected type (`repo:crates/wesley-core/src/domain/normalized_sdl.rs#L390-L402@5eda51b0d953ee25f06aec195d43eb0c92cfc0cf`), so an enum literal nested in an input object is written as a string. The change now sends `ir.schema_directives` through this renderer (`repo:crates/wesley-core/src/domain/normalized_sdl.rs#L28-L32@5eda51b0d953ee25f06aec195d43eb0c92cfc0cf`).
- **Evidence:** for

  ```graphql
  enum E { X Y }
  input I { e: E }
  directive @c(i: I) on SCHEMA
  extend schema @c(i: { e: X })
  type Query { a: Int }
  ```

  `N1` begins `extend schema @c(i: { e: "X" })`, and `normalize(N1)` and `lower(N1)` fail with `directive '@c' at SCHEMA 'schema' argument 'i' expects 'E' but received a String value` (`schema-directive-nested-enum-minimal`, `probe-run-2.out`). The same holds with custom roots, where the directive is on the `schema` definition (`schema-directive-nested-enum-with-custom-roots`).
- **Controls:** a top-level enum argument and a list of enums round-trip (`schema-directive-top-level-enum`, `schema-directive-enum-list`). String escapes and a block-string argument round-trip (`directive-string-escapes`, `directive-block-string-arg`). The same failure exists on a type-level directive (`control-type-directive-nested-enum`).
- **Impact:** a schema with a declared schema-level directive that takes an input object holding an enum → a consumer who re-reads normalized SDL → the normal form is refused by the tool that wrote it; its digest is the digest of invalid SDL.
- **Severity:** MODERATE. **Prevalence:** UNKNOWN; no fixture in the repository has this shape as far as the four composition fixtures and `qw.graphql` show (string arguments only; SOURCE, partial search).
- **Origin:** renderer PRE_EXISTING; exposure on the schema level INTRODUCED (the base wrote no schema-level directive, so such a schema normalized to text that lowered; INFERENCE from base source). **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED.
- **Disposition (suggested):** INVESTIGATE or FOLLOW_UP at the front office's judgment: the defect is in shared rendering code outside the changed lines, but the change is what makes it reachable from a `schema` definition. **Decision relevance:** acceptance criterion 2, rows on idempotence and schema-level directives.
- **Next check:** render nested values against the input type's field types; add a schema-directive case with a nested enum to the directive round-trip tests.

### M-F-3. Two observations about equal and distinct meanings on schema directives

- **Status:** HYPOTHESIS as defects; the behavior is CONFIRMED by execution (M-A-4). **Basis:** EXECUTED for behavior, INFERENCE for whether the contract counts them.
- **(a) An enum literal and a string share bytes on an undeclared `wes_` directive.** `extend schema @wes_cfg(mode: X)` and `extend schema @wes_cfg(mode: "X")` normalize to the same text, `@wes_cfg(mode: "X")` (pair `wes-directive-enum-vs-string`). The two also lower to equal IR, so the loss is in the IR's value model, not in this change's code. Whether Wesley counts them as distinct meanings is a contract question I cannot settle from the exhibits.
- **(b) Order of a repeated directive across `schema` and `extend schema` follows document order.** `extend schema @t(n: "z")` written before `schema @t(n: "a") { query: Query }` gives `@t(n: "z") @t(n: "a")`; the reverse document order gives `@t(n: "a") @t(n: "z")` (pair `repeat-order-across-definition-and-extension`). Root bindings from the same two places are deliberately order-independent (`reordered_root_declarations_have_one_normal_form`), and the normalizer otherwise ignores the order of definitions. If a definition's directives are meant to precede its extensions' regardless of position, these are one meaning with two digests. Both forms are idempotent and both lower to their source's IR.
- **Severity:** LOW. **Origin:** PRE_EXISTING model, EXPOSED on the schema level. **Disclosure:** the pull request discloses only that differently named directives are sorted by name; neither point above is stated.
- **Disposition (suggested):** FOLLOW_UP. **Decision relevance:** does not by itself fail a tested row; it bears on "equivalent meanings share one canonical form" only if the owner rules these equivalent or distinct.
- **Next check:** an owner ruling on both; then a test either way.

## Attempts

### M-A-1. Schema description shapes

- **Hypothesis:** wrapping a decoded description in a block string loses or corrupts it. **Attacked contract:** idempotence; no silent loss of descriptions.
- **Method:** probe test `a_schema_descriptions`: eleven descriptions on `schema { query: Query }`, three pairs. Oracle: GraphQL block-string semantics, and the contract's own fixed-point and read-back rows, checked by calling the public functions twice. Control: single-line description; the same value on a type.
- **Outcome:** CONFIRMED_FINDING (M-F-1). **Artifacts:** `probe-run-1.out`, `probe-run-2.out`.
- **Limits:** eleven hand-picked values, not a generated family. Escaped Unicode and CRLF sources untried.

### M-A-2. The same through the CLI

- **Method:** `wesley --human normalize-sdl` on two files, then on its own output; `--hash` on both.
- **Outcome:** CONFIRMED_FINDING (M-F-1): exit 2 on the second pass for the quoted description; two different digests for the indented one. **Artifacts:** `cli-run.out`, the two input files.
- **Limits:** human output only; JSON-lines output not exercised.

### M-A-3. Schema-level directive arguments

- **Hypothesis:** the directive renderer loses argument types on the newly written schema applications.
- **Method:** probe tests `c_schema_directives` and `d_controls_and_narrowing`: string escapes, block string, nested input object, lists, enum, null, float, at `extend schema` and at `schema`. Oracle: `lower(N1) == lower(source)` and the fixed point.
- **Outcome:** CONFIRMED_FINDING (M-F-2) for an enum nested in an input object. NOT_REPRODUCED for string escapes, block-string arguments, top-level enums, enum lists, null and booleans. A float `1.5e3` is rewritten `1500.0` and is stable.
- **Artifacts:** `probe-run-1.out`, `probe-run-2.out`.

### M-A-4. Directive order and literal kinds

- **Method:** pairs in `c_schema_directives`. **Outcome:** INCONCLUSIVE as defects; behavior recorded in M-F-3. The disclosed case (differently named directives sorted by name, `@b @a` equal to `@a @b`) behaves as disclosed, and its IR equals the source's.

### M-A-5. Root-binding shapes outside the generated family

- **Hypothesis:** some root shape makes the normal form lose, gain or change a root, or split one meaning. **Attacked contract:** all root rows of #1110.
- **Method:** probe test `b_root_shapes`, seventeen documents: default type declared only by `extend type Query`; `extend schema { query: Query }` without a definition; definition plus extension that together equal the defaults; root bound to a missing type; root bound to an `interface Query`; default name declared only as a scalar; one type for two kinds; swapped defaults; subscription-only beside `type Query`; a type named `schema`; duplicate kind in one definition; brace-less `schema @f` with an `extend schema` binding; directive-only document with no types. Oracle: listed operations and IR equal before and after, fixed point, and expected equality with the implicit bytes where the meaning is the implicit one.
- **Outcome:** NOT_REPRODUCED. Every accepted document was idempotent, kept its operations and IR, and the three spellings of "query is `Query`" (`type` alone, `schema` plus `extend type`, `extend schema` binding) share digest `87826edd...`. `schema { }` and `extend schema { }` are parse errors. The brace-less `schema @f` with an extension binding normalizes to `extend schema @f` and reads back the same.
- **Artifacts:** `probe-run-1.out`.
- **Limits:** hand-picked; invalid bindings are issue 1115's territory and I checked only that they are stable, not that they are right.

### M-A-6. Operation entry points before and after normalizing

- **Hypothesis:** `resolve_operation_selections_with_schema` or `compile_operation_artifact` treats a normalized schema differently from its source (joint behavior with pull request 1106).
- **Method:** probe test `e_`: a 343-document family built like the one in `generated_contracts.rs` with one extra shared field per type; ten operations each; compare the debug rendering of the selections result and of the artifact's registration, or of the error.
- **Outcome:** NOT_REPRODUCED: `compared 3430 (schema, operation) pairs; disagreements: 0`. **Artifacts:** `probe-run-3.out`.
- **Limits:** the probe did not count how many of the 3430 results were successes rather than equal errors, so the share of non-trivial comparisons is unknown. It compares only `registration` of the artifact.

### M-A-7. The pull request's own tests and counts

- **Method:** ran the two core test targets and the CLI filter. **Outcome:** all pass at the sealed head: 13 in `normalized_schema_roots`, 7 in `generated_contracts`, 5 CLI tests; the family test prints `checked 343 rooted schemas: 118 meanings, 118 normal forms`, matching the pull request description. **Artifacts:** `suite-run.out`.
- **Limits:** I did not rerun the red commit or the stated calibration mutants.

### M-A-8. Callers that might concatenate normalized text

- **Hypothesis:** a caller joins several normalized documents and now trips the two-definitions refusal. **Method:** source search for `normalize_schema_sdl` and `render_normalized_sdl` under `crates/`. **Outcome:** NOT_REPRODUCED: the callers are `wesley normalize-sdl` and a fixed minimal schema in `doctor`. **Basis:** SOURCE. **Limits:** the Node package and any consumer outside `crates/` were not searched.

### M-A-9. Deliberate mutants

- **Outcome:** NOT_ATTEMPTED. The budget went to counterexamples on the contract rows. The pull request's calibration claims (forcing a definition, a fixed type name, swapped lines) are REPORTED, not reproduced here.

## Faulty-probe corrections

None. One caution on reading `probe-run-1.out`: the `desc-carriage-return` block contains a raw carriage return in `N1`, which some viewers hide.

## Limits and untried vectors

- The base commit was not executed; statements about base behavior come from reading its source.
- Not tried: CRLF line endings and Unicode escapes in descriptions; descriptions on directive definitions, fields and arguments (same renderer, likely the same result); a non-repeatable directive on both `schema` and `extend schema`; very large inputs; the JSON-lines CLI output; the `wesley schema diff` and `emit` paths on normalized input; Windows.
- The documentation hunks were read but not checked claim by claim against the code, beyond the idempotence statements cited in M-F-1.
- The negative results apply to the listed inputs and methods only.
