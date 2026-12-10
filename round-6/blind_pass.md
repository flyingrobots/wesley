# Blind pass, round 6: wesley-pr1104-r6

Combined Holmes and Moriarty pass by one fresh agent (Claude, Opus 5.5). Plain voice.

## Basis

- Sealed head: 9990ec6c9652274682640b3d2498df6e3b1ba11a. Base and merge base: 713a6cd0eee2cf7679d3d77de7baad80008f1822. `git rev-parse HEAD` in tree-blind returned the sealed head.
- Read: both role packets; exhibits pr-body.md, issue-1035.md, issue-1110.md; the full production diff (apollo.rs, schema_roots.rs, schema_directive_spelling.rs, normalized_schema_definition.rs, normalized_sdl.rs, domain/mod.rs); normalized_literal.rs by diff only (moved code); the CHANGELOG, README, architecture.md and testing-standard.md diffs; the new fixture and golden; normalized_schema_roots.rs in full; the value table of normalized_schema_directive_arguments.rs; `directive_value_to_json` and `description_from`; apollo-parser 0.8.7 `unescape_string` and `unescape_block_string` (the read side of every spelling rule).
- Not read: exhibits/prior-findings.md (by instruction); any other role's directory; cases r4 and r5. docs/rust-standard.md and docs/testing-standard.md were not read in full; only the testing-standard diff was read. This is a coverage limit.
- Not examined: the PR's red-commit history (92339db6, 8cb2381f and the others); the base-versus-head differential digest run (I did not build the base); the "69 accepted pairings" count.
- Prior knowledge: none of this repository beyond what this session read.

Execution: cargo 1.100-era toolchain on this Mac, `--locked --offline`, one target dir (target-blind), no network. Subject tree used read-only for `cargo test`. Probes and faults only in tree-blind-faults. The wesley binary was run once from the write directory with `--human`. No process isolation beyond directories. df -g available before first build: 114 GiB; before later builds 111, 124, 134, 148, 227 GiB (other processes were freeing space). After `cargo clean` (removed 19195 files, 2.5 GiB): **232 GiB available**.

## Executed at the sealed head (subject tree)

- `cargo test -p wesley-core --test normalized_schema_roots --test normalized_schema_description --test normalized_schema_directive_arguments --test generated_contracts`: 15 + 6 + 12 + 9 passed, 0 failed.
- `cargo test -p wesley-bin --test cli normalize_sdl`: 5 passed (includes the new schema-definition golden and the pinned digest).
- With `--nocapture`: "checked 343 rooted schemas: 118 meanings, 118 normal forms"; "checked 2801 distinct descriptions from 4096 seeds: 2801 normal forms". These match the PR body and testing-standard.md.
- `wesley --human normalize-sdl --schema test/fixtures/composition/game.graphql`: exit 2, "duplicate non-repeatable directive '@wes_import' at SCHEMA 'schema' in directive", as CHANGELOG says. `core-ext.graphql` normalizes to `extend schema @wes_import(from: "core.graphql") @wes_package(name: "test.core")` plus its type.

## Claims

