# MORIARTY: round 7 falsification, wesley-pr1104-r7

Role: Moriarty (falsification), fresh context. Plain voice.
Target: flyingrobots/wesley#1104 at sealed head 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (base 713a6cd0eee2cf7679d3d77de7baad80008f1822).

## What I read, ran and did not inspect

- Read: the role packet; exhibits pr-body.md and issue-1110.md; the range diff of
  `adapters/apollo.rs`, `adapters/apollo/schema_roots.rs`, `adapters/apollo/schema_directive_spelling.rs`,
  `domain/normalized_schema_definition.rs`, `domain/normalized_sdl.rs`, `CHANGELOG.md`,
  `docs/architecture.md`, `docs/testing-standard.md`; `schema_directives.rs` (unchanged, called by the
  speller); `tests/normalized_schema_roots.rs` lines 100-350; the generators in
  `tests/generated_contracts.rs` and `tests/normalized_schema_directive_arguments.rs` (by search);
  apollo-parser 0.8.7 `cst/node_ext.rs` (string and block-string decoding).
- Not read: exhibits/issue-1035.md, the full CLI test file, `normalized_literal.rs` (a move),
  the README beyond the grep hits, other roles' evidence, earlier rounds.
- Already knew: nothing about this repository beyond the packet.

## Execution and isolation basis

- All builds and tests ran in the fault tree `tree-moriarty-faults` (detached at the sealed head),
  `CARGO_TARGET_DIR=.../target-moriarty`, `--locked --offline`. No network use observed. No process
  isolation beyond separate directories; credentials not specifically protected (the commands were
  `cargo test` on repository code and my probe file only).
- Disk before first build: 223 GiB available; before later builds 220 and 217 GiB. After the
  prescribed `cargo clean` (removed 6953 files, 1.2 GiB): 216 GiB available.
- The subject worktree was not modified. The fault tree's tracked files were restored after each
  fault (`git status --short` printed only `?? crates/wesley-core/tests/moriarty_probes.rs`).
- Probe test left in the fault tree as instructed; copy at `evidence/moriarty/moriarty_probes.rs`
  (SHA-256 f981fae2410cc0bdddd38d1bbc1325f9b6bf91cdc0c33c7b59c4d14a45ba234a; the final version,
  P1-P17). Command:
  `CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r7/target-moriarty cargo test --locked --offline --manifest-path ~/.local/state/baker-street/cases/wesley-pr1104-r7/tree-moriarty-faults/Cargo.toml -p wesley-core --test moriarty_probes -- --nocapture`
  run from the agent's default directory, exit 0 every time (the probe asserts nothing; it prints).
  Its stdout is quoted below where it matters; the full stdout was not saved to a file because
  file-writing redirection is not permitted, and the probe replays deterministically.

## Attempts

### M-A-1: panic on a lone surrogate escape in the new description or argument paths
- Hypothesis: `String::from(StringValue)` in apollo-parser unwraps `char::from_u32`; a lone `\uDC00`
  in a schema description or schema directive string could panic the normalizer.
- Method: probe P1/P1b. Oracle: any `Err` is acceptable; a panic is a defect.
- Outcome: NOT_REPRODUCED. Both give `ParseError { message: "unpaired surrogate in unicode escape sequence", ... }`.
  The lexer refuses before decoding.

### M-A-2: schema-level directives bypass lowering's validation
- Hypothesis: the new speller reads schema directives straight from the CST; if lowering does not
  validate schema-level applications, normalization would write applications that lowering refuses
  elsewhere (duplicate non-repeatable, wrong argument type, wrong location, undeclared, missing
  required argument).
- Method: probes P7-P11, each with a type-level control (P7b-P11b), plus `lower_schema_sdl` on P7/P8.
- Outcome: NOT_REPRODUCED. Every schema-level case is refused by lowering with the same class of
  error as its type-level control (for example `duplicate non-repeatable directive '@a' at SCHEMA 'schema'`).

### M-A-3: same-name repeats split between `schema` and `extend schema` depend on document order
- Hypothesis: two documents that differ only in whether the extension precedes the definition mean
  the same schema but get different normal forms.
