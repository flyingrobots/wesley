# Blind pass: flyingrobots/wesley at dc4928fd

Candidate: `dc4928fdcc1148c68827347b52df6a5600d79f5f`, change `4a9b8a91..dc4928fd` (4 files).
Worktree: `$TMPDIR/…`.
No pull request, issue, review branch or other case material was read. Issue #1115, which the docs cite, was not opened.

Basis labels: SOURCE (bytes read), EXECUTED (run in this pass; outputs in this directory), INFERENCE.

## Result

The change does what it was described to do at every entry point I could find. No defect in the root-resolution behavior was found. Six findings follow: two LOW, four INFORMATIONAL.

## 1. Verification: readers of root types

| Reader | Path | Uses | Consistent |
| --- | --- | --- | --- |
| `list_schema_operations_sdl` | `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L22-L53` | `resolve_root_types`, then `operation_types_for_type` per object definition and extension | yes (SOURCE, EXECUTED) |
| `compile_operation_artifact` | `crates/wesley-core/src/adapters/apollo.rs#L245-L291` | `extract_root_types` + `root_for_operation`, and `list_schema_operations_sdl` for the field | yes (SOURCE, EXECUTED) |
| `resolve_operation_selections_with_schema_input` | `crates/wesley-core/src/adapters/apollo/selection_coordinates.rs#L52-L85` | `extract_root_types` + `root_for_operation` + `is_declared` | yes (SOURCE, EXECUTED) |
| `resolve_operation_selections_with_schema` | `selection_coordinates.rs#L17-L23` | wraps the input-aware form | yes (SOURCE, EXECUTED) |
| `wesley schema operations`, `wesley emit *` | `crates/wesley-bin/src/schema.rs#L94`, `emit.rs#L65` | `list_schema_operations_sdl` | yes (SOURCE, EXECUTED for `schema operations` and `emit rust`) |
| `wesley operation selections --schema` | `crates/wesley-bin/src/operation.rs#L38` | `resolve_operation_selections_with_schema_input` | yes (SOURCE, EXECUTED) |
| `wesley doctor` | `crates/wesley-bin/src/doctor.rs#L199` | `list_schema_operations_sdl` on a fixed SDL | not affected (SOURCE) |

Both `extract_root_types` (`schema_roots.rs#L118-L121`) and the listing path go through the single `resolve_root_types` (`#L137-L165`), so the three public functions cannot disagree about which roots exist (SOURCE).

Other hits for the default names are not root resolvers (SOURCE): `operation_scope_name` in `crates/wesley-emit-rust/src/lib.rs#L321-L327` and `crates/wesley-emit-typescript/src/lib.rs#L381-L383` map `OperationType` to an identifier prefix; `crates/wesley-emit-codec/src/lib.rs#L302` and `crates/wesley-core/src/domain/operation.rs#L96` are test fixtures; `domain/schema_delta/root_types.rs#L19-L25` uses "root" to mean every object type in a diff and never consults schema bindings. `SchemaDefinition`/`SchemaExtension` are otherwise read only for directives (`schema_types.rs#L199-L200`, `schema_directives.rs#L48-L49`, `directive_usage.rs#L93,L133`).

## 2. Falsification attempts

Commands were run with `CARGO_TARGET_DIR=<worktree>/target CARGO_INCREMENTAL=0`.

| Id | Attempt | Command | Exit | Outcome |
| --- | --- | --- | --- | --- |
| B-A-1 | Shipped tests at pin | `cargo test --locked -p wesley-core --test explicit_schema_roots` | 0 | 9 passed (`shipped_head.txt`) |
| B-A-2 | Shipped tests against base `schema_roots.rs` (file swapped, then restored from `dc4928fd`) | same | 101 | 5 failed, 4 passed (`shipped_on_base_source.txt`) |
| B-A-3 | 30-case behavior matrix at pin | `cargo test --locked -p wesley-core --test blind_probe_matrix -- --nocapture` | 0 | `probe_matrix_head.txt` |
| B-A-4 | Same matrix against base source | same | 0 | `probe_matrix_base_source.txt`; 10 cases differ, all in the described direction |
| B-A-5 | 7 asserting probes at pin | `cargo test --locked -p wesley-core --test blind_probe_more -- --nocapture` | 0 | 7 passed (`probe_more_head.txt`) |
| B-A-6 | Full crate suite at pin | `cargo test --locked -p wesley-core` | 0 | all suites ok (`full_wesley_core_head.txt`) |
| B-A-7 | Mutations m1 to m5 (`mutations.txt`) | shipped test file; m5 full crate suite | 101 x4, 0 x1 | m1 to m4 killed; m5 survived (finding B-F-1) |
| B-A-8 | CLI on a query-only explicit schema | `wesley schema operations`, `operation selections`, `emit rust` | 0, 2, 0 | `cli_head.txt` |
| B-A-9 | Format and lint | `cargo fmt -p wesley-core --check`; `cargo clippy --locked -p wesley-core --all-targets -- -D warnings` | 0, 0 | clean (`fmt_check.txt`, `clippy.txt`) |