| ID | Proposition | Assessment | Basis | Evidence / notes |
| --- | --- | --- | --- | --- |
| H-C-1 | The #1035 case (custom query root, mutation added by `extend schema`) keeps both bindings after normalizing, re-lowers to the same IR, and normalizes byte-identically a second time | SUPPORTED | SOURCE, EXECUTED | normalized_schema_roots.rs#L34-L105; passed |
| H-C-2 | An implicit-root schema normalizes to the same bytes as before (control) | SUPPORTED | SOURCE, EXECUTED | `implicit_root_schema_normalizes_without_a_schema_definition`; CLI goldens and pinned digest pass. Not compared against a base build |
| H-C-3 | The form is chosen by meaning: ImplicitRoots exactly when resolved roots equal `implicit_root_types` and there is no description | SUPPORTED | SOURCE, EXECUTED | schema_roots.rs#L144-L178; fault form-choice-ignores-description KILLED by 5 tests |
| H-C-4 | Every effective root is written, in query/mutation/subscription order | SUPPORTED | SOURCE, EXECUTED | normalized_schema_definition.rs#L70-L88; fault definition-omits-subscription KILLED by the 343-document family (118 meanings fell to 58 forms) |
| H-C-5 | Each of the eight #1110 invariant rows has a test that runs the normalizer | SUPPORTED, with H-F-1 as a gap in the directive-argument witness set | SOURCE, EXECUTED | PR body Table 2 matches the test names I read and ran |
| H-C-6 | Joint #1106/#1035 coverage: listed operations and compiled operations agree before and after normalizing | SUPPORTED | SOURCE, EXECUTED | generated family test; `operations_compile_the_same_against_normalized_custom_roots`; blind probes C, F, G |
| H-C-7 | The schema description reads back unchanged | SUPPORTED for the tested families | SOURCE, EXECUTED | `block_string_holds` agrees with apollo-parser `unescape_block_string` on blank lines (space and tab), common indent, CR handling, `"""` and a trailing quote or backslash; fault block-blank-ignores-tab KILLED (seed 3072); probes B (empty description) and E (CRLF) pass |
| H-C-8 | Schema-level directive arguments are written from source literals, so an enum name, a string and a wide integer keep their kind wherever they appear | SUPPORTED by code and probes; test witnesses narrower than the claim (H-F-1) | SOURCE, EXECUTED | schema_directive_spelling.rs#L121-L144. Probes D and J pass at head: block string, escapes, surrogate pair, `false`, quote and backslash all read back |
| H-C-9 | Repeated argument names and repeated object field names are refused; nesting past 64 levels is refused | SUPPORTED | SOURCE, EXECUTED | schema_directive_spelling.rs#L35-L44, #L97-L102, #L171-L173; tests pass; probe I (64 objects in a list) refused |
| H-C-10 | Order of directives and arguments is pinned by a test | SUPPORTED | SOURCE, EXECUTED | `schema_directives_and_their_arguments_are_written_in_name_order` passes; not re-calibrated here (the PR reports its calibration) |
| H-C-11 | The digest change is disclosed in CHANGELOG.md | SUPPORTED | SOURCE | CHANGELOG diff lines 9-17 |
| H-C-12 | `normalize_schema_sdl` lowers exactly as `lower_schema_sdl` does before rendering | SUPPORTED | SOURCE | both call `ApolloLoweringAdapter::new(0).lower_document(parse_document(..))` (schema_types.rs#L107-L109) |
| H-C-13 | Of the 46 tracked GraphQL files, 11 are refused by both base and head, "operation documents and invalid fixtures" | UNRESOLVED (base not built). At head, over the 42 files under test/fixtures, 31 normalize and 11 are refused; the operation document operation-artifacts/rename_symbol.graphql normalizes (to empty text) rather than being refused | EXECUTED (head only) | probe A |

## Findings

### H-F-1 / M-F-1: no committed test writes a Boolean or an escape-requiring string in a schema-level directive argument

- Related: H-C-5, H-C-8; #1110 rows "parse, normalize, parse again: semantics preserved" and "no silent loss"; acceptance criterion 2 (each row tested by executing code).
- Status: CONFIRMED. Basis: EXECUTED (two deliberate faults) and SOURCE (the 22-value table in normalized_schema_directive_arguments.rs#L19-L42 has no Boolean, no block string, no string holding a quote, backslash, line feed or control character).
- Evidence: fault `directive-string-unescaped` (writes `"` + value + `"`) and fault `directive-boolean-always-true` (writes every Boolean as `true`) each passed every committed test in wesley-core and wesley-bin (`cargo test --no-fail-fast -p wesley-core -p wesley-bin`). The first was caught only by blind probe D (normalized text failed to parse: "unexpected line terminator"); the second by nothing. See faults/*.result.md.
- Impact: trigger: a later change to the speller that mishandles Booleans or escapes → audience: maintainers of wesley-core, and consumers of normalized SDL digests → consequence: a schema-level `false` could normalize as `true` (two schemas with different meanings share bytes and a digest) or the normalizer could emit text it cannot read, with CI green. The code at the sealed head is correct (probes D and J, EXECUTED); this is a gap in regression protection, not a present defect.
- Severity: LOW. Prevalence: none at head. Origin: INTRODUCED (new speller, new test table). Intentionality: NO. Disclosure: UNDISCLOSED; the PR body cites `every_accepted_schema_directive_argument_reads_back_from_normalized_sdl` for directive arguments without saying its value set omits these kinds.
- Disposition: FOLLOW_UP by default. The front office may weigh it under acceptance criterion 2; adding `true`, `false`, `"q\"b\\"`, `"a\nb"` and a block string to ARGUMENT_VALUES (with matching declared types) would close it, and probe J is a ready oracle.
- Decision relevance: does not show a broken behavior; it bounds how much of H-C-8 the committed tests protect.

### H-F-2: an operation-only document normalizes to empty text that the normalizer then refuses

- Status: CONFIRMED. Basis: EXECUTED (probe A), SOURCE.
- Evidence: test/fixtures/operation-artifacts/rename_symbol.graphql → `normalize_schema_sdl` returns `Ok("")`; `normalize_schema_sdl("")` returns ParseError "Unexpected <EOF>." line 1 column 1. So the fixed-point row does not hold for documents with no type system definitions.
- Impact: trigger: normalizing a document with no types → affected: anyone normalizing twice → consequence: second pass errors. No schema-definition behavior is involved.
- Severity: INFORMATIONAL. Origin: PRE_EXISTING by inference (with no schema definition, extension or directive, `render_schema_definition` returns None and the rest of rendering is unchanged by this PR; base not built). Disposition: FOLLOW_UP or ACCEPTED; outside this PR's scope. Also note H-C-13: the PR body's description of the 11 refused files as "operation documents and invalid fixtures" is loose, since at least one operation document is not refused. The count itself matches.

No other finding. In particular I found no case where normalizing erased a root binding, a schema directive or a description, and no case where two meanings in the tested families shared a normal form.

## Attempts

| ID | Hypothesis | Method / oracle | Outcome |
| --- | --- | --- | --- |
| M-A-1 | Normalizing a real fixture changes its root operations, its IR schema directives, or is not a fixed point | Probe A over all 42 non-golden .graphql files under test/fixtures; oracle: #1110 rows | NOT_REPRODUCED for every schema. Only rename_symbol.graphql (H-F-2). First run used a faulty oracle (full Debug of SchemaOperation, which also compares argument and JSON-key order the existing normalizer sorts); it flagged catalog-service, collections and extension-folded. Corrected to the (kind, root, field) triple; the faulty version is described in the probe's comment |
| M-A-2 | An empty description is lost or not a fixed point | Probe B | NOT_REPRODUCED: `""""""` is written and is a fixed point |
| M-A-3 | Brace-less `schema @d` plus `extend schema { query: Query }` beside `type Mutation` gains or loses a root | Probe C, oracle #1040 root model | NOT_REPRODUCED: writes `schema @d { query: Query }`, operations equal |
| M-A-4 | Equal string values written differently (block vs quoted, `\u` escapes vs raw, surrogate pair) get different normal forms, or the IR value changes | Probe D | NOT_REPRODUCED |
| M-A-5 | CRLF inside a block description changes the normal form | Probe E | NOT_REPRODUCED |
| M-A-6 | An interface named `Mutation` is counted as an implicit root | Probe F | NOT_REPRODUCED |
| M-A-7 | A root type given only by `extend type` breaks the implicit comparison | Probe G | NOT_REPRODUCED |
| M-A-8 | A non-repeatable directive split across `schema` and `extend schema` is silently doubled | Probe H | NOT_REPRODUCED: lowering refuses it |
| M-A-9 | Mixed list/object nesting escapes the 64-level bound | Probe I (65 levels) | NOT_REPRODUCED: refused |
| M-A-10 | A Boolean or an escaped string in a schema directive argument does not read back | Probe J at head | NOT_REPRODUCED at head. Probe J was written after the fault runs and was not run against them |
| M-A-11 | Committed tests miss a broken description/root/form choice | Five deliberate faults, below | 3 KILLED, 2 SURVIVED (H-F-1) |

## Deliberate faults

All in tree-blind-faults, one at a time, applied with `git apply`, reverted with `git apply -R`, `git status --short` showing only the untracked probe each time.

| Name | Patch SHA-256 | Expected RED | Result |
| --- | --- | --- | --- |
| definition-omits-subscription | 4f3c44d0f5a222527aa6abc0f822953eda70ed1ca06e570e486e33f5cc5f1004 | subscription root lost; meanings collapse | KILLED by 2 generated_contracts tests |
| form-choice-ignores-description | c643d4781309b8e1eafa0dedd9a2ce06e9b572ef5502bac243c1c41622a09d33 | description with default roots dropped | KILLED by 5 tests |
| block-blank-ignores-tab | fe9b3ba9c8d45a6f42794532f4b7804a6d2fb134ec993bd44ea57f973072c103 | tab-only line written as block, read back as empty | KILLED by `normalizing_a_described_schema_twice_preserves_its_normal_form` |
| directive-string-unescaped | 897b441be50ba1a69fdf1a610909ca5858f28dbc69b909ae2772d67faa36ec38 | string with line feed unparseable | SURVIVED all committed wesley-core and wesley-bin tests; caught by probe D only |
| directive-boolean-always-true | a320c90a6d19cd34d6aa7a8e0f98c297fd7bb4d5bbb46bfe2f49423240f7f7b1 | `false` becomes `true` | SURVIVED everything run |

## Untried vectors and limits

- Base build and the 46-file base/head digest differential (PR body) were not reproduced.
- rust-standard.md and testing-standard.md were not read in full, so compliance with their ledgers is unexamined.
- Floats and numbers were not attacked (excluded, #1137).
- graphql-js acceptance of the `extend schema @d` form with no `schema` definition was not tested; no JS toolchain was used.
- Probes are finite; they certify nothing beyond their inputs.

## Artifacts (write directory)

- blind_probes.rs (copy of the untracked probe in tree-blind-faults), SHA-256 5e7e41ac35b8dce00e78bcfa48d368274ae0f9c0529041a59f94436d93cdb794
- faults/<name>.patch and faults/<name>.result.md for each of the five faults