- Method: probe P2a/P2b with `directive @r(v: Int) repeatable on SCHEMA`.
- Outcome: behavior observed: `schema @r(v: 1) @r(v: 2) {` versus `schema @r(v: 2) @r(v: 1) {`;
  both are fixed points. Not raised as a finding: the CHANGELOG entry at the head states "the order
  ... of one directive repeated across `schema` and `extend schema`, is tracked in
  flyingrobots/wesley#1129", which the case header excludes. Recorded for completeness only.

### M-A-4: implicit-root comparison and orphan extensions, extension-only roots, crosswise roots
- Probes P3 (`extend type Mutation` without a definition), P4 (`extend schema @a` with no roots),
  P5 (description on `extend schema`), P12 (root bound to an extension-only type), P13 (braced
  `\u{1F600}` escape in a description), P14 (Query and Mutation bound crosswise).
- Outcome: NOT_REPRODUCED for every one. P3 keeps its mutation operation after normalizing
  (`["Mutation Mutation.m", "Query Query.a"]`, same set as the source); P5 is a parse error; all
  normalized outputs are fixed points.

### M-A-5: deliberate fault `implicit-roots-count-any-type-kind`
- Patch: `evidence/moriarty/implicit-roots-count-any-type-kind.patch`
  (SHA-256 b4b54cdb48ff6e0d5b5290e9e2749369bed56449378ca147f8c5e97ad887bcc3). `implicit_root_types`
  also counts an input object or interface named `Query`/`Mutation`/`Subscription` as an implicit root.
- Expected red: #1110 row 1. `schema { query: Query }` beside `type Query` and `input Mutation` means
  the implicit form (only object types are default roots), so it must normalize to the implicit bytes.
- Command: `cargo test ... -p wesley-core --no-fail-fast` (whole crate) in the fault tree.
- Result: PASSED (exit 0, every wesley-core test green, including `explicit_schema_roots`,
  `generated_contracts`, `normalized_schema_roots`). Mutant SURVIVED.
- Non-equivalence check (probe P16 under the mutant): the explicit document normalized to
  `schema {\n  query: Query\n}\n\ninput Mutation ...` while the implicit one had no `schema` block;
  `P16 same normal form: false` (and false for `interface Subscription`). Unmutated head: both
  `true`, both without a `schema` block.
- Restored with `git apply -R`; record: `evidence/moriarty/mutant-implicit-roots-count-any-type-kind.txt`.
- Finding: M-F-1.

### M-A-6: deliberate fault `block-string-admits-control-characters`
- Patch: `evidence/moriarty/block-string-admits-control-characters.patch`
  (SHA-256 054d9e1e25fc8092633e51d67bb5dfbc09b47a0610f576c3a38d17a7a8beb291). `block_string_holds`
  refuses only `\r` instead of every control character other than `\n` and `\t`.
- Expected red: the documented rule (CHANGELOG, PR body, architecture.md) that such a description
  is written as a quoted string with escapes.
- Command: `cargo test ... -p wesley-core --no-fail-fast --test normalized_schema_description --test generated_contracts --test normalized_schema_roots`.
- Result: PASSED (9/9, 7/7, 15/15). Mutant SURVIVED.
- Non-equivalence check (probe P17 under the mutant): descriptions holding U+0000, U+0001, U+000C,
  U+007F, U+0085 were written as block strings with the raw character; apollo-parser read each back
  to the same value ("fixed point: yes"). Unmutated head: `"a\u0001b"`, `"a\u0000b"`, `"a\fb"`
  (escaped, quoted), and `"ab"` / `"ab"` with raw U+007F / U+0085 inside a quoted string, which
  GraphQL October 2021 SourceCharacter (U+0020 and above) admits.
- Restored; record: `evidence/moriarty/mutant-block-string-admits-control-characters.txt`.
- Finding: M-F-2.

### M-A-7: deliberate fault `implicit-roots-ignore-type-extensions` (NOT_ATTEMPTED)
- Patch written (`evidence/moriarty/implicit-roots-ignore-type-extensions.patch`, SHA-256
  6826ced41036c2fe8435189f5ebcec6345079bcc5b8f848600a5d0a3a7d97f08) but never applied or run. I
  skipped it because `explicit_schema_roots::implicit_root_schema_counts_extension_only_mutation_type_as_root`
  appears to cover it. That is an inference from the test name; I did not run it.