Base-versus-pin differences seen in B-A-4 (EXECUTED):

- Implicit schema where `Query` is an interface, `Mutation` an input, or `Subscription` a scalar (cases A, B, C): no root now. At base, selection resolution returned `Ok(["Query.ping"])` and `Ok(["Mutation.a"])` for A and B.
- Implicit schema with no type of the default name (D, W, Z): the new `Schema does not define a <kind> root operation type` replaces `Unknown selection parent type '<Name>'` and `Schema root operation '<f>' not found for <Kind>`.
- Explicit `schema` omitting a kind (K, M, N, N2): the omitted kind no longer lists or resolves; `schema { query: Mutation }` no longer also lists `Mutation` as the mutation root.

No difference at base for: duplicate and replacing bindings (F, F2, G, H, H2, O, S), undefined bound roots (I, P), extension-only roots (J, R), directive-only `extend schema` (L), same type bound to two kinds (E), and the parse error for `schema { }` (V).

Other probes that held (EXECUTED): shorthand `{ ... }` and the non-input selection variant fail against a mutation-only explicit schema; a selected query compiles when the same document holds a mutation with no root, and selecting that mutation fails with the new diagnostic; `extend type` fields of an explicit root are listed while `extend type Mutation` under a query-only `schema` is not; an implicit schema and its spelled-out explicit equivalent list the same three operations.

Mutation results (EXECUTED):

- m1, implicit defaults always present: killed by `implicit_root_schema_without_mutation_type_has_no_mutation_root`.
- m2, `schema` definition ignored: killed by 4 tests.
- m3, extension-only types not counted: killed by `implicit_root_schema_counts_extension_only_mutation_type_as_root`.
- m4, `extend schema` treated as a `schema` definition: killed by `schema_extension_adds_mutation_root_to_implicit_root_schema_and_keeps_default_roots`.
- m5, interface, input and scalar types of the default names counted as roots: survived the whole `wesley-core` suite.

## 3. Documentation against observed behavior

`crates/wesley-core/README.md#L52`:

| Sentence | Verdict | Basis |
| --- | --- | --- |
| A `schema` definition with `extend schema` bindings names the roots | holds | EXECUTED (shipped tests; K, M) |
| An omitted kind has no root even when a default-named type exists | holds | EXECUTED (shipped tests; K, M, N) |
| Without `schema`, roots are default-named object types the document defines or extends; `extend schema` adds missing kinds | holds | EXECUTED (A to D, J, L, shipped tests) |
| A binding for a kind that already has a root replaces it, regardless of position; last binding wins | holds | EXECUTED (F, G, H, O, S, in-block duplicate) |
| graphql-js rejects a second binding and keeps the default-named type without `schema` | not checked by execution | INFERENCE: matches my recollection of graphql-js 16; graphql-js was not available to run |
| #1115 tracks rejecting the implicit case | not checked | issue not read |

Table row `list_schema_operations_sdl`: "the fields of the root operation types" holds (EXECUTED).

`CHANGELOG.md#L70`: every behavioral clause holds (EXECUTED), including the shorthand query case and the CLI sentence for `schema operations` and `emit rust`. `emit typescript` and the two `le-binary` emitters share `prepare_emit` (SOURCE) and were not run. The `#1115` clause was not checked.

## 4. Findings

### B-F-1. The "object types only" half of the implicit rule has no test (LOW, INTRODUCED)

- Trigger: a later edit makes `implicit_root_types` count non-object definitions named `Query`, `Mutation` or `Subscription`.
- Affected: `resolve_operation_selections_with_schema_input` would again return `Ok(["Query.ping"])` for `interface Query`, as base did.
- Consequence: the regression lands with a green suite. Behavior at the pin is correct.
- Evidence: EXECUTED, mutation m5 in `mutations.txt` (full `cargo test --locked -p wesley-core`, exit 0); cases A, B, C in the two matrix outputs.
- Citations: `crates/wesley-core/src/adapters/apollo/schema_roots.rs#L181-L199`; `crates/wesley-core/tests/explicit_schema_roots.rs#L293-L437`; `docs/testing-standard.md#L115-L128` (rule 4).

### B-F-2. A bound but undefined root type gives a misleading compile diagnostic (LOW, PRE_EXISTING)

- Trigger: `schema { query: Missing }` or `extend schema { mutation: Nope }` with no such type, then `compile_operation_artifact`.
- Affected: the compile error is `Schema root operation 'ping' not found for Query`, while selection resolution says `Schema root operation type 'Missing' is not defined` and blames the schema.
- Consequence: both fail, so no wrong artifact; the compile message points at the operation instead of the schema. Identical at base.
- Evidence: EXECUTED, cases I and P in both matrix outputs.
- Citations: `crates/wesley-core/src/adapters/apollo.rs#L260-L270`; `selection_coordinates.rs#L67-L76`.

### B-F-3. CHANGELOG names two affected commands and omits a third (INFORMATIONAL, INTRODUCED)

- `wesley operation selections --schema` also changes: exit 2 with `Schema does not define a mutation root operation type` (EXECUTED, `cli_head.txt`). The entry names the underlying function but lists only `schema operations` and `emit` as commands.
- Related, PRE_EXISTING and untouched: `docs/cli.md#L24` and `#L173-L174` (generated from help) and `docs/getting-started.md#L110` describe root operations by the default names only.
- Citations: `CHANGELOG.md#L70`; `crates/wesley-bin/src/operation.rs#L32-L47`.

### B-F-4. New helpers are wider than their use, and one doc comment describes a use no code makes (INFORMATIONAL, INTRODUCED)

- `resolve_root_types`, `implicit_root_types` and `RootTypes::root_type_name` are `pub(super)` but referenced only inside `schema_roots.rs` (SOURCE, repository search).
- The `implicit_root_types` comment says comparing two maps slot by slot "tells whether a document's root bindings mean the same as the implicit form"; nothing performs that comparison.
- Citations: `schema_roots.rs#L70,L137,L167-L181`; `docs/rust-standard.md#L219` (15.1), `#L239` (16.4).

### B-F-5. Test-standard conformance gaps in the new test file (INFORMATIONAL, INTRODUCED)

- Three test names join two behaviors with "and" (`#L143`, `#L195`, `#L333`); rule 3 says that means two tests.
- Six of nine tests state no oracle (`#L8-L291`); rule 6 asks for one. The last three do.
- Four of nine tests pass on the base source (B-A-2). Two are named or act as controls; the other two pin behavior that base already had, and m3 and m4 show they can fail. This is not a defect, but "would fail on the unfixed code" is true of five tests, not nine.
- `explicit_mutation_only_schema_omits_ordinary_query_object` (`#L106-L140`) checks compilation only; the selection-resolution path for a shorthand query is unasserted there. My probe shows it behaves correctly.
- Citations: `docs/testing-standard.md#L96-L113`, `#L140-L152`, `#L198-L204`.

### B-F-6. Rebinding a kind silently replaces the root; only the implicit case is said to be tracked (INFORMATIONAL, PRE_EXISTING, disclosed)

- Trigger: `extend schema { query: Other }` beside `type Query`; two bindings of one kind across `schema`, `extend schema`, two `schema` blocks, or inside one block.
- Affected: the earlier root's fields vanish from all three functions with no diagnostic.
- Consequence: differs from the stated intent that extension bindings "add to those defaults", for inputs that are not valid GraphQL. README and CHANGELOG disclose it. README scopes #1115 to "the implicit case", so the explicit duplicate cases (O, S, in-block) appear to have no tracked follow-up.
- Evidence: EXECUTED, cases F, F2, G, H, H2, O, S and `duplicate_binding_inside_one_schema_block_last_wins`; unchanged from base.
- Citations: `schema_roots.rs#L307-L331`; `crates/wesley-core/README.md#L52`.

Also noted, not a finding: the new message starts with a capital letter, against `docs/rust-standard.md#L175` (9.5), but it is the wording the task specifies and matches every neighbouring message.

## 5. Coverage limits

- `cargo xtask preflight`, release-profile tests, `--no-default-features`, and other crates' test suites were not run.
- `emit typescript`, `emit le-binary-*` and the CLI at base were not executed.
- The graphql-js comparison in the README and the content of #1115 were not verified.
- No fuzzing or generated inputs; probes are hand-picked examples. Malformed-CST paths (`Schema root operation missing ...`, `Object type missing name`) were read, not triggered.
- Files outside `crates/` were searched only for the three public function names.

## 6. Worktree state

- `schema_roots.rs` was swapped to base once and mutated five times; each time restored with `git show dc4928fd:<path> > <path>`.
- Both probe files were copied here and deleted by literal path.
- The CLI run created a git-ignored `.parley-vous/` directory in the worktree (three receipts and a `.gitignore`); I removed those files and the two empty directories by literal path.
- Final `git status --porcelain` is empty, `git status --ignored` shows only `target/`, HEAD is `dc4928fd`, and `git diff --quiet dc4928fd` succeeds (EXECUTED).

## 7. Files in this directory

`blind_probe_matrix.rs`, `blind_probe_more.rs`, `shipped_head.txt`, `shipped_on_base_source.txt`, `probe_matrix_head.txt`, `probe_matrix_base_source.txt`, `probe_more_head.txt`, `full_wesley_core_head.txt`, `mutations.txt`, `cli_head.txt`, `cli/`, `fmt_check.txt`, `clippy.txt`.