Deliberate faults run: 2 (both survived). None killed.

## Findings

### M-F-1: no test pins #1110 row 1 when a non-object type carries a default root name
- Related: acceptance criterion 2 (every row of the #1110 invariant table tested by executing code),
  row 1 ("explicit bindings that mean the same thing: same normalized bytes and digest").
- Status: CONFIRMED (test gap). Basis: EXECUTED (M-A-5 mutant survival, P16 non-equivalence and
  control), SOURCE (`schema_roots.rs#L242-L260` at 05f574c0, which counts only
  `ObjectTypeDefinition`/`ObjectTypeExtension`).
- Product behavior at the head: correct. P16a/P16b and P16c/P16d share bytes.
- Impact: trigger: a later change to `implicit_root_types` (shared with #1106's root resolution)
  that counts a non-object type of a default name. Then `schema { query: Query }` beside
  `input Mutation` would get a different digest from the implicit form, and the suite would stay
  green. Who is affected: maintainers relying on the suite, and consumers whose stored digests
  would move without any visible change.
- Severity: LOW. The product is correct today; the gap covers one sub-case of a tested row.
- Prevalence: UNKNOWN in downstream schemas. A type named `Mutation` or `Subscription` that is not an
  object type is unusual.
- Origin: INTRODUCED (the row-1 contract and its tests are new in this PR; the function predates it
  through #1106). Intentionality: NO stated intent. Disclosure: UNDISCLOSED. The PR body maps row 1
  to tests that use object types only.
- Disposition: FOLLOW_UP. It does not meet the adverse-consequence rule for REQUIRED_REPAIR (no
  current wrong output), unless the front office reads criterion 2 as requiring this sub-case.
- Next check: add a row-1 case with `input Mutation` or `interface Subscription` beside
  `schema { query: Query }`, then rerun the mutant to confirm the new case catches it.

### M-F-2: the documented control-character rule for schema descriptions has no detecting test
- Related: CHANGELOG at head ("The quoted form is used for a value that ... holds a carriage return
  or a control character other than a tab or line feed"); `normalized_schema_definition.rs#L140-L145`.
  Acceptance criterion 5 (documentation claims match the code) holds. This finding is about
  coverage only.
- Status: CONFIRMED (test gap). Basis: EXECUTED (M-A-6 survival, P17 under the mutant and at the head).
- Product behavior at the head: matches the documentation (P17 output above).
- Impact: trigger: a change that admits C0 controls into the block-string form. Then normalized SDL
  would carry raw U+0000-U+001F characters that a GraphQL October 2021 lexer refuses. Wesley's own
  apollo-parser 0.8.7 accepts them, so every round-trip test stays green. The digest of every such
  description would also change silently. Who is affected: consumers that read normalized SDL with
  another GraphQL tool, and digest pinners.
- Severity: LOW. Current behavior is correct; the gap is in coverage of a documented rule.
- Prevalence: control characters in schema descriptions are rare (UNKNOWN downstream).
- Origin: INTRODUCED. Intentionality: NO. Disclosure: UNDISCLOSED. The PR body's calibration list
  does not cover this branch, and the 8-piece description family includes `\r` and `\t` but no
  other control character.
- Disposition: FOLLOW_UP.
- Next check: assert the exact quoted spelling for a description holding U+0001 (the oracle is the
  documented rule, not the round trip), then rerun the mutant.

No finding at HIGH or above. No faulty probe needed correction.

## Untried vectors and limits

- Not run: wesley-bin CLI tests, `cargo xtask preflight`, the differential digest run over the 46
  tracked GraphQL files (reported in the PR body, not reproduced here), and mutants on
  `resolve_root_types`, the directive speller's enum and wide-integer paths, or the depth bound.
  The PR body reports that earlier rounds calibrated several of these; I did not verify that.
- Numbers: not attacked (excluded; #1137).
- My probes used finitely many hand-picked inputs. Negative results cover only those inputs and
  apollo-parser 0.8.7.
- No stateful code (polling, retries, saved evidence, readiness) is in scope, so the stateful code
  review matrix does not apply.
