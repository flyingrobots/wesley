# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

### Changed

- `xtask preflight` now accepts `WESLEY_PREFLIGHT_SKIP_SLOW_XTASK_TESTS=1` to skip debug execution of `xtask/tests/generation_recovery.rs` and `xtask/tests/generation_stage.rs` in hosted CI (`rust-native.yml` and `release-crates.yml`), where both suites run ~18× faster in release mode (`Rust release tests` and `release-gauntlet`). Local `cargo xtask preflight` remains unchanged. `release-crates.yml` also normalizes `GITHUB_REF_TYPE`/`GITHUB_REF_NAME` when a tag-based dispatch supplies a different `-f tag=` input (#1242).
- `release-crates.yml` now downloads the pinned SHA-256-verified `cargo-audit` `0.23.0` binary instead of compiling from source, removes the duplicate `Cargo test` step in `release-gauntlet`, raises job timeouts to 60 minutes, normalizes concurrency groups to `release-crates-refs/tags/<tag>`, and accepts an optional `-f tag=vX.Y.Z` `workflow_dispatch` input so an existing annotated release tag can be published from `main` (#1241).

## [0.4.0] - 2026-12-26

### Breaking

- **The L1 IR is now version `1.2.0` and records operation roots, and every whole-schema `schema_id` changes** (#1121). Lowering writes `1.2.0` for every schema with a required `operationRoots` object: the object type serving `query`, `mutation` and `subscription` once implicit defaults, `schema` and `extend schema` are resolved. A kind without a root is absent, and `{}` means no roots. `compute_registry_hash` (`schema_id`, `wesley schema hash`'s `schemaHash`) hashes this member, so two schemas that differ only in their roots no longer share an id. Before, `type Query { a: Int } type Mutation { b: Int }` and the same schema with `schema { query: Query }` both hashed to `66ff3d56478efbab77cb84dabafdd373b27223db18529cd78e4d54bf3d2f90e9`; now they hash to `d51f9c5b47bc417c5e7ac92cd9e384686c1bed5f783d9362535539127ac5025a` and `748e93e3775a36af1dfec312ce741a641e07a68b2e98637d3ea315e44e639e91`. Because every lowered IR now carries the member and the new version, every whole-schema hash changes, even for a schema without roots. Per-type hashes from `compute_type_hashes` (`typeHashes`) do not change. This applies the rule decided in #1110: an identifier that claims semantic identity binds the schema's meaning.

  **Migration.** Regenerate every stored `schema_id`, `schemaHash`, pinned registry hash, extension-generation `shapeDigest` and the digests derived from it, and the `schema.hash` in external-target requests. A reader built on `wesley-ir` `0.4.0-alpha.2` or earlier rejects IR `1.2.0` by name in `ensure_supported_version`; update it to read the new version. The new reader accepts `1.0.0` and `1.1.0` documents with no roots and never reconstructs them from type names. It refuses a `1.2.0` document without `operationRoots`, and an older one that carries it. `schemas/ir.schema.json` and `schemas/wesley-extension-generation-input-v1.schema.json` declare `operationRoots` and pair it with `1.2.0`.

### Added

- On Unix, contributors can [stage two native outputs in a disposable fixture](docs/generation-stage.md) with `cargo xtask generation-stage`. A conflict at either destination preserves both outputs and the prior vector (#1177).

- On Unix, contributors can [restart interrupted fixture publication](docs/generation-stage.md#restart-or-read-a-fixture) with `cargo xtask generation-recover` and inspect a complete set with `cargo xtask generation-read`. The trace distinguishes verification of the cleanup rename from the subsequent checkpoint sync. The workspace cleaner refuses recognized generation state before removing outputs (#1178).

- `wesley-bin` (`wesley build --check [--config <path>] [--schema <id-or-path>] [--target <name>] [--json]`): added read-only CI drift verification over `StagedBuildPlan` without calling `publish()`, comparing every planned built-in and external-target artifact byte-for-byte against `workspaceRoot/<artifact.path>` via `symlink_metadata`, exiting `0` when all artifacts exist as regular files and match or exiting `2` with a deterministic drifted-path report (`missing`, `modified`, `not_regular_file`) in both human text and `--json` / `wesley.build.result` (`checked`, `drifted`), while cleaning up RAII staging directories on both success and failure (#1208).

- `wesley-bin` (`wesley build [--config <path>] [--schema <id-or-path>] [--target <name>] [--json]`): added multi-schema build orchestration over `ProjectManifest` with upward manifest discovery, `--schema` (id or path) and `--target` filtering that fails closed before invoking any target on unknown selectors, pre-execution validation of all selected external target descriptors (`descriptor.name == target.name`), single-pass schema lowering per unique schema (`lower_schema_sdl`, `compute_registry_hash`, `list_schema_operations_sdl`), staged execution of bound built-in emitters (`rust`, `typescript`, `le-binary-rust`, `le-binary-typescript`) and external targets, cross-target output path collision detection before writing, and atomic Stage 5 publication (#1204).

- `wesley-bin` (`wesley target run <descriptor> --schema <path> [--out-dir <dir>] [--json]`): added the external-process target executor and reusable internal five-stage execution engine (`execute_external_target` / `run_external_target`), gating execution on `validate_external_target_descriptor` before spawn, resolving `command.program` strictly relative to the descriptor directory without shell invocation or bare `PATH` lookup, piping `wesley.target-request/v1` over stdin with RAII-cleaned `stagingOutputRoot`, enforcing `execution.timeoutMs` (killing and reaping on expiry), failing closed on non-zero exit or protocol/digest mismatches, and publishing verified artifacts atomically (#1206).

- `wesley config validate` now resolves each declared `targets[].descriptor` path relative to the manifest directory, validates it with `validate_external_target_descriptor` (failing closed on missing/unreadable files, malformed JSON, unsafe or bare command programs, capability/protocol/output violations, and `descriptor.name != target.name` mismatches), and `wesley config inspect` (text and `--json`) additively reports resolved per-schema target bindings (`resolvedTargets`, `schemaTargetBindings`) alongside existing fields (#1207).

- `wesley-bin` (`wesley_bin::target_protocol`): added typed `wesley-target-v1` request/response/artifact-manifest/diagnostic codecs with strict `additionalProperties: false` deserialization, `apiVersion` and `requestId` checks, duplicate-path and path-safety enforcement against `allowedOutputDirs`, and staged-file SHA-256 verification rejecting symlinks escaping `stagingOutputRoot` (#1202).

- `wesley-core` (`ProjectManifest`, `DetailedSchemaPathConfig`, `ResolvedSchemaPath`, `ManifestTargetConfig`) now supports optional per-schema `schemaPaths[].targets` bindings (inheriting the `default: true` target when omitted, keeping explicit `targets: []` empty, and scoping `exclusiveGroup`/`conflictsWith` per resolved schema target set when any schema declares `targets`) and purely syntactic relative path-safety validation for `targets[].descriptor` (#1203).

- Recorded [ADR 0005](docs/adr/ADR-0005-project-manifest-target-binding.md) specifying backward-compatible `ProjectManifest` per-schema target bindings (`schemaPaths[].targets`, `targets[].descriptor`), rejecting in-file comment hints for v1, and defining the `wesley-target-v1` execution handshake (#1201).

- The [Rust collision example](docs/rfc/collision-corpus/coverage-report.md#check-the-reviewed-exception) accepts `--ws03` to check an allowlist against a synthetic approval for the frozen wrapper. It retains suppressed findings and reports invalid, expired, stale and unused requests (#1183).

- The opt-in [Rust collision example](docs/rfc/collision-corpus/coverage-report.md) reports parser coverage, exact schema name matches and the verified WS01 binding exclusion (#1182).

- Contributors can compare native [generation input vectors](docs/generation-inputs.md) with `cargo xtask generation-inputs`, including source and option changes that leave the generated bytes equal (#1175).

- `xtask`: added `cargo xtask verify-published-crates --tag vX.Y.Z` (and `--version X.Y.Z`) to verify crates.io sparse-index presence, non-yanked status, authorized ownership (`flyingrobots`), and `.crate` archive SHA-256 checksums for all published Wesley crates (#1158).

- `xtask`: instrumented `preflight`, `test`, `legacy-preflight`, `repo-bats`, `lean-core-check`, `docs-replay`, and `check --id <id> -- <command>` with a bounded Parley-vous development-history pilot (`cargo xtask history query|open`, pure read-only), streaming live output, preserving real exit codes and `SIGINT`/`SIGTERM` partial-diagnostic flush, sharing structured receipts and daily history segments across Git worktrees under `<git-common-dir>/parley-vous-dev/`, storing failing and interrupted diagnostics (as verified sidecars over 64 KiB) while discarding raw output on passing runs, degrading fail-open on history-sink errors and non-Unix hosts, and declaring `rust-version = "1.100"` on unpublished `xtask` (#1163).

- `wesley-cli-canon` joins the published crate set: the release workflow, `cargo xtask` release checks, `.continuum/release.yml` and `RELEASE.md` now cover seven crates (#1112).
- `wesley-core` (`check_schema_versions`, `check_schema_sdl_versions`, `SchemaVersionCheck`, `RootVersionCheck`, `SemverVersion`, `VersionCheckError`) and `wesley schema diff` (`--check-version --version-directive <name>`) now support opt-in declared-version checking per root (`OBJECT`) type against the SemVer bump required by the diff profile (#1081).

- `wesley-core` (`diff_schema_ir_with_profile`, `diff_schema_sdl_with_profile`, `DiffProfile`, `SemverBump`, `RootTypeDelta`, `ChangeKind::Description`) and `wesley schema diff` now group changes per root (`OBJECT`) type over their transitive closure, report `description` changes, and support `--profile graphql|json-wire` with SemVer classifications (`patch` for description-only, `minor` for optional field additions, `major` for required field additions, removals, retypes, and narrowed constraints) (#1080).

- `wesley-core` exposes `compute_type_hashes` and `wesley schema hash --json` emits `typeHashes` (deterministic per-object-type transitive-closure SHA-256 hashes) alongside the unchanged `schemaHash` (#859).

- `wesley`: schema-consuming CLI commands (`normalize-sdl`, `schema lower`, `schema hash`, `schema operations`, `emit *`, and `operation selections`) accept `--schema -` (and `-s -`) to read GraphQL SDL from stdin, rejecting empty stdin with a deterministic error (#174).
- `wesley-cli-canon`: added the `wesley.cli.canon/v1` JSON Schema (`schemas/wesley-cli-canon-v1.schema.json`), strict JSON decoder/validator, RFC 8785 JCS canonicalizer, domain-separated SHA-256 fingerprint, and `qw` golden digest vector (#1060).

- `WesleyIR`, `schemas/ir.schema.json`, and `wesley schema lower --json` preserve `schema`-level directive applications in the optional `schemaDirectives` map (omitted when empty) (#1079).
- Linux CI runs coverage-guided smoke tests for the public GraphQL SDL, operation-selection and manifest parsers, seeded from the checked-in replay corpus. CI retains crash inputs when the smoke fails (#916).

- `cargo xtask packaged-tests`, which `cargo xtask preflight` now runs, packages `wesley-cli-canon` and runs its tests and documentation example from the unpacked archive, outside the workspace. The run builds in a directory of its own whatever target or build directory the environment or a Cargo configuration file names, a file beside its scratch directory cannot stand in for a workspace file, scratch-directory cleanup is checked explicitly instead of relying on `Drop`, and I/O and JSON failures preserve their underlying error source (#1131).

- The CLI integration suite compiles a representative emitted Rust model with the workspace’s locked dependencies (#878).

- Windows CI runs the existing standalone SDL IR contract and parser corpus suites (#916).

- Semantic profiles can inspect directives on schema definitions and extensions, with their arguments and source order preserved. Ordinary shape IR and registry hashes retain their current encoding (#997).

- The Rust compiler exposes opt-in semantic profile lowering. A consumer validates its annotations once and shares a versioned `SemanticIrV1` model with targets. Plain GraphQL lowering and its IR and registry hash keep their existing format (#987).

- The experimental Rust API `wesley_bin::lower_toml_schema_sdl` lowers one named object or input object to an in-memory TOML contract. It rejects unsupported shapes and reports both declarations on wire-name collisions. Profiles can inspect source positions and string literals with `wesley_core::ProfileSource` without changing the L1 wire format or registry hash (#1185).

- `wesley emit toml` writes a [closed JSON Schema and a commented TOML starter](docs/toml-bundles.md) to a new directory. The starter includes declared scalar descriptions for single values and lists. Schema and profile failures report `compiler.invalid`. The experimental Rust API `wesley_bin::emit_toml` returns both products in memory. Contributors can check the starter and locate syntax errors with `cargo xtask toml-check` and reproduce both tracked files on Unix with `cargo xtask generation-verify` (#1186).

- On Unix, `cargo xtask generation-ownership` [compares recorded, on-disk and regenerated outputs](docs/generation-inputs.md#compare-ownership) without publishing, adopting or removing files. It rejects prior vectors that use a document as a directory before inspecting the output directory (#1176).

- On Unix, contributors can [verify native generation](docs/generation-verification.md) with `cargo xtask generation-verify`. Both modes report files outside the trusted recipe and reject malformed version pins as usage errors. The consistency check runs without a compiler. Two independent regenerations also detect an edit to both an output and its recorded digest (#1179).

### Changed

- Noted `cargo uninstall wesley-cli` when installing `wesley-bin` in `README.md` and `crates/wesley-bin/README.md` (#1239).

- Slimmed Git hooks to fast local sanity and parallelized `rust-native.yml` CI: `.githooks/pre-commit` now runs `check-forbidden-literals.mjs --staged` on every commit, `scripts/pre-push-sanity.mjs` runs only `cargo fmt --check` and `cargo check --workspace --all-targets` for Rust/manifest changes, `scripts/preflight.mjs` lints tracked Markdown files only (`git ls-files`), and `repo-bats` and `rust-release-tests` run as parallel CI jobs alongside `rust-product-preflight` (#1238).

- `wesley schema diff --profile` takes a value only when the next word does not start with `--`. `schema diff --profile --human json-wire` now reads `--human` as the flag it is, so output mode changes for that invocation. The other value-taking options are unchanged.
- Renamed the `wesley-cli` workspace crate to `wesley-bin` (`crates/wesley-bin/`) while keeping the `wesley` executable name (#1089).
- The README and the `wesley-bin` README now say that `wesley-bin` is the compiler and that the `wesley-cli` crate name will move, with the extension's first crates.io release, to the separate [Wesley CLI](https://github.com/flyingrobots/wesley-cli) extension (#1108).

- Maintained documentation was checked for the renamed repositories and the Ambyte language; every remaining old name is in a released changelog section or the generated `site/jim-web.js` bundle, so none changed; #1023 tracks the bundle (#1021).

- The playground and its database tests use PGlite 0.6.1.

- Workspace Clippy and the Wasm browser bridge deny `clippy::integer_division` (#837).

- Workspace Clippy and the Wasm browser bridge deny `clippy::string_slice` (#837).

- Workspace Clippy and the Wasm browser bridge deny `clippy::needless_collect` (#837).

- Workspace Clippy and the Wasm browser bridge deny `clippy::exit` (#837).

- Workspace Clippy and the Wasm browser bridge deny `clippy::wildcard_imports` (#837).

- The workspace and the Wasm browser bridge deny the Rust 2024 compatibility lint group (#837).

- The browser compiler returns L1 IR JSON and its registry hash. The separate browser emitters generate Rust and TypeScript models from that IR (#882).

- The playground generates Rust and TypeScript workbench files and terminal output with the external browser emitters. Their printers control spacing and indentation (#882).

- Workspace Clippy requires explicit clones in Rust code, including the Wasm browser bridge (#837).

- The Pages build packages the pinned external Rust and TypeScript browser emitters and verifies that each can generate a model from the browser compiler’s IR (#882).

- The Wasm browser bridge uses the workspace’s general Rust and Clippy rules, with unsafe code confined to the linear-memory ABI. Pages CI lints the wasm32 build and checks its buffer lifecycle and invalid UTF-8 diagnostics.

- Packages that inherit workspace lints now check cast families, unreachable code macros, documented exceptions, and public errors and panics. Rust also checks public documentation and visibility across their targets (#837).

- Workspace Clippy checks the five-argument function limit in Rust product and test targets (#837).

- Repository hygiene now checks local Markdown heading and explicit-anchor links, including repository-root paths. YAML metadata does not contribute headings.

### Fixed

- `wesley-core`: normalized SDL now round-trips descriptions on types, fields, arguments, and directive definitions using `normalized_schema_definition::render_description`, preserves nested enum token spelling inside input-object directive arguments (including single-object coercion for list-typed input arguments), and guards non-token strings from emitting invalid enum syntax (#1133). Schemas whose descriptions contain trailing quotes/backslashes, indented later lines, blank edge lines, carriage returns, or `"""` — as well as schemas with nested enum values in directive applications or defaults (field-argument, input-field, or directive-definition defaults), even without descriptions — will produce new normalized-SDL digests.

- `wesley-core`: schema lowering and root resolution (`lower_schema_sdl`, `list_schema_operations_sdl`, `normalize_schema_sdl`, `compile_operation_artifact`, `resolve_operation_selections_with_schema_input`, and the CLI commands that call them) now reject a document with more than one `schema` definition and a `schema` definition that lists no root operation type (such as brace-less `schema @directive`, including when an `extend schema { ... }` also appears in the document) with a `WesleyError::LoweringError` in the `schema` area, sharing one check in `schema_roots.rs` instead of enforcing it only in `normalize_schema_sdl`. Valid GraphQL is unaffected; to attach directives to an implicit-root schema, write `extend schema @directive` (#1128).

- `wesley-core`: `OperationArgument` JSON deserialization now preserves explicit `"defaultValue": null` as `Some(Value::Null)` instead of folding it into `None`, matching `Field` and `FieldArgument` in `wesley-ir` so JSON round-trips of `SchemaOperation` (`wesley schema operations --json`) and `ExtensionGenerationInputV1` distinguish a `null` default from no default (#1144).

- `xtask`: hardened development-history instrumentation and Windows compilation: gated Unix-only dev-history adapters cleanly so `x86_64-pc-windows-msvc` builds and passes `clippy --all-targets -- -D warnings` with zero warnings, moved `parley-vous` to `[target.'cfg(unix)'.dependencies]`, rejected path-traversal run specs in `history open` with usage exit `2`, skipped working-tree fingerprinting on `history query|open` and `WESLEY_DEV_HISTORY=off`, replaced panicking `eprintln!` in fail-open warning paths with ignored `writeln!`, preserved literal Unix backslashes in storage paths and raw Unix bytes in symlink target hashes, updated pre-launch interruption remedy copy, and promoted permanent integration tests for sidecar tamper (`digest_mismatch`), missing sidecar (`missing`), and traversal refusal (#1166).

- `wesley-cli-canon`: `decode_strict_json` now decodes `serde_json`'s internal arbitrary-precision number token in `StrictVisitor::visit_map` so fractional, negative-zero, and out-of-range numbers still fail with `CanonError::InvalidNumber` when another crate enables `serde_json/arbitrary_precision` (#1163).

- **Breaking: registry hashes change for schemas with integer-form `Float` defaults (#1031).** GraphQL SDL lowering in `wesley-core` now coerces a default value by its declared type, for directive arguments, field arguments and input-object fields, and parses `Float` defaults through `bunny-num` (`bunny.binary64.finite/v1` under `ConversionPolicy::ExactIntegralOtherwiseRound`). A default declared `Float` (or `[Float]`) now lowers to one finite binary64 JSON number whatever its spelling, so `1`, `1.0` and `1e0` give identical canonical bytes (`1.0`) and the same registry hash. Previously an integer-form literal such as `1` lowered to the integer `1`, or, outside `i64`, to a string or a `u64`.
  - Affected schemas: any schema with a `Float` default written in integer form (for example `x: Float = 1`). Their lowered IR and registry hash change. Schemas whose `Float` defaults are all written in decimal or exponent form, and schemas with no `Float` defaults, are unchanged unless they hit the new rejections below.
  - New rejections: any mathematically integral `Float` literal that is not exactly representable as a finite binary64 (for example `9007199254740993`, `9007199254740993.0`, `9007199254740993e0`, `1e23`, `1e300`, `1.7976931348623157e308`) is refused with a lowering error instead of being rounded, as are values that overflow to infinity (`1e400`) or nonzero values that underflow to zero (`2e-324`, `1e-400`). Exactly representable integers beyond `i64`, such as `18446744073709551616` and `1e22`, are accepted. Non-integral fractions (`0.1`, `5e-324`, `3e-324`) round to the nearest finite binary64 (ties-to-even). The error names the position (field argument, input field or directive argument).
  - Signed zero is preserved: `-0`, `-0.0` and `-0e5` declared `Float` lower to `-0.0`, and `0` lowers to `0.0`, so they have different hashes.
  - Normalized SDL formats finite `Float` values using `bunny-num`'s policy-aware canonical text so exact integral values such as `2^64` round-trip through `normalize_schema_sdl` and `lower_schema_sdl` without losing exactness.
  - `Int` and custom scalar defaults are unchanged. The `Int` 32-bit range check still applies to directive-definition defaults and to directive-usage arguments, as before. It does not apply to field-argument or input-field defaults, as before.
  - Regenerate stored hashes with `wesley schema hash --schema <path> [--json]` (or `wesley schema hash [--config <path>]`), regenerate stored lowered IR with `wesley schema lower --schema <path> --json`, and recompute any stored `wesley normalize-sdl --schema <path> --hash` value, since the normalized SDL text changes from `= 1` to `= 1.0`.
  - Out of scope, tracked in flyingrobots/wesley#1119: `Float` values inside object literals and directive applications.
- `wesley schema diff --check-version` now judges a kind change (an object that becomes an interface or an input) and the deletion of a versioned root type as breaking, requiring `major`. Previously both passed with "required: none" (#1111).
- Under the `graphql` profile, a change that only edits field descriptions requires `patch`, as it already did under `json-wire` (#1111).
- Under `--check-version`, the printed diff leaves out the version argument, so a version bump no longer prints as breaking or fails `--exit-code` on a passing release (#1111).
- Other arguments of the version directive now take part in the version check, so changing a wire name requires a bump (#1111).
- `--profile` no longer consumes a following flag as its value, so `schema diff --profile --human json-wire` again exits 0 when nothing changed (#1111).
- `schemas/wesley-target-descriptor-v1.schema.json` aligns `capabilities.requiresNetwork` and `capabilities.requiresAmbientFilesystem` with `wesley target verify` by making both optional with `"default": false` while preserving `"const": false` and explicit refusal when set to `true` (#1052). The schema's `$id` is unchanged, so a validator holding an older copy still rejects a descriptor that omits either flag; writing both as `false` is valid under every copy. The `default` keyword is an annotation; read a missing flag as `false`, as `target verify` does. Ajv 8.20.0 leaves a missing flag out by default and, with `useDefaults: true`, adds each missing flag as `false`; the descriptor is valid either way.
- `wesley-core` (`list_schema_operations_sdl`, `compile_operation_artifact`, and `resolve_operation_selections_with_schema_input`) honors omitted operation kinds in explicit `schema { ... }` definitions instead of falling back to implicit `Query`/`Mutation`/`Subscription` names. Implicit defaults apply only when no `schema` definition is present, and only to object types of those names that the document defines or extends. A query, mutation or subscription against a schema without a root of that kind now fails with `Schema does not define a <kind> root operation type`; this includes a shorthand `{ ... }` query against a `schema` definition that binds no `query` root, even when a `type Query` exists. `extend schema { ... }` bindings fill an omitted slot without populating other omitted slots. On an implicit-root schema they add roots; a binding for a kind that already has a root replaces it, and flyingrobots/wesley#1115 will make this an error. The output of `wesley schema operations` and `wesley emit` changes the same way for these schemas (#1040).
- **Normalized SDL digests change for some schemas.** `normalize_schema_sdl` in `wesley-core` and `wesley normalize-sdl` now keep the schema's own definition: its operation root bindings (`query`, `mutation`, `subscription`) from `schema` and `extend schema`, its schema-level directives, and its description. All three were dropped before, so schemas that differed only there normalized to the same text. James Ross decided this as option A in flyingrobots/wesley#1110, for `0.4.0-alpha.3`: canonicalization must never erase a semantic distinction, and correctness outranks digest stability (#1035).
  - **Changed digests:** `wesley normalize-sdl --hash`, and `compute_content_hash` over normalized text, give a new value for a schema whose effective roots differ from the implicit defaults (a root bound to a type of another name, a kind left out of the `schema` definition beside an object type named `Query`, `Mutation` or `Subscription`, or a root added by `extend schema`), and for a schema with a schema-level directive or a schema description. Re-pin any stored digest of such a schema. In this repository that is `test/fixtures/cli-canon/qw.graphql` and four files under `test/fixtures/composition/` (`collision`, `core`, `core-dup` and `core-ext`), all through schema-level directives or a description, none through a root binding; nothing pinned their digests. The other two files in that directory, `game` and `protocol`, do not lower on their own (`duplicate non-repeatable directive '@wes_import'`), before or after.
  - **Unchanged digests:** a schema with implicit roots, or with explicit bindings that equal the implicit defaults (such as `schema { query: Query }` beside a lone `type Query`), and no schema-level directive or description, normalizes to the same bytes as before. `wesley schema hash` and `compute_registry_hash` do not change for any schema, because the L1 IR does not record root bindings; flyingrobots/wesley#1121 tracks that.
  - **Normal form:** roots that equal the implicit defaults are not written, unless the schema has a description. Any other set of roots, or any description, gives one `schema` definition that lists every root in the order `query`, `mutation`, `subscription`, with the description and the directives on it. Directives on an implicit-root schema with no description are one `extend schema @...` line. Directives are ordered as on types: by name, repeats in source order.
  - **The schema description reads back unchanged:** it is written as a block string (`"""..."""`) when a block string holds the value as written, and otherwise as a quoted string with escapes on one line. The quoted form is used for a value that ends in a quote or a backslash, has a blank first or last line, has later lines that are all indented, holds a carriage return or a control character other than a tab or line feed, or contains `"""`.
  - **Schema-level directive arguments keep their literal kind:** they are written from the literals in the source, not from the IR's JSON values. An enum name stays a bare name and a string stays a string, wherever it appears: at a custom scalar, inside an input object, as a single value given for a list, or on an undeclared `wes_` directive. An integer too wide for 64 bits keeps its digits. A value is written as given, so `PAID` and `[PAID]` for a list argument are two spellings with two digests. Number spelling in the new `schema` output follows the existing rule for numbers in normalized SDL and is not changed by this pull request (`1e2` becomes `100.0`, `-0` becomes `0`, and two float literals that round to one binary64 value share a normal form); flyingrobots/wesley#1137 tracks that rule.
  - **Below the schema level nothing changed:** descriptions and directive arguments on types, fields and arguments keep their earlier spelling, which does not read back for the same description values and writes enum names as strings where no enum type is declared for the position. flyingrobots/wesley#1133 tracks that, because fixing it changes more digests.
  - **Breaking, new refusals:** `normalize_schema_sdl` and `wesley normalize-sdl` fail with a lowering error in the `schema` area for a document with more than one `schema` definition, or with a `schema` definition and no root binding anywhere in the document (the brace-less `schema @directive`, which the parser admits, with no `extend schema` binding). Both normalized before; the second came back with roots it did not have. To put a directive on a schema and keep its implicit roots, write `extend schema @directive`. (#1128 later extended this refusal to `schema lower`, `schema hash`, `schema operations`, and `emit` as well — see the `### Fixed` entry above.) `normalize_schema_sdl` and `wesley normalize-sdl` also fail, with a lowering error in the `directive` area, for a schema-level directive that repeats an argument name (`@wes_cfg(mode: A, mode: B)`), that repeats a field name inside an object argument (`@wes_cfg(limits: { max: A, max: B })`), or whose argument nests lists and objects more than 64 levels deep. GraphQL forbids both repeats. Lowering already refuses a repeated argument name on a declared directive and a repeated field of a declared input object; it keeps the last value on an undeclared `wes_` directive, and inside an object literal given to a custom scalar argument, and the other commands still do (flyingrobots/wesley#1138). The 64-level bound is the normalizer's; lowering, which runs first, has no depth bound of its own beyond the parser's (flyingrobots/wesley#1140).
  - **Open questions for the owner:** the order of differently named directives at one site, and of one directive repeated across `schema` and `extend schema`, is tracked in flyingrobots/wesley#1129. The L1 IR and the registry hash still hold an enum name, a string and a wide integer of one spelling as one value, and float literals as binary64, tracked in flyingrobots/wesley#1134; so two schemas can now differ in normalized SDL and share a registry hash.
- GraphQL SDL lowering in `wesley-core` rejects repeated field definitions across base types and extensions for `Object`, `Interface`, and `InputObject` types with a `WesleyError::LoweringError` naming the owning type and field (#1051).
- `wesley-cli-canon`: the integration tests and the documentation example compile from the packaged crate. The `qw` digest fixture moved from `test/fixtures/cli-canon/` to `crates/wesley-cli-canon/tests/fixtures/`, and the test that reads `schemas/wesley-cli-canon-v1.schema.json` is in a file excluded from the package (#1120).

- `wesley --human doctor` honors `--json` over `--format text` regardless of argument order while still validating `--format` values (#1054).
- `wesley-emit-codec` plans non-null operation arguments with GraphQL defaults as `CodecOp::Option` so Rust and TypeScript LE-binary request codecs encode omitted and explicitly supplied values identically while keeping required arguments without defaults unchanged (#985).

- `normalize_schema_sdl` in `wesley-core` and `wesley normalize-sdl` preserve custom directive declarations (including descriptions, sorted arguments and defaults, `repeatable`, and sorted locations) in normalized SDL output (#1030).

- `wesley-cli` rejects repeated `--schema` / `-s` flags with a usage error and exit status 2 instead of silently dropping earlier schema paths (#846).

- GraphQL SDL lowering in `wesley-core` rejects duplicate plain type definitions with a lowering error naming the type while keeping `extend type` working (#845).

- The embedded Jim browser editor sizes its grid in CSS pixels on HiDPI displays, fills its stretched workbench panel frame, and opens the initial `schema.graphql` buffer on startup (#971).

- The IR fixture-generator tests use the built Wesley CLI to verify the checked-in L1 JSON and hash and exercise mixed valid and invalid schemas (#916).

- Importing the static test server no longer starts a listener, including imports from a similarly named script, evaluated code, or standard input (#1008).

- The static test server reports its bound port when the operating system chooses one. Its Bats suites use per-test directories and wait for their own server (#916).

- The macOS CLI replacement test compares numeric ACL identities and includes both file listings and the replacement result if an ACL changes (#980).

- The Pages browser smoke allows up to 30 seconds for Chrome’s first DevTools command and reports early browser exit or pipe failures as they occur (#1001).

- The playground labels missing scalar values as SQL NULL and distinguishes them from literal text in the query table (#993).

- The playground preserves SQL NULL, literal `NULL` text, and nested dimensions in database query arrays (#966).

- The Jim browser editor draws packed glyphs in little-endian order and stays open after quit commands. The Chrome smoke test retries temporary profile cleanup when a browser process is still writing files.

- The four built-in `emit` commands reject a metadata destination that would overwrite the generated artifact (#969).

- The browser playground applies foreign keys after creating their tables, resets PGLite from the current schema, and preserves list shape in SQL and Zod previews. Resetting replaces the browser database and discards its rows. Compiler errors can be retried, and keyboard focus can move through the workspace tabs and both schema editors (#968).

### Security

- `xtask` and `.github/workflows/release-crates.yml`: `publish-crates` and `verify-published-crates` now fail closed unless an already-indexed crates.io version is unyanked, owned by an authorized Wesley crates.io owner (`flyingrobots`), and its sparse-index SHA-256 matches the locally packaged `.crate` archive for the release tag; `RELEASE.md` now requires reserving unclaimed crate namespaces (`wesley-bin`, `wesley-cli-canon`) before tagging their first release (#1158).

## [0.4.0-alpha.2] - 2026-12-03

This is the first prerelease in the 0.4 line. It follows the published 0.3.0-alpha.4. The attempted 0.3.0-alpha.5 release stopped before tagging or publication because the changes below break compatibility.

When upgrading, declare custom directives outside the reserved Wesley namespace and check their arguments, allowed locations and repeatability. Replace legacy database aliases with the spelling your database target expects. Migrate Weslaw logic and footprint interpretation to the consuming application or target. Regenerate stored operation artifacts and their digests. Rust callers constructing IR literals must initialize the new directive fields, and external readers must support IR 1.1.0 to consume enum-value directive applications.

For scripts that consumed the entire stdout as one JSON value, read the matching result record from a complete, successful JSON Lines run. To inspect the unwrapped IR directly, run `wesley schema lower --schema shop.graphql --json --human`. Diagnostics stay on stderr.

After publication, install this prerelease with `cargo install --locked wesley-cli --version 0.4.0-alpha.2`. Downstream Cargo projects using several Wesley crates should update their pins together.

### Added

- The Wesley site includes an experimental browser playground that uses WebAssembly to lower SDL and generate Rust and TypeScript. It includes a PostgreSQL preview and an in-browser PGLite database (#963). The browser editor stores schema edits locally and displays generated artifacts as read-only files (#965).

- The documentation gate resolves local README links against the files Cargo would package for each published crate. Core tests replay checked-in parser examples and generated lowering and hashing cases. CLI and release tests allocate owned scratch directories (#916).

- The README demonstrates schema lowering and links to the independent Rust and TypeScript targets. The documentation index includes a compiler contract and its test evidence. Historical machine journals remain available through Git history.

- Lowered enum definitions and extensions retain directive applications on their members in IR `1.1.0`. The data contributes to the registry hash and appears in normalized SDL and schema diffs. The enum-value change leaves IR bytes and registry hashes unchanged for schemas without enum-value applications. The directive-definition change below can still change those bytes and hashes. Rust code that constructs a `WesleyIR` literal must initialize the new `enum_value_directives` field (#854).

- External Rust targets can use the standalone `wesley-ir` crate to read the versioned L1 IR without depending on the compiler. The old `wesley-core` imports still work. CI validates lowered SDL against the IR JSON Schema and catches undeclared fields in Wesley's output. Rust targets retain explicit null defaults and can read older metadata that omits a unit's package (#881).

- The README links [wesley-brainfuck](https://github.com/flyingrobots/wesley-brainfuck), a worked example of a generator built outside this repository on `wesley-core`'s public extension-generation API. It began as #741 and moved to its own repository instead of landing here as a Cargo example.
- The L1 IR records the directive definitions a schema declares, as an optional `directiveDefinitions` member of `WesleyIR` (`directive_definitions` in Rust): each definition's canonical name, description, arguments with their types and defaults, sorted locations, and whether it is repeatable, sorted by name. A consumer can now check directive usages from the IR without parsing the SDL a second time (#772). The member is absent when a schema declares no directives, so such a schema's IR and registry hash are unchanged; the committed L1 fixtures still match. A schema that declares directives now hashes differently, because its definitions are part of the IR. `schemas/ir.schema.json` describes the new member. `DirectiveDefinition` and `DirectiveLocation` are new public types in `wesley-core`.

### Changed

- The directive-definition integration tests now report hashing, serialization, and fixture discovery errors before comparing successful outputs (#916).

- The normalized SDL CLI tests now verify the digest against the reviewed text and require the exact hash output line, including its trailing newline (#916).

- The advisory IR benchmark now rejects iteration or warmup counts greater than 1,000 per fixture before it builds the CLI.

- The CLI reference explains how to read human help alongside the default JSON Lines protocol. The CI guide lists the Git identity and Rust file-size checks run by local preflight.

- The core API reference documents when public operations return errors. Core Clippy checks now require an Errors section on public functions returning `Result`.

- The xtask dispatcher now meets the 500-line source limit. Repository checks, crate publication, and the release guards retain their existing command names.

- The IR benchmark creates its own temporary directory for each run, preserving existing directories and reports saved with `--output`.

- The CLI command, schema diagnostic and Windows artifact tests now keep receipts in their temporary fixtures, including when a local receipt directory is unavailable (#916).

- Native preflight now runs `cargo xtask rust-file-limits`. It rejects forbidden filenames and Rust files over 500 counted lines (750 for integration tests). Each existing oversized file has its own allowance, which must shrink with the file and retire when the file meets its limit.

- The native CLI now replaces each generated file and metadata sidecar after its write succeeds. An interrupted write preserves the previous artifact. A symbolic link to a regular file stays in place and its target receives the new content. Other hard links to the previous file retain its previous content. A dangling output link is rejected. Each file is committed separately. Changes made concurrently to an existing destination’s identity or metadata are outside this guarantee.

- Replacement retains the owner, group and access permissions on supported files. Linux and macOS copy supported access ACLs. Replacement refuses files with user extended attributes or a macOS resource fork, keeping both the existing contents and the extra data. A mismatch in other checked access restrictions fails before publication. Windows copies the existing NTFS streams to staging and renames the completed file when the security descriptors agree. This requires read access and temporary space for the existing file and its streams. Encrypted files are refused. Other platforms can create new artifacts but refuse to replace an existing one.

- Cargo packages that inherit workspace lints forbid unsafe Rust in their package targets, including examples and integration tests.

- **Breaking CLI output:** all native commands, including help, now emit Parley-vous v0.3 JSON Lines by default. Request prose with `--human`. External targets should [extract the IR from a complete successful run](crates/wesley-bin/README.md#raw-ir-for-external-targets) before passing it to their generators (#914).

- Rust formatting now explicitly selects the 2024 edition and style, a 100-column width and Unix line endings.

- The schema draft-boundary check now fails if it finds no schema documents or no cross-file references, and reports both counts on success (#916).

- All workspace members now deny `as` conversions, debug and unfinished-code macros, forgotten values with destructors, and undocumented unsafe blocks in Clippy. Cargo also rejects unexpected conditional compilation settings and discarded must-use results.

- Native preflight lints all targets of `wesley-core` with default features disabled as well as the default workspace build.

- Cargo declares Rust 1.88 as the workspace minimum for the locked dependencies. The standalone IR library retains its Rust 1.85 minimum. CI exercises both compilers.

- All workspace crates now use the Rust 2024 edition. Contributor builds use the toolchain pinned in `rust-toolchain.toml`.

- Replaced downstream application examples with catalog fixtures for compiler, CLI and emitter tests. Removed tracked generated proofs.

- Retired the private `holmes` and `moriarty` commands and their workflow fixtures. The contributor container now installs the Rust toolchain.

- Consolidated Rust, Bats, Node and hygiene validation. Releases require both main-push validation workflows at the tagged commit.

- **Breaking:** `lower_schema_sdl`, and everything built on it (`normalize_schema_sdl`, `diff_schema_sdl`, `wesley schema lower`, `schema hash`, and the `emit` commands), now rejects a usage of a declared or built-in directive that its definition does not allow, where it used to lower it unchanged (#772): a usage at a location the definition does not list, an argument the definition does not declare or supplies twice, a missing required argument, an argument literal that does not fit the declared type (scalar kind, 32-bit `Int` range, enum value, list item, non-null, input object fields), and a non-repeatable directive used twice on one enum value. The GraphQL built-ins `@deprecated`, `@specifiedBy`, `@oneOf`, `@skip`, and `@include` are held to their specified locations and arguments. Directive definitions are checked too: two definitions with the same canonical name, a repeated argument or location, an argument whose type is unknown or not an input type, and a default that does not fit its type are rejected. Each refusal is a `LoweringError` in the `directive` area naming the directive, the location, and the schema coordinate, for example `directive '@retry' is not allowed at OBJECT 'A'; declared locations: FIELD_DEFINITION`. An undeclared directive is now rejected as unknown, with a refusal that names the directive and its location and says to declare it, unless it is a GraphQL built-in or in Wesley's reserved `wes_` or `wesley_` namespace, which directive packs such as wesley-postgres's define outside the schema; those still pass through unchecked.
- **Breaking:** `WesleyIR` has a new public field, `directive_definitions`, so Rust code that builds a `WesleyIR` with a struct literal must set it.

- `xtask` now depends on `toml` 1.2 (was 0.8).
- `wesley-core` now depends on `sha2` 0.11 (was 0.10). Digests are hex-encoded through `hex::encode`, since `sha2` 0.11 outputs no longer implement `LowerHex`. Hashes are byte-for-byte unchanged; the generated-artifact digest tests still pass against the committed fixtures.

### Removed

- Retired the Holmes dashboard page, its repository settings, and the two composite actions used by the former reporting workflow. Existing v1 project manifests still accept dashboard settings.

- **Breaking:** the core no longer knows any database directives. `@wes_table`, `@wes_pk`, `@wes_fk`, `@wes_unique`, `@wes_index`, `@wes_tenant`, `@wes_default`, and `@wes_rls` belong to wesley-postgres. Lowering used to fold their aliases into one canonical name (`@table`, `@wesley_table`, and `@wes_table` all became `wes_table`; `@primaryKey` became `wes_pk`, `@foreignKey` became `wes_fk`), treat them as never repeatable, and reject an alias used beside its canonical spelling. Now every directive is recorded under the name it was written with, and follows its own definition on repetition. A schema that writes `@wes_*` spellings lowers to the same IR and hash as before. A schema that wrote `@wesley_*` spellings hashes differently, and one that used bare aliases such as `@table` or `@pk` without declaring them is rejected as unknown: write `@wes_table`, or declare the directive. Their 26 definitions (the eight in three spellings, plus `@primaryKey` and `@foreignKey`) left `schemas/directives.graphql`, with the `legacy-alias-schema` and `duplicate-directive-alias` fixtures that tested the folding.
- Weslaw, Wesley's semantic-law layer, is gone. Wesley is a structural compiler: GraphQL SDL defines shape, and application semantics belong to Edict and to each runtime. Removed: the `weslaw/v1` authoring format, the Law IR and its hash, contract-bundle manifests, the semantic law diff, `@wes_channel` lowering, and every law API in `wesley-core`; the `wesley law` commands (`validate`, `lint`, `diff`, `explain`, `rebind`, `capabilities`, `coverage`), `wesley init-law`, and `--law` on every `emit` command, which now fail as an unknown command or option; `emit_rust_with_operations_and_law` and `emit_rust_with_operations_and_hashes` in `wesley-emit-rust`, so generated Rust no longer carries `WESLAW_HASH` or law-backed validators; and the `weslaw-v1`, `wesley-law-ir-v1`, `wesley-law-diff-v1`, and `wesley-contract-bundle-manifest-v1` JSON Schemas with their fixtures.
- The `wesley-holmes` and `wesley-holmes-domain` crates, which only checked law evidence, and `cargo xtask holmes-domain-check`. Neither crate was published. The private Node package `@wesley/holmes` and its commands were also retired from this repository.
- Operation artifacts no longer carry `operation.lawClaims`, and `LawClaimTemplate`, `EvidenceKind`, `LawWitness`, `LawVerdict`, and `ReplayHint` are gone from `wesley-core`. The law claims were part of the canonical requirements bytes, so **every operation's `requirementsDigest` and `artifactHash` change**. A consumer that stores or compares them, such as Echo, must regenerate what it holds.
- **Breaking:** the core no longer interprets `@wes_footprint`, which is Echo vocabulary, not Wesley's (#891). Operation artifacts lose `operation.declaredFootprint`, and `Footprint` is gone from `wesley-core`. `requirements.requiredPermissions` and `requirements.forbiddenResources`, which were derived from the directive's `reads`, `writes` and `forbids`, are now always empty. An operation that writes `@wes_footprint` keeps it as an ordinary directive record under that name, and the refusals that came with the interpretation are gone: a footprint without `reads` or `writes`, an argument that is not a list of strings, a repeated label, one off the selected root field, or two on one operation now lower. `declaredFootprint` was part of the canonical requirements bytes, so **every operation's `requirementsDigest` and `artifactHash` change again**. With nothing derived, the requirements body is the same for every operation, so every operation now has the same `requirementsDigest`. A consumer that read the derived fields, such as Echo's generator, reads the directive record instead, or takes footprints from where they are declared.
- The extension-generation input loses its optional `law` member, and `ExtensionGenerationInputV1::new` its Law IR parameter. An input with a `law` member is rejected. An input without one encodes to the same bytes and digest as before.

The removal of Weslaw alone did not change ordinary schema hashes or emission without a law input. Other changes in this release affect directive validation, the IR, and hashes for affected schemas as described above.

### Fixed

- SDL parse errors with coordinates display as `line:column: message`. The CLI adds filenames for `normalize-sdl`, schema lower/hash/operations/diff, emit commands and operation selections. Historical schema diffs identify the Git blob as `revision:repository-relative-path`. For operation selections, an undefined declared root or traversed field return type points to the schema. Unknown operation fields and fragments point to the operation. The Rust resolver keeps its signature. For an undefined declared root the returned lowering error now has area `schema` and names the missing root. Serialized error fields are unchanged.
- `pnpm clean` no longer deletes an authored `.wesley/config.json`. It removed `.wesley/` wholesale, although `wesley` discovers a project manifest there, so an untracked or ignored manifest was lost. It now empties `.wesley/` and keeps `config.json`, and removes the directory only when there is no manifest. If `.wesley/` or its `config.json` is a symbolic link, clean refuses that directory and exits non-zero rather than follow the link. `wesley config --help` now lists `.wesley/config.json` among the discovered manifests, and says manifest paths resolve from the manifest's directory.
- `cargo xtask release-autotag-plan` reads the package version from the whole `crates/wesley-core/Cargo.toml` after the move from `toml` 0.8 to 1.2. `toml` 0.9.0 changed `impl FromStr for Value` to parse a single TOML value instead of a document, and the upgrade crosses that change, so the autotag job would have failed on every merge to `main` with "unexpected content, expected nothing", and no test exercised that path. Manifest parsing now goes through `toml::from_str`, and new unit tests cover the version lookup.

### Security

- Pull requests and pushes to `main` now check workspace dependency advisories, licenses, bans and sources against the lockfile. The release lockfile replaces yanked `pin-project-lite` 0.2.17 with 0.2.19 (#935).

- `wesley-core`'s optional `resilience` feature now requires `ninelives` 0.2.1 or later (was any 0.2). ninelives 0.2.1 moves Tokio from 1.48 to 1.54.1, fixing RUSTSEC-2026-0386 (`AsyncFd` constructors violate I/O safety). Bumping only the lockfile would not have reached downstream projects that already lock ninelives 0.2.0, because a library's lockfile does not constrain its consumers. ninelives 0.2.1 needs Rust 1.88, and `resilience` is a default feature, so a default build of `wesley-core` now needs Rust 1.88. Consumers that set `default-features = false` and leave `resilience` off are unaffected.

## [0.3.0-alpha.4] - 2026-11-18

This release drops `wesley-core`'s unused `chrono` dependency (RUSTSEC-2026-0543). The compiler is otherwise unchanged from `0.3.0-alpha.2`: the IR, the registry hash and the emitted code are identical.

### Added

- `actionlint` runs over every workflow in `pnpm run legacy-preflight`, and so on every pull request through `preflight.yml`, which installs a pinned version. It was configured for pre-commit, which the installed hooks never ran, so nothing linted the workflows. In CI a missing `actionlint` is a failure; locally it is a warning that says the workflows were not linted. Its `shellcheck` and `pyflakes` integrations are off, so the verdict does not depend on what else a machine has installed.
- The Holmes domain's no-I/O rule is held by the compiler. The domain moved to its own crate, `wesley-holmes-domain`, which is `no_std`: `std::fs`, `std::net`, `std::process`, `std::env` and the clocks are not in scope for it. `cargo xtask holmes-domain-check`, part of preflight, also builds it for a bare-metal target, where an `extern crate std` fails to compile. That stops accidental erosion; a `cfg`-gated opt-in or a new I/O dependency is still a review matter. `wesley_holmes::domain` is unchanged for callers. This replaces the test that searched the domain's source for forbidden names, removed in 0.3.0-alpha.3.

### Changed

- `pnpm run legacy-preflight` runs markdownlint over every tracked Markdown file but two: the vendored bats plugins' README and a golden file a CLI test compares byte for byte. Nothing ran it before, and `markdownlint-cli2` is now a locked dev dependency, not whatever a machine has. This file's 22 errors were all in the two oldest releases, whose notes are left as written: two rules are switched off from `[0.1.0]` to the end, and every newer section is linted in full. The blade fixture's READMEs now say that the commands they show belong to the retired Node CLI.

### Fixed

- `cargo clippy -D warnings` passes on Rust 1.99. Its new `double_must_use` lint fired on the `#[async_trait]` expansion of `LoweringPort::lower_sdl`, which failed the Rust product preflight on every pull request.
- `wesley schema --help` now documents `--config`. `schema lower`, `schema hash`, and `schema operations` have always taken the schema from a project manifest when `--schema` is omitted, and the help said neither that nor how to name the manifest. It also lists `--format`, `--breaking-only`, and `--exit-code` under Options, and `wesley operation --help` lists `--json`; each appeared only in a usage line. A CLI test now requires every help page to describe every option its usage lines offer.
- `pnpm run legacy-preflight` runs Prettier over every tracked file. Nothing ran it, and ESLint does not judge formatting here, so 17 files failed unnoticed, and 15 more under the git-ignored `out/` were invisible to it. The file list comes from Git, so `.gitignore` cannot hide a tracked file. Two files are now formatted. The rest are in `.prettierignore`, each group with its reason: canonical one-line JSON that a bats test asserts byte for byte, generation schemas and fixtures kept in that form by convention, goldens a test compares with the CLI's output, generated proof artifacts, and the vendored bats plugins.

### Removed

- `wesley-core` no longer depends on `chrono`. No source file used it, and it brought in RUSTSEC-2026-0543 (`chrono` is unmaintained). `cargo audit` and `cargo deny` report that advisory for every project that depends on `wesley-core`, and fail where unmaintained advisories are denied, as in Echo. The IR, the registry hash and the emitted code are unchanged.

## [0.3.0-alpha.3] - 2026-09-20

The compiler is unchanged in this release: no source file under any crate's `src/` differs from `0.3.0-alpha.2`, so the IR, the hashes, and the emitted code are identical. What changes is everything around it: the documentation, the tests, the release tooling, and the READMEs that ship inside the crates.

### Added

- Executable documentation. `test/docs-examples.bats` replays the sessions in the README and the getting-started guide against the real CLI and compares what it prints, and the files it writes, with what the page shows, and checks that `docs/cli.md` equals the binary's help for every command family. `scripts/generate-cli-reference.mjs` writes that page. The replay fails closed, and `test/docs-replay-refusals.bats` holds it to that with one broken page per rule. `cargo xtask docs-replay` runs the executable the build itself reports, so a moved target directory or a target triple cannot make it replay a stale binary; `cargo xtask bench-ir` does the same, and `cargo xtask built-cli` prints that path for shell callers. This replaces `scripts/check-doc-cli-commands.mjs`, which learned the CLI's commands by searching its source.

### Changed

- Replaced the documentation. 268 Markdown files under `docs/` are deleted, and 273 across the repository, including the design packets, release packets, audits, and the archive; Git is the archive. In their place: a rewritten README, getting-started guide, CLI reference generated from `wesley --help`, architecture, CI, RELEASE, CONTRIBUTING, SECURITY, SUPPORT, AGENTS, and crate READMEs, each claim taken from the code or from captured command output. The node retirement ledger moved to `xtask/node-retirement-ledger.json`, and `mkdocs.yml` is removed.
- Adopted two binding standards, each with a compliance ledger of inherited gaps and a ratchet: `docs/rust-standard.md`, Wesley's profile of the Keep Rust Engineering Standard, and `docs/testing-standard.md`, its profile of the portable Testing Standards. The pull request template now requires the kind of change and the sections the Rust standard asks for.
- Tests now assert runtime behavior only. 112 bats tests that searched documentation, workflow YAML, or source text for strings are removed, along with eight suites that contained nothing else; the 16 that execute code remain. One Node test that searched `scripts/pre-push-sanity.mjs` for two patterns is removed too; the test beside it already asserts that each check is an argv pair and not a shell string. `cargo xtask release-guard` no longer reads prose: the README version headline, teardown version, guide path, and cited-SHA checks are gone, as are the docs truth manifest and the "pnpm wesley" context check. The Markdown link check stays. Documentation is not a testable artifact. The Holmes architecture test, which searched the domain sources for forbidden imports, is removed for the same reason; #821 replaces it with a lint.
- CI now runs every `test/*.bats` suite on every change, discovered by glob. It listed seven of the sixteen behind a change filter that compared commits on a shallow checkout. That comparison failed silently, so in practice the suites did not run. Running them found a test that could never pass on a runner, because it read `GITHUB_SHA` without controlling it; it is fixed.

### Fixed

- ESLint was configured and nothing ran it: not CI, not a preflight, not a hook. `pnpm run legacy-preflight` now runs `eslint .`, so `preflight.yml` fails a pull request that has a lint error.
- `cargo xtask release-guard` now refuses a lightweight release tag. It only peeled the tag to a commit before, so a hand-pushed lightweight tag passed every tag check and could publish. `release-crates.yml` force-fetches the tag before each guard run. Today's full-depth checkout fetches tags intact, but a shallow checkout of a tag ref would leave a lightweight copy, and the guard would then refuse a legitimate release.
- The publish workflow's crates.io visibility check now asks the registry. It ran `cargo info crate@version` inside the checkout, where every published crate exists at that version, so it reported the workspace member and passed whether or not anything had been published. It now passes `--registry crates-io`.

## [0.3.0-alpha.2] - 2026-09-20

### Added

- Added `.github/workflows/release-autotag.yml`, following the Continuum release runbook. When a `release/vX.Y.Z` prep PR merges to `main`, it waits for the commit's other CI runs, runs `release-prep-guard`, runs the full `release-guard` against a local annotated `vX.Y.Z` tag, and pushes that tag together with a check that `main` has not moved past the release commit. The push is refused if `main` had already moved when it began; that narrows the race with a concurrent merge but does not close it. It never publishes and never moves a tag. The decision is `cargo xtask release-autotag-plan`, a pure function that requires the branch, the pull request title, and the primary version source to agree. A rerun skips only when the annotated tag is already on the release commit; an existing tag on another commit, or a lightweight tag, fails the run.
- Added a `workflow_dispatch` trigger to `release-crates.yml`, refused unless dispatched from a tag. A tag pushed with a workflow's `GITHUB_TOKEN` does not trigger on-push-tag workflows, so an autotagged release is published with `gh workflow run release-crates.yml --ref vX.Y.Z`.
- Added a default-on `resilience` feature to `wesley-core`. It carries the async `LoweringPort` and the ninelives-backed `ResilientLoweringPort`. A consumer that only lowers, hashes, or diffs SDL can now depend on `wesley-core` with `default-features = false` and omit the async runtime stack: across all targets, the crate's normal dependency tree drops from 111 crates to 64. Default-feature consumers see the same public API as before.
- Added `cargo xtask lean-core-check`, run by `cargo xtask preflight`. It tests `wesley-core` without default features and fails if that build's dependency tree names `async-trait`, `ninelives`, `tokio`, or `tower`.

### Changed

- Autotagged release tags are annotated and unsigned; their provenance is the autotag workflow run. Signed manual tagging remains the documented fallback for when autotag cannot run.
- Replaced the rule that every release is cut from a signed tag. Releases are cut from immutable annotated tags on synced `main`; `docs/BEARING.md`, the release policy, the release runbooks, the guide, and the README now say so. Because autotag creates the tag when the release PR merges, the release policy now requires the human sign-off to be complete before that merge.

### Removed

- Removed two unused `wesley-core` dependencies: `tower`, which no source file referenced, and the normal `tokio` dependency with every feature enabled, which only tests used and the existing dev-dependency already covers. The default dependency tree drops from 111 crates to 95 across all targets.

### Fixed

- Published crates now pin their sibling crates exactly (`version = "=X.Y.Z"`). The bare requirement used until now is a caret requirement, so an unlocked install of an older pre-release could resolve newer siblings once a later release of the same line was published. `cargo xtask release-prep-guard` refuses any other form. Releases already on crates.io keep their caret requirements; published crates are immutable.

## [0.3.0-alpha.1] - 2026-07-15

### Added

- Added a pure `wesley-core` extension-generation contract with canonical Shape/Law/operation inputs, digest-locked owner declarations and settings, generator/source/output provenance verification, and a deterministic non-authoritative review projection for external semantic generators.

- Added a Plain Wesley first-hour docs path with a beginner compiler tutorial, GraphQL-to-Wesley term map, contributor tutorial, and public-vocabulary rule for new docs terminology.
- Added an assurance capability matrix that separates shipped native CLI evidence commands, transitional JavaScript tooling, Rust foundation code, and concept-only assurance vocabulary.
- Added an external target protocol MVP specification for future descriptor-verified external-process target execution with host-enforced capability denial, bounded execution, deterministic command resolution, and staged artifact copy-out.
- Added `cargo xtask bench-ir`, an advisory Rust-native IR lowering benchmark that generates scale fixtures, reports structural counters and timing summaries, and can write JSON release evidence.
- Added a first-PR contributor path with docs-only, fixture-only, emitter-test, and CLI bug fast lanes plus maintainer starter-issue checks.
- Added a security-tooling posture topic that records Wesley's current scanner baseline, rejects DAST for the current compiler-only surface, and gates future Semgrep or `cargo-deny` adoption on low-noise repo-owned policies.
- Added CLI regression coverage for missing schema file diagnostics.
- Added Rust emitter coverage for single-list GraphQL nullability shapes such as `[String]!` and `[String!]`.
- Added a docs/site starter example for the current `wesley.config.json` project manifest path.
- Added CLI integration coverage for YAML project manifests in changed-schema selection.
- Added a quick-start walkthrough for descriptor-only extension fixture groups.
- Added `wesley target verify` for external target descriptor validation without executing target code.
- Added JSON Schemas for the external target descriptor, request, response, diagnostic, and artifact manifest protocol envelopes.
- Added a `hello-wesley-target` external target conformance fixture with descriptor, request, diagnostic, response, artifact manifest, and artifact hash validation.
- Added Holmes CLI regression coverage for normalized `weights --json` output.

### Changed

- Removed `pnpm audit` from `cargo xtask preflight` and the release gate after npm retired its audit endpoint (HTTP 410), which had turned the step into an unconditional failure. JavaScript dependency advisories are now tracked by Dependabot and the `dependency-review` workflow; the Rust-native preflight no longer depends on npm registry health.
- Documented and test-protected the supported JSON Schema draft boundary for canonical schema artifacts.
- Aligned Dependabot GitHub Actions update PR labels with existing repository labels.
- Required PR bodies to reference at least one GitHub Issue and to use GitHub closing keywords for every fully resolved issue.
- Removed the repo-resident Method backlog and graveyard trees from the current checkout; live work tracking now stays in GitHub Issues, and historical notes remain available through git history.

### Fixed

- Taught the crates release workflow to classify a tag's release channel from its SemVer pre-release suffix, so pre-release tags (for example `v0.3.0-alpha.1`) now publish a GitHub Release marked `prerelease` and not `latest`, while stable tags continue to publish as the latest release.
- Made review authority structurally false by rejecting authoritative JSON at deserialization and exposing only a read-only authority accessor.
- Distinguished malformed generic generation tokens from malformed coordinates with the stable `WESLEY_GENERATION_INVALID_TOKEN` diagnostic code.
- Aligned published input, provenance, and review schemas with Rust's token validation so padded or control-character-bearing values fail both surfaces.
- Rejected empty, padded, or control-character-bearing operation root, field, and argument names before serializing extension-generation input.
- Triggered the Rust product preflight when checked extension-generation fixtures change on pull requests or the main branch.
- Accepted optional Shape field-argument descriptions in the published extension-generation input schema while keeping root operation arguments description-free.
- Isolated pre-push child checks from hook-owned Git repository variables so nested fixture repositories cannot mutate the caller's index.
- Tightened the extension-generation input schema so nested Shape IR, operation, and Law IR values must satisfy their published contracts.
- Replaced pre-push sanity shell-string execution with argv-based command spawning while preserving dry-run command display.
- Repaired tracker-deletion follow-up docs so pending audit reports point at a concrete release gate, historical witness transcripts no longer show impossible Method queue output, and design packets no longer claim deleted files remain in the current checkout.
- Rejected duplicate non-repeatable custom directives during SDL lowering, including duplicates split across type definitions and extensions, while preserving ordered arrays for directives declared `repeatable`.
- Escaped law-backed Rust validator error messages before emission so hostile case values containing quotes, backslashes, or control characters cannot break generated Rust source.

## [0.2.0] - 2026-06-26

### Added

- **Project manifest and config CLI**: Added the domain-free `wesley.project-manifest/v1` JSON/YAML manifest with schema paths, bundle directories, rebuild globs, comment mode, dashboard settings, and generic target metadata. The native CLI now exposes `wesley config validate`, `wesley config inspect`, and `wesley config changed-schemas`; single-schema manifests can also provide the default schema for `schema lower`, `schema
hash`, and `schema operations`.
- **Fixture module zoo**: Added descriptor-only compiler-heavy, evidence-heavy, and BLADE-heavy fixture modules under `test/fixtures/extensions/fixture-zoo`, with domain-empty regression guards.
- **Contributor onramp**: Added a public near-term roadmap issue and scoped `good first issue` starter tasks, and linked the onboarding path from `CONTRIBUTING.md`.
- **Comprehensive topic map**: Expanded `docs/topics/` into a current operator and contributor map covering the native CLI, schema IR, operations, directives, emitters, artifacts, compiler boundaries, project manifests, extension modules, legacy Node retirement, CI, HOLMES, releases, invariants, and docs maintenance.

### Changed

- **Release lifecycle profile**: Added a repo-local `.continuum/release.yml` release profile and expanded the Wesley release doctrine/runbook around thesis, scope, goalposts, immutable tagged-main publication, verification, and retrospective evidence.
- **Release process front door**: Added a thin root `RELEASE.md` and clarified how Wesley adapts the Continuum release lifecycle around goalpost milestones, version labels, manual signed tags, crates.io publication, and patch-forward failure handling.
- **Release documentation gate**: The release runbook, release policy, and human sign-off checklist now require a `docs/topics/` accuracy and coverage audit before tagging, with minimum 90% accuracy and 90% coverage floors.
- **HOLMES schema selection**: The HOLMES workflow now reads the Wesley project manifest first, computes changed schema sets with `wesley config
changed-schemas`, runs schema-scoped matrix jobs, and keeps per-schema report artifacts grouped for one aggregate PR comment.
- **HOLMES distribution direction**: Documented tagged reusable GitHub Actions workflows plus copy/paste templates as the user-facing HOLMES install path, with GitHub App delivery deferred to future identity or Checks API needs.
- **Extension documentation**: Added current project-manifest and module authoring references, and clarified that `wesley.config.mjs` and the dynamic JavaScript module loader are retired from generic Wesley core.
- **Release signposts**: Refreshed README, GUIDE, ENTRYPOINTS, ARCHITECTURE, METHOD, CONTRIBUTING, and docs topic routing so the current docs point at the domain-free GraphQL-to-IR platform and the topic map rather than stale backlog or retired command surfaces.
- **Launch signpost honesty**: Refreshed the pre-tag launch wording across README, GUIDE, ENTRYPOINTS, docs site, BEARING, TECHNICAL_TEARDOWN, release topics, and docs-maintenance topics so `v0.2.0` install commands are present without claiming publication before the signed tag workflow completes.

### Fixed

- **Release crate visibility check**: The tag-triggered Release Crates workflow now verifies crates.io visibility for `wesley-emit-codec` along with the rest of the published Rust crate set, with bounded registry-index retries before finalizing the GitHub Release.
- **Release version-source enforcement**: `cargo xtask release-prep-guard`, `cargo xtask release-guard`, `cargo xtask package-crates`, and `cargo xtask publish-crates` now reject root `package.json` and unpublished required Cargo manifest version drift in addition to published Rust crate manifest drift.
- **Release issue blocker selection**: Release guards now rely on exact-version issue text and `vX.Y.Z` labels for pre-tag blockers while allowing the `Release: vX.Y.Z` gate issue to remain open for post-publication evidence and closeout.
- **Release advisory-audit profile**: The repo-local release profile now declares the Rust advisory audit command alongside the other release validation gates.
- **Release signpost profile coverage**: The repo-local release profile now includes the public MkDocs source and guide page in user-doc signposts so profile-driven audits cover public release wording.
- **Post-merge SHIPME certification**: `cert-shipme.yml` now runs only on `main` pushes, so SHIPME certificates bind to the landed target-branch SHA instead of racing PR-time HOLMES comments for a temporary merge SHA.
- **Docs CLI checker determinism**: The docs command checker now reads the native command list from the Rust CLI source help text instead of invoking `cargo run`, so Node-only repository hygiene does not depend on Cargo registry/network state or cascade help-load failures into false doc command errors.

### Removed

- **Rust Holmes law capability alias**: `wesley-holmes` no longer accepts the pre-canonical `wesley.capability-report/v1` input alias. Law capability ingest now accepts only the canonical `wesley.law-capabilities/v1` artifact API version.

## [0.1.1] - 2026-06-26

### Removed

- **External host experiments**: Retired the browser, Bun, and Deno host experiment packages, workflows, smoke scripts, browser contract fixtures, and active docs references from the Wesley release surface. Wesley now treats host-specific execution as downstream extension scope rather than core repo product surface.
- **Website/playground surface**: Removed the old `wesley-website` Vite/React product site, playground/PGLite leftovers, Pages workflow, preview script, and active James website planning docs. Wesley keeps documentation under `docs/` and `docs/site`; product websites and playgrounds must be owned outside this repo unless a future Wesley release explicitly reslates them.

### Changed

- **v0.1.0 release evidence**: Recorded the signed tag, GitHub Release, Release Crates workflow, and crates.io publication evidence for the published `v0.1.0` release, and tightened the release doctrine so future releases treat the signed tag on synced `main` as the repo release boundary instead of relying on manual post-release evidence backfills.
- **Roadmap governance**: Moved Wesley's live roadmap model to GitHub Issues, `Goalpost: ...` milestones, `Release: ...` milestones, the Wesley Roadmap Project, and labels. Repo docs now define direction and evidence instead of tracking live backlog/progress state.

### Fixed

- **v0.1 public API compatibility**: `wesley-core` now keeps deprecated `compile_runtime_optic` and `compile_runtime_optic_registration` aliases for the renamed operation artifact compiler entry points, preserving compatible `0.1.x` Cargo updates while the generic vocabulary remains primary.
- **Vendored Bats helper resolution**: Repo-level Bats tests now resolve `bats-support`, `bats-assert`, and `bats-file` from tracked files under `test/vendor/bats-plugins`; CI no longer clones or downloads those helpers at runtime.
- **Generated JSON schema validation**: Added integration coverage that checks representative generated IR, Weslaw, law diff, contract manifest, Holmes scores/evidence, runtime, REALM, and SHIPME JSON artifacts against their declared schemas, and made Rust product CI watch schema and Weslaw fixture changes.
- **Workflow policy regression guards**: GitHub workflow tests now pin bot comment updater behavior, PR rollback/backout metadata, and frozen pnpm installs with lockfile drift checks across workflow and composite-action setup paths.
- **Package manager policy**: Legacy preflight now enforces the `packageManager` pnpm pin and single-root-lockfile policy; CI setup reads the pnpm version from `package.json`, and contributor docs describe Corepack, frozen installs, and the selective pre-commit lockfile refresh hook.
- **Release guard version scheduling**: `cargo xtask release-prep-guard` and `cargo xtask release-guard` now block on concrete `vX.Y.Z` release labels for the release being cut, recognize older `v*` labels as prior-version blockers, and no longer depend on the retired generic `lane:*` labels.
- **Directive example honesty**: Current-path example fixtures now use only directive families that the Rust-native SDL hot path actually lowers, while broader RLS/RPC/reference fixtures are explicitly marked experimental or historical.

<!--
  The two oldest releases below repeat headings within a release (two
  "### Changed" under one version) and contain one code span with a trailing
  space. Those notes are released history and are left as written; the rules
  are switched off from here to the end of the file only. Every section above
  this line is linted in full.
-->
<!-- markdownlint-disable MD024 MD038 -->

## [0.1.0] - 2026-06-24

### Added

- **Shared LE binary codec plan**: Added `wesley-emit-codec`, a language-neutral LE-binary codec planning crate. Rust and TypeScript codec emitters now consume the same `CodecDef`/`CodecOp` plan instead of duplicating generator-side codec lowering.
- **LE binary runtime port contracts**: Generated codec modules now expose the `Writer`, `Reader`, and `CodecError` port shapes required by the generated runtime boundary.
- **LE binary Rust codec emitter**: `wesley emit le-binary-rust` (and `wesley_emit_rust::emit_le_binary_rust`) emits Rust `encode_*`/`decode_*` functions over a consumer-provided `Writer`/`Reader`/`CodecError` runtime, with a wire format identical to `le-binary-typescript` — enums as a `u32` LE ordinal discriminant, `Int`/`Float` as `i32`/`f32` LE, length-prefixed UTF-8 strings, tagged options, length-prefixed lists. Covers enums, input and output objects, and operation variables (the generated `*Request` struct), so a Rust producer and a TypeScript consumer interoperate byte for byte. This lets domain repos (echo, jedit) drop their hand-mirrored Rust codecs.
- **LE binary output-object codecs**: both the TypeScript and Rust LE binary emitters now emit codecs for output `type` objects (not just `input`), excluding operation root types, so domain-empty data contracts round-trip.

### Changed

- **TypeScript LE binary decode result contract**: Generated TypeScript `decode*` functions now return `Result<T>` instead of returning raw decoded values and throwing through the public API. Internals still use ordinary throwing helpers, with one boundary wrapper converting failures to `err`.
- **Codec emitter drift reduction**: Rust and TypeScript LE-binary emitters now render from the shared codec plan, preserving the existing TypeScript golden bytes for the pure refactor slice before the public decode contract changed.
- **Emitter syntax-model boundary**: Locked TypeScript and Rust code generation behind explicit syntax-model-to-printer pipelines. The LE binary TypeScript codec emitter now constructs a crate-local TypeScript syntax model before rendering, keeping raw source string writes at the printer boundary.
- **Wesley core extension boundary**: Removed generic runtime dispatch ID helpers from `wesley-core` and stopped exporting TypeScript `OP_*` constants from the generic LE binary emitter. Target-owned extensions must now supply runtime operation identifiers instead of inheriting them from Wesley core.
- **Runtime optic authority vocabulary**: Kept compiler-owned optic artifact, requirement, and law witness evidence in `wesley-core`, but removed host-issued handle, grant, presentation, ticket, basis, aperture, budget, and observer authority structs from the generic core model.
- **Strict quality gate**: `cargo xtask preflight` is now the canonical pre-PR and release quality gate. It runs `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm audit --prod=false --json`, docs checks, workspace tests, and a native CLI smoke test. `cargo xtask strict-preflight` is an alias, and `cargo xtask release-check` starts with the same gate before release artifact validation.
- **Method tracker migration**: GitHub Issues are now Wesley's live Method work tracker. Former filesystem backlog cards were migrated to GitHub Issues with Method lane/legend labels.
- **Release signpost accuracy**: Refreshed README, GUIDE, ENTRYPOINTS, ARCHITECTURE, TECHNICAL_TEARDOWN, release packet signposts, release runbooks, and xtask help so `0.1.0` describes the current LE-binary codec-plan release, names the shared `wesley-emit-codec` crate, distinguishes pre-tag source checkout usage from published crates.io installs, and marks the superseded `v0.0.6` planning packet as historical context.

### Fixed

- **TypeScript trailing-byte rejection**: TypeScript LE-binary public decode wrappers now reject trailing bytes after a top-level decode, closing the #603 class for TypeScript and matching the Rust decoder guard.
- **Package advisory cleanup**: Added an `undici` override to the patched `7.28.0` line so `pnpm audit --prod=false --json` clears the latest transitive `jsdom` advisories surfaced during preflight.
- **Package advisory cleanup**: Removed the `rolldown-vite` alias that pulled `esbuild` `0.25.x` into the workspace and moved retained Vite tooling to the patched Vite 8 line so `pnpm audit --prod=false --json` reports zero known advisories.
- **Rust Holmes capability ingest review fix**: Report-only law capability ingest now rejects forbidden-resource contradictions across the full touched resource footprint, including reads, writes, creates, slot kinds, and closure reads, instead of checking only write/create overlaps.
- **`weslaw` capability artifact version drift**: The JSON output from `wesley law capabilities --json` now emits the PRD-canonical `wesley.law-capabilities/v1` API version. At `0.1.0`, Holmes also accepted the pre-canonical `wesley.capability-report/v1` string as a legacy input alias and normalized it internally.
- **Release guard tracker checks**: `cargo xtask release-prep-guard` and `cargo xtask release-guard` now query live GitHub Issues for open tag/version blockers by owned issue title/body, milestone, or label instead of relying only on the former local tracker. Third-party comments and automatic cross-reference chatter no longer create false release blockers.
- **Release governance hardening**: Release guards now require exact README and changelog release headings, validate real calendar dates, reject shell commands as guide path citations, require guide SHAs to be commit objects, authenticate GitHub Actions workflow-run checks with read permissions, and document suppression blast radius accurately.
- **Rust Holmes validation gate review fixes**: Law evidence validation now continues artifact checks when structure validation emits warning-only diagnostics, rejects duplicate artifact roles after workspace-relative path normalization, requires schema versions on every present artifact reference, and validates artifact `sha256` digests with artifact-specific diagnostics instead of allowing malformed digest anchors into later traceability gates.
- **Rust Holmes assurance review fixes**: The new Holmes artifact locator now returns stable Holmes diagnostics for invalid and escaping paths, rejects platform-specific backslash and drive-path input before normalization, the schema-version registry now fails closed when a family requirement is absent, semantic-version parsing rejects leading-zero identifiers, in-memory port writes are readable through the same fake store, and the crate metadata/docs no longer point at nonexistent or unpublished documentation.
- **`weslaw` semantic diff review fixes**: Law diffs now classify existing channel and invariant law modifications as modification events instead of additions, emit registry/tag/schema-hash events so changed `lawHash` values have a machine-readable cause, ignore programmatic draft entries in semantic hash input, and include `schemaHashQualified` in emit metadata while retaining the legacy bare `schemaHash` field. Follow-up PR review fixes now keep `--law` metadata schema hashes sourced from the validated manifest, reject non-object schema types as footprint resources unless they are explicit registry resources, preserve authored `laws[n]` indices in binding diagnostics after Law IR normalization, reject unknown `law coverage` profiles, and rebind only the authored `schema.hash` anchor instead of unrelated hash mentions.
- **`weslaw` Law IR loader review fixes**: The loader now rejects wrong-typed optional sequence fields and invariant predicates with fields from another predicate operation, the published Law IR JSON Schema now discriminates each entry `kind` against its normalized `body`, normalized Law IR now excludes draft entries and sorts active entries by id, scalar semantic relationship rules are enforced during loading, draft scaffolding is filtered before active kind/body validation, scalar ordering is a closed v1 vocabulary, and the scalar semantics docs now match the shipped v1 surface. Footprint closure cardinality now accepts the authoring-schema default of `one` when omitted and rejects values outside the closed `one`/`optional`/`many` vocabulary.

### Added

- **Rust Holmes law assessment and policy substrate**: Extended the unpublished `wesley-holmes` crate through `HIMP-035` with bundle traceability gate decisions, deterministic provenance report data, aggregate assessment outcome rules, bounded finding summaries, domain snapshots, typed `holmes.law-assurance-policy/v1` parsing and normalization, profile inheritance, law diff event and coverage gate severity mappings, materialized coverage threshold policy, and narrow suppression rules with owner, reason, expiration, allowed-severity, and audit metadata.
- **Rust Holmes law assessment substrate**: Extended the unpublished `wesley-holmes` crate through `HIMP-025` with normalized law coverage subjects, category percentages, missing-subject display/omission accounting, strict coverage count validation, report-only law capability ingest, contract bundle manifest ingest with evidence-bundle provenance cross-checks, stable semantic change findings derived from Wesley law diff events without reclassifying event kinds, and profile/category law coverage gate decisions with pass/warn/fail/unavailable outcomes.
- **Rust Holmes law diff ingest**: Added the first `LawDiffIngestPort` implementation for `wesley.law-diff/v1` JSON artifacts, preserving Wesley's event classifications, law ids, subjects, field changes, hash anchors, and footprint resource deltas inside typed Holmes report data. The report now exposes stable normalized event records with `lawDiff.changes[n]` event refs and copied schema/law hash anchors while rejecting malformed JSON, unsupported diff API versions, unknown event kinds, malformed diff hashes, and duplicate law-id/event identities before assessment.
- **Rust Holmes law coverage ingest**: Added the first `LawCoverageIngestPort` implementation for current `wesley.law-coverage/v1` JSON artifacts, preserving profile, required aggregate totals, per-category required posture, covered/total counts, and missing subject coordinates while rejecting malformed JSON and unsupported coverage API versions before assessment.
- **Rust Holmes law evidence validation gate**: Extended the unpublished `wesley-holmes` crate with collected law evidence validation results, required-versus-optional bundle artifact validation, canonical provenance hash/source checks, deprecated schema-version warnings, artifact-local version checks for law diff/coverage/capability/manifest evidence, and an application-layer validator that loads artifacts through deterministic ports while reporting unavailable, unreadable, and oversized artifacts without panics.
- **Rust Holmes assurance foundation**: Added the unpublished `crates/wesley-holmes` workspace crate with a hexagonal module shell, domain dependency-boundary tests, deterministic port traits and fakes, a structured diagnostic envelope, typed `HolmesLawEvidenceBundle` model, safe workspace-relative artifact path locator, and artifact-family schema-version registry for the first ten Holmes implementation slices.
- **`weslaw` v1 consumer payoff**: `wesley emit rust --law <path>` now emits law-backed helper validators for integer scalar semantics and discriminated input variant rules, `wesley law capabilities` emits report-only footprint-to-capability summaries without claiming runtime enforcement, and `wesley law coverage` reports profile/category-aware coverage for custom scalar semantics, variant inputs, mutation footprints, and channel law. The `0019` packet now closes the 75-slice `weslaw` v1 runway with playback, retrospective, release-readiness evidence, and an explicit Law Matrix v1.1 deferral.
- **`weslaw` adoption tooling**: Added `@wes_channel` directive lowering into canonical Law IR, a fixture proving directive-authored channel law and YAML-authored channel law produce the same semantic `lawHash`, structure-only `wesley law lint`, `wesley init-law` scaffolding for known formal directives, description-derived draft suggestions that remain inactive until promoted, `wesley law explain` for scalar and operation subjects, and explicit `wesley law rebind` reporting plus `--accept --out <path>` output for schema-hash anchor updates.
- **`weslaw` strict schema binding**: Added Rust-core validation that requires active `weslaw/v1` documents to match the active `sha256:<64 lowercase hex>` schema hash, binds scalar/type/input/enum/field/operation/channel/family subject coordinates against Shape IR or explicit law registries, validates variant discriminator fields and enum values, validates footprint resource kinds and argument paths, validates typed invariant field and verifier references, rejects wrong subject kinds and contradictory active law, emits stable binding diagnostics, and exposes the strict pass through `wesley law validate --schema <path> --law <path>`.
- **`weslaw` canonical law hashes**: Added canonical semantic Law IR serialization, `lawHash`, provenance-bearing `lawDocumentHash`, empty-profile `profileHash`, contract `bundleHash`, and a versioned `wesley.contract-bundle-manifest/v1` JSON Schema. `wesley law validate` with `--json` now emits the bundle manifest, `wesley emit rust --law <path>` embeds `WESLEY_SCHEMA_HASH` and `WESLAW_HASH` constants in generated Rust, and emit metadata sidecars record law, profile, bundle, and Law IR codec hashes when a law file is supplied.
- **`weslaw` semantic diff substrate**: Added the versioned `wesley.law-diff/v1` JSON Schema and Rust-core law diff reports for added/removed law entries, scalar semantic field changes, variant case changes, footprint expansion/contraction/mixed-change events, channel version and channel body changes, invariant predicate changes, registry changes, law tag changes, schema-hash rebound events, strengthened/weakened law classifications, and binding-break events. The native `wesley law diff --old <path> --new <path> --json` command emits machine-readable semantic diff reports; `--format markdown` generates PR-ready summaries; CI and Holmes/BLADE-facing fixture outputs now exercise the public diff schema.
- **`weslaw` semantic Law IR design**: Added design packet `0019` defining `weslaw` as Wesley's semantic law layer for contract bundles, with typed Law IR, strict binding, schema-hash anchoring, canonical law hashes, structured semantic diffs, directive lowering, deferred SDL+ syntax, and explicit separation between law, policy, evidence, and judgment. The packet now tracks a 75-slice implementation runway with a mandatory scope checkpoint at `WLAW-050`, plus a locked `WLAW-001` through `WLAW-010` v1 substrate covering Law IR, coordinate and registry grammar, canonicalization, diagnostics, active/draft semantics, and accepted/rejected `weslaw/v1` fixtures. The next packet adds Rust Law IR v1 types, a `weslaw/v1` structure loader, stable duplicate-id/raw-expression/unknown-kind/unknown-field diagnostics, fixture lowering tests, and versioned canonical JSON Schema artifacts for `weslaw/v1` and `wesley.law-ir/v1`.
- **Holmes assurance hexagon design**: Added design packet `0018` describing a ground-up Rust Holmes redesign with hexagonal architecture, CLI/API/MCP interfaces, dependency-injected ports, and a reporting abstraction where GitHub PR comments are one publisher instead of the system center.
- **Parity sentinel archive**: Added the `0017` parity sentinel archive so JS/Rust parity scripts remain migration evidence while Rust self-consistency and fixture truth become the product release gate.
- **Package deletion blockers**: Added explicit blocker evidence for legacy packages whose deletion gates remain open after the Vue generator removal.
- **Legacy compatibility package matrix**: Added a Node-retirement compatibility matrix that names every remaining legacy package, its retirement lane, and the gate for deleting, extracting, or rebuilding it.
- **Legacy package retirement metadata**: Added machine-readable `wesley.retirement` metadata and private-package warnings for every package that remains in the Node retirement ledger.
- **Legacy command deprecation warnings**: The historical Node CLI now warns when `diff`, `doctor`, `generate`, `typescript`, or `ts` have native Rust replacements.
- **Capability ABI compatibility diagnostics**: Added Rust-core capability contract version requirements, host compatibility reports, typed `WASM_ABI_UNSUPPORTED` diagnostics, stateless runtime resource policy, and hermetic cross-host capability fixture verification for the next Node retirement slice.
- **Host compatibility boundary**: Added a Node-retirement design note classifying browser, Bun, Deno, and Node host packages as legacy compatibility surfaces rather than Rust product checks.
- **Rust module capability registry proof**: Added Rust-core target registry and WASM host-import policy fixtures covering no-module, default target, explicit target, duplicate target, execution-mode metadata, portability floor, requested/granted/denied capability reports, and deny-by-default pre-execution rejection for unavailable WASM host imports.
- **Rust-native doctor command**: Added `wesley doctor` with text and JSON output for narrow Rust-native health checks covering the native CLI, Rust lowerer, normalized SDL hash evidence, and Rust emitter crates without inspecting legacy Node config, plugins, or package state.
- **Native emit metadata**: `wesley emit rust` and `wesley emit typescript` now accept `--metadata-out <path>` to write deterministic JSON sidecars with the schema hash, generator identity, generator version, and `rust-native` execution mode.
- **Emitter retirement fixtures**: Added generic TypeScript operation-binding golden fixtures and a domain-empty Rust emitter fixture so retained emitters prove request/response bindings without leaking PostgreSQL, Echo, or jedit semantics.
- **Rust SDL normalizer**: Added `wesley normalize-sdl --schema <path>` and a Rust-core `normalize_schema_sdl` API that prints a deterministic, extension-folded SDL view from compiler facts, with golden fixtures for sorted types, fields, arguments, unions, defaults, and nested list references.
- **Normalized SDL hash evidence**: `wesley normalize-sdl --schema <path>
--hash` now emits a SHA-256 evidence hash for the normalized SDL view, and parser parity reports include normalized SDL hash evidence for accepted Rust fixtures.
- **Legacy Node retirement campaign**: Added design packet `0017`, a Node retirement ledger, and a 96-slice `BEARING` checklist that tracks the Rust-native front-door work required to remove Node as compiler, runtime, release, and documentation authority.
- **Node retirement guard**: Added a machine-readable Node retirement ledger and `cargo xtask docs-check` validation that requires package dispositions, guards primary docs against product-front-door `pnpm wesley` drift, and blocks new legacy JS core authority without an explicit allowance.
- **Rust core binding observatory**: Added `pnpm perf:bindings` and `pnpm perf:ir -- --observatory` to emit `rust-core-binding-observatory.v0` reports that separate Rust CLI, legacy JS in-process, future Node-to-Rust binding, future WASM binding, memory posture, and cutover criteria over the explicit IR fixture corpus.
- **Rust binding strategy packet**: Added design packet `0016` for the evidence-first Node/Rust/WASM cutover runway, including the binding and memory baseline evidence note and the Node Rust core binding strategy decision matrix.
- **End-to-end Wesley narrative**: Added `docs/END_TO_END.md`, a first-principles walkthrough of Wesley's authored SDL, Rust compiler facts, generic emitters, module boundary, assurance tooling, external ownership rules, and design rationale with flowchart, sequence, class, entity, state-machine, and mindmap diagrams.
- **Parser parity spike**: Added `pnpm parity:parser`, which compares legacy `GraphQLAdapter.parseSDL` acceptance with Rust `wesley schema lower` acceptance over explicit parser-sensitive fixtures, including valid SDL, syntax-invalid SDL, nested list SDL, and shared rejection of duplicate canonical directive aliases.

### Removed

- **Node host-contract shadow**: Deleted the last `HOST=node` host-contract entrypoint and made retained host-contract runs explicitly choose `browser`, `deno`, or `bun`.
- **Final legacy Node compiler surface**: Deleted `packages/wesley-core`, `packages/wesley-cli`, `packages/wesley-host-node`, and `packages/wesley-runtime-node`; removed their package workflows, CLI Bats suites, root `pnpm wesley` bridge, lockfile importers, progress rows, and stale dependency-cruiser/preflight shadows.
- **Legacy parity and performance scripts**: Removed JS/Rust parity and JavaScript performance observatory scripts after the Rust-native compiler spine became the release gate.
- **Legacy Node CI workflows**: Removed package-only CLI/core/host-node, fuzzing, quick CLI, and legacy parity/performance workflow coverage that depended on the retired Node compiler stack.
- **Legacy JavaScript generator package**: Deleted `packages/wesley-generator-js`, removed its package workflow, lockfile importer, progress row, host shims, and `models` command. Retained generic TypeScript output belongs in Rust emitters; Zod remains only as CLI-local compatibility debt.
- **Leaf legacy packages**: Deleted `packages/wesley-scaffold-multitenant`, `packages/wesley-test-fixtures`, and `packages/wesley-tasks`; removed the package-only `pkg-tasks` workflow, lockfile importers, progress rows, and the dead optional task-planner load from the Node host.
- **Vue generator package**: Deleted `packages/wesley-generator-vue` after the retirement ledger classified Vue projection output as target-owned behavior with no generic Wesley owner.
- **Nested-list type-family parity fixture**: Added `nested-list-schema.graphql` to the default `pnpm parity:ir` corpus under `js-sdl-type-family-vs-rust-l1-type-family.v0`, and taught the projection to compare nested list wrappers and leaf nullability.
- **Legacy JS performance comparison option**: `pnpm perf:ir` now supports `--include-legacy-js` to capture in-process legacy JS lowerer wall-clock samples beside Rust CLI lowering evidence without claiming Node binding, WASM, peak RSS, or cutover-threshold proof.
- **Hermetic module target zoo evidence**: Added module-loading tests proving multi-module compile target alias resolution and generated target schema-hash agreement without importing product or database semantics into Wesley core.
- **Rust IR performance baseline**: Added `pnpm perf:ir`, which measures Rust CLI `schema lower` wall-clock samples over the explicit valid Rust IR fixture corpus, including `large-schema.graphql`, and emits JSON or Markdown evidence without implying memory, binding-overhead, or cutover-threshold claims.
- **Type-family parity projection design**: Named `js-sdl-type-family-vs-rust-l1-type-family.v0` as the next fair parity projection for schema-extension and non-table GraphQL facts before admitting those fixtures to the default sentinel corpus.
- **Type-family parity sentinel**: `pnpm parity:ir` now implements `js-sdl-type-family-vs-rust-l1-type-family.v0`, lets fixtures declare their owning projection, and admits `schema-extensions-schema.graphql` to the default corpus only under that projection.
- **Rust IR fixture contract note**: Moved the core-rs IR contract and fixture backlog card into the active `0013` design packet, naming the v0.0.6 fixture classes, canonical byte rules, diagnostics contract, and repo evidence.
- **Domain-empty core boundary packet**: Pulled the boundary card into design packet `0014`, defining what generic Wesley owns, what external modules or sibling repos own, and the first docs/dispatch audit that keeps product and database semantics outside the base compiler surface.
- **Resilience policy boundary packet**: Pulled the `ninelives`/Alfred decision into design packet `0015`, defining Rust compiler resilience seams, JavaScript child-process bounds, and the non-ownership line that keeps product, database, scheduler, and runtime semantics outside Wesley core.
- **Rust core resilience policy wrapper**: Added `ResiliencePolicy` and `ResilientLoweringPort` so Rust lowering callers can opt into explicit, cooperative `ninelives` timeout policy at async execution boundaries while preserving ordinary deterministic compiler errors. The wrapper does not claim hard preemption of synchronous CPU-bound parser work.
- **Rust IR parity sentinel packet**: Pulled the parity sentinel backlog item into design packet `0013`, defining comparator inputs, normalization, hash behavior, and failure output for the next JS/Rust parity check.
- **JS/Rust table parity sentinel**: Added `pnpm parity:ir` and the `js-table-vs-rust-table.v0` projection so Wesley can compare legacy JS table IR with Rust L1 over an explicit table-compatible corpus before broadening parity coverage.
- **Expanded Rust L1 fixture corpus**: Added directive-heavy, schema-extension, legacy-alias, and invalid duplicate-directive fixtures for the v0.0.6 compiler-truth lane.

### Changed

- **Post-retirement host lane language**: Live host docs, CI doctrine, and the retirement ledger now call browser/Bun/Deno checks `External Host Experiment` lanes instead of `Legacy Compatibility` lanes.
- **Post-retirement backlog notes**: Host portability backlog cards now mark pre-retirement Node-host acceptance text as obsolete instead of treating it as live execution guidance.
- **Holmes support ownership**: Holmes now carries its retained ledger, artifact-path, evidence-quality, and module-capability helpers locally rather than importing deleted JavaScript core/runtime packages.
- **Host experiment ownership**: Browser, Bun, and Deno host experiments now run self-contained smoke lowerers instead of importing the deleted JavaScript core.
- **Node retirement closeout docs**: BEARING, END_TO_END, ENTRYPOINTS, ARCHITECTURE, DIRECTIVES, GUIDE, legacy migration, and design packet `0017` now describe the 96/96-slice closeout and the post-retirement Rust-native direction.
- **Legacy CLI quick workflow**: Reclassified the CLI quick-check workflow as a legacy compatibility check and removed its extra direct host-node smoke; the package tests remain the compatibility proof.
- **Product health check**: `cargo xtask preflight` is now the ordinary product health gate, while `cargo xtask legacy-preflight` explicitly runs the historical Node package preflight only for legacy package or pnpm workspace changes.
- **Native docs command truth**: Documentation command drift checks now read the Rust-native `wesley --help` surface instead of treating the Node host CLI as front-door truth.
- **Rust-native documentation spine**: README, GUIDE, ENTRYPOINTS, ARCHITECTURE, END_TO_END, quick-start docs, package docs, and the release runbook now present native schema lower/hash/diff and Rust emitter commands as the normal path, with `pnpm wesley` documented as a migration bridge.
- **Package progress posture**: README package status now labels legacy npm packages as compatibility surfaces instead of product-front-door artifacts.
- **CI lane names**: Renamed Rust-native checks as `Rust Product`, repository checks as `Repository Hygiene`, and browser/Bun/Deno/Node host checks as `Legacy Compatibility`, and replaced the generic CI product schema smoke with the native Rust CLI.
- **Host package posture**: Marked `@wesley/host-node`, `@wesley/host-browser`, `@wesley/host-bun`, and `@wesley/host-deno` docs as legacy compatibility surfaces pending deletion or externalization.
- **Assurance command boundary**: Classified certificate, SHIPME, Holmes/Moriarty, run-ledger, validate-bundle, and package-level evidence commands as assurance or compatibility surfaces rather than native compiler front-door commands.
- **Legacy command retirement decisions**: Classified legacy `zod`, `models`, and `init` as externalized or retired core behavior, and narrowed legacy `generate` replacement to explicit native `emit` commands plus external target modules.
- **v0.0.6 bearing reset**: Reframed `docs/BEARING.md` around Rust IR parity, module-boundary enforcement, and explicit `wesley-postgres` preservation after the v0.0.5 clean-house release.
- **v0.0.5 release evidence**: Replaced pending publication wording with the actual GitHub Release, signed tag, workflow, and crates.io visibility evidence.

### Fixed

- **`weslaw` substrate self-audit**: Removed the inline footprint directive shadow from the shared `weslaw` fixture schema, added guard coverage for the fixture corpus, defined the missing footprint create-slot and update Law IR shapes, and normalized scalar/explain-command spelling in the design packet.
- **Retired package reappearance guard**: `cargo xtask docs-check` now fails if a package listed under `retiredPackages` quietly returns with a `package.json`.
- **SHIPME fixture workflow trigger**: `cert-shipme.yml` now runs when `scripts/prepare-shipme-cert-fixture.mjs` changes, so certificate fixture regressions cannot bypass the SHIPME CI signal through path filtering.
- **Node retirement doc guard errors**: missing or unreadable `frontDoorDocs` entries now fail `cargo xtask docs-check` as Node retirement ledger check failures instead of CLI usage errors.
- **Node retirement validation map**: `docs/END_TO_END.md` now routes the Node retirement ledger guard through Rust preflight, matching the actual `cargo xtask docs-check` ownership.
- **Normalized SDL enum literals**: `normalize_schema_sdl` now renders schema enum defaults and directive enum arguments as GraphQL enum literals while preserving string literals that happen to share enum-like names.
- **Rust IR performance process bounds**: `pnpm perf:ir` now wraps Rust lowerer and Git metadata probes in `@git-stunts/alfred` timeouts with explicit output buffers so hung or oversized child processes produce controlled evidence instead of blocking CI.
- **IR parity process bounds**: `pnpm parity:ir` now uses the shared `@git-stunts/alfred` child-process runner for Rust lowerer, Rust hash, and Git metadata probes, giving the parity sentinel timeout and output-buffer controls that are covered by deterministic `TestClock` tests.
- **Rust IR performance baseline median**: Even-sized duration sample sets now report median as the rounded midpoint of the two central values instead of the upper middle sample.
- **Formatter gate ownership**: `pnpm run format:check` now uses the workspace-pinned Prettier binary against the repo-owned formatter surface, while leaving Wesley SDL compiler inputs and Rust IR golden bytes under parser/generator control.
- **Rust invalid-SDL diagnostics**: `WesleyError` now exposes a stable diagnostic object with machine-readable codes, severity, and parser line/column spans where Apollo provides a byte index; semantic lowering errors keep stable codes while source spans remain intentionally absent.
- **Module target alias collision order**: `wesley compile` now rejects a module target name that conflicts with an alias registered by an earlier loaded module, closing an order-dependent gap in module-owned target dispatch.
- **Parity sentinel evidence contract**: `pnpm parity:ir --json` now records canonical projected legacy and Rust bytes, and Rust L1 hash checks remove top-level metadata before comparing against `wesley schema hash` or tracked `*.l1.hash` outputs.
- **Parity projection ordering**: The `js-table-vs-rust-table.v0` projection now sorts table names with deterministic code-point ordering instead of locale-aware collation.
- **Parity custom fixture sidecars**: `pnpm parity:ir --fixture` now skips tracked `*.l1.hash` checks for non-`.graphql` custom SDL paths instead of reading the schema file as its own hash sidecar.
- **Multi-projection parity output**: `pnpm parity:ir` failure output now names the projection for each failing fixture and summarizes multi-projection runs without implying a single global comparison shape.
- **Type-family repeated directives**: The JS side of `js-sdl-type-family-vs-rust-l1-type-family.v0` now preserves repeated directive values as ordered arrays instead of overwriting earlier occurrences or re-sorting same-name directive instances.
- **Rust directive alias normalization**: Rust L1 lowering now canonicalizes the current core Wesley directive aliases to `wes_*` names and rejects duplicate canonical directives instead of allowing last-write-wins drift, while repeated custom directives are preserved as ordered values.

## [0.0.5] - 2026-05-21

### Fixed

- **Object extension folding validation**: JS GraphQL lowering now rejects duplicate fields and repeated Wesley directives when `extend type` blocks are folded into base object definitions.
- **L1 fixture regeneration**: `pnpm fixtures:ir` now regenerates the tracked Rust L1 `*.l1.json` and `*.l1.hash` corpus through the native Wesley CLI and exits nonzero when any fixture fails.
- **Parity sentinel backlog truth**: Clarified that Rust L1 fixture regeneration is not the same as the future JS/Rust parity comparator.
- **Progress surface cleanup**: Removed `@wesley/scaffold-multitenant` from the active README/progress metadata and architecture-boundary required package checks, and replaced the generated overall status hard break with a Markdown table.
- **Release dependency audit**: Added pnpm overrides for patched `fast-uri`, `brace-expansion`, and `ws` transitive versions so `pnpm audit --prod=false` reports no known vulnerabilities during release prep.

## [0.0.4] - 2026-05-15

### Added

- **Runtime optic requirements artifact**: `compile_runtime_optic()` now emits a Wesley-owned `OpticAdmissionRequirementsArtifact` containing canonical requirements bytes, an explicit `wesley.requirements.canonical-json.v0` codec, and a digest computed from those exact bytes. Downstream runtimes can import the bytes, digest, and codec directly without reserializing `OpticAdmissionRequirements` to create admission truth.

## [0.0.3] - 2026-05-14

### Added

- **Stack Witness 0001 fixture artifact shape**: Added a hermetic jedit-through-Echo file-history fixture with operation ids, temporary fixture vars bytes, declared footprints, EINT and QueryView helper shapes, fixture vectors, and Rust/TypeScript operation binding coverage. The semicolon-kv bytes are explicitly marked as fixture-only, while `targetCodec:
wesley-binary/v0` records the future Wesley-generated binary codec target without implementing it.
- **Runtime optic root argument validation**: `compile_runtime_optic()` now validates selected root field arguments against the schema, preserves canonical root argument bindings in `OpticOperation`, and includes those bindings in stable operation identity.
- **Runtime optic selected field arguments**: `compile_runtime_optic()` now validates selected payload field arguments against the schema, preserves canonical field argument bindings in `OpticOperation`, and includes those bindings in stable operation and artifact identity.
- **Runtime optic footprint bounds**: `compile_runtime_optic()` now requires `reads` and `writes` arrays whenever `@wes_footprint` is present, while omitted `forbids` still defaults to an empty forbidden-resource list.
- **Runtime optic root footprint admission**: `@wes_footprint` is now legal only on the selected root field for runtime optic artifacts, keeping nested directives from changing admission-facing requirements.
- **Runtime optic input literal validation**: `compile_runtime_optic()` now recursively validates input object literals, required nested input fields, and enum values before emitting `shape.valid.v1`.
- **Runtime optic fragment compatibility**: Runtime optic lowering now rejects impossible fragment spreads and inline fragments by comparing parent and type condition possible runtime types.
- **Runtime optic nested list validation**: Runtime optic argument literal validation now preserves nested list wrappers while descending list values, so flattened literals cannot satisfy nested list types.
- **Runtime optic nested list variable compatibility**: Runtime optic variable validation now rejects nullable nested-list leaf types when the schema argument requires non-null leaves.
- **Runtime optic subselection validation**: Runtime optic lowering now rejects composite fields without subselections and leaf fields with subselections before emitting `shape.valid.v1`.
- **Runtime optic response-name validation**: Runtime optic lowering now rejects conflicting same-response-name selections before payload codec extraction can collapse incompatible fields.
- **Optic registry resolver errors**: Removed the unreachable `ArtifactIdMismatch` resolver error from the v0 in-memory registry, where descriptor artifact ids are lookup keys and unknown ids correctly resolve as `ArtifactNotFound`.
- **Runtime optic footprint label validation**: Runtime optic lowering now rejects duplicate labels within each `@wes_footprint` `reads`, `writes`, and `forbids` array.
- **Runtime optic directive argument validation**: Runtime optic lowering now rejects duplicate executable directive arguments instead of preserving last-write-wins metadata for law and footprint directives.
- **Runtime optic executable subset guards**: Runtime optic lowering now rejects variable defaults, `__typename` selections, and interface inheritance as explicit v0 unsupported features instead of accepting them under `shape.valid.v1`.
- **Authority and witness wire snapshots**: Runtime optic tests now snapshot `CapabilityGrant`, `CapabilityPresentation`, `AdmissionTicket`, `LawWitness`, observer classes, permission actions, evidence kinds, and law verdict enum spellings.
- **Runtime optic invalid-operation assertions**: Runtime optic regression tests now assert structured operation lowering errors instead of matching error message substrings.
- **Runtime optic directive preservation**: Runtime optic artifacts now preserve directive records from the executable operation, nested selections, fragment spreads, fragment definitions, and inline fragments instead of only the root field.
- **Runtime optic payload aliases**: Payload codec shapes now use GraphQL response names, so aliases and repeated schema fields with distinct aliases are reflected in payload paths and artifact hashes.
- **Runtime optic payload requiredness**: Payload codec fields now respect nullable ancestors, preventing non-null children under nullable parents from being emitted as required response paths.
- **Runtime optic executable directive variables**: Runtime optic directive records now preserve variable-backed executable directive arguments, such as `@include(if: $flag)`, as canonical variable-reference JSON.
- **Optic artifact registry normalization**: The in-memory optic artifact registry now derives stored registration descriptors from artifact identity fields instead of trusting stale embedded descriptor data.
- **Optic registration descriptor integrity coverage**: The in-memory registry tests now assert operation id tampering is rejected alongside artifact hash, schema id, requirements digest, and missing artifact checks.

## [0.0.2] - 2026-05-09

### Fixed

- **Crates.io release clean-worktree recovery**: The release workflow now keeps GitHub Release scratch files in the runner temp directory so draft release preparation no longer dirties the checkout before `cargo xtask
publish-crates` enforces the real-publish clean-worktree guard.

## [0.0.1] - 2026-05-09

### Added

- **Crates.io alpha publishing metadata**: Prepared the Rust-native crates for a first `0.0.1` alpha publication: `wesley-core`, `wesley-emit-rust`, `wesley-emit-typescript`, and `wesley-cli`. The installable package is `wesley-cli`, which provides the `wesley` binary, because the bare `wesley` crate name is already occupied on crates.io.
- **Resilient crates.io alpha publish automation**: Added `cargo xtask publish-alpha`, which plans the alpha publish by default and can publish with `--execute` in dependency order while using `ninelives` retry policy to wait for crates.io index propagation between dependent crates.
- **Official GitHub Actions Rust release procedure**: Documented Wesley's tag-driven crates.io release policy and added release guards for version-tag alignment, tag-on-main validation, required crate package files, changelog coverage, version-linked backlog, dry-runs, and GitHub Actions-only publication.
- **Release package sanity and resumable publish flow**: Added strict official publish dry-run reporting, package file-set verification for every published crate, and idempotent publish execution that skips crate versions already visible in the crates.io index.
- **Release workflow publication ordering**: The crates.io release workflow now creates or reuses a draft GitHub Release before the first registry mutation, finalizes it only after crates.io visibility is verified, and treats open issues tied to the release by text, milestone, or label as blockers.
- **Release guard split and SemVer validation**: Added a pre-tag release prep guard for manifest, changelog, backlog, and package checks, retained the tag-specific release guard for GitHub Actions, and replaced the permissive hand-rolled version check with Rust SemVer parsing.
- **Native Rust schema and operation commands**: Added Rust-backed `wesley schema lower`, `wesley schema hash`, `wesley operation selections`, and `wesley operation directive-args` commands. The native CLI now exposes the `wesley-core` L1 lowering, registry-hash, operation-selection, and directive-argument primitives without going through the legacy Node entry point.
- **Rust-native docs check**: Added `cargo xtask docs-check` for markdown link validation, docs-truth manifest validation, and forbidden machine-local path detection. `cargo xtask preflight` now runs those checks before Rust tests and native CLI help.
- **Legacy Node migration map**: Added a command and package disposition map for retiring the historical Node CLI, generators, hosts, runtime packages, and evidence tooling on the path to a pure Rust Wesley.
- **Native schema diff**: Added Rust `SchemaDelta` extraction over L1 IR and exposed it as `wesley schema diff --old <path> --new <path>` with text, JSON, summary, breaking-only, and breaking-change exit-code modes.
- **Git-aware schema diff**: Added `wesley schema diff --schema <path>
--against <rev>` and `--base <rev>` so local edits can be compared against a schema's previous Git state without manually materializing an old file.
- **Native schema operation catalog**: Added `SchemaOperation` extraction from schema root `Query`, `Mutation`, and `Subscription` fields, preserving root arguments, result types, and generic directive JSON. Exposed it as `wesley schema operations --schema <path> --json` and covered it with a full jedit hot text runtime fixture.
- **Native operation binding emission**: Added Rust and TypeScript operation binding projection from `SchemaOperation` data. `wesley emit rust` now emits request structs, response aliases, and preserved directive metadata constants for root operations; `wesley emit typescript` now emits request interfaces, response aliases, operation metadata constants, and operation type aliases.
- **Native TypeScript emitter**: Added `crates/wesley-emit-typescript`, a structured TypeScript declaration AST/printer projection from Wesley L1 IR, and exposed it as `wesley emit typescript --schema <path> --out <path>`.
- **Native Rust emitter**: Added `crates/wesley-emit-rust`, a structured Rust item/type AST printer from Wesley L1 IR, plus `wesley emit rust --schema
<path> --out <path>` and a jedit-shaped hot text model fixture.

- **Holmes counterfactual provider capability seam**: Added `holmes.counterfactualProviders` to Wesley module capabilities, moved shared Node module-entry loading into `@wesley/runtime-node`, and taught `@wesley/holmes` to dispatch counterfactual analysis through loaded module providers. Generic Holmes now emits a typed unsupported report when no provider module is loaded.
- **pgTAP smoke tests for emitted ops** (#416): Three pgTAP test files replacing the skeleton `ops.pgtap.sql` — `ops-parameterless-view` (view + zero-arg function), `ops-parameterized-fn` (ILIKE filter with text param), and `ops-nested-lateral` (LATERAL join with nested jsonb arrays). CI seed data expanded with deterministic UUIDs (user, order, order items). CI workflow updated to apply `*.view.sql` alongside `*.fn.sql` and run all `*.pgtap.sql` files. EXPLAIN snapshots now cover all 4 ops. TAP output is now parsed for assertion failures so CI exits non-zero on test regressions. Negative-case and shape assertions added per CodeRabbit review feedback. CI seed step now reads `test/fixtures/postgres/03-seed.sql` directly instead of inlining a copy.
- **`graphql` dependency for `@wesley/cli`**: Added `graphql` as a direct dependency of `@wesley/cli` so that `.graphql` ops compilation works under pnpm's strict module resolution. Previously the dynamic `import('graphql')` in `generate.mjs` relied on transitive resolution through `@wesley/core`, which pnpm disallows.
- **QIR Dialect Abstraction** (`@wesley/core`): Introduced `SqlDialect` abstract interface and `PostgresDialect` implementation that extracts all PostgreSQL-specific rendering (jsonb functions, `@>` containment, `ILIKE`, `= ANY()`, `CREATE VIEW`/`CREATE FUNCTION` DDL) from `lowerToSQL.mjs` and `emit.mjs` into a pluggable dialect layer. Both modules now accept an optional `opts.dialect` parameter (defaulting to `PostgresDialect`) — existing behaviour is identical. This creates the seam for future MySQL/SQLite/CockroachDB backends without touching the dialect-neutral QIR core.
- **QirPlugin** (`@wesley/core`): `GeneratorPlugin` wrapper for the QIR ops pipeline. Wraps translate → lower → emit as a first-class transmutation participant with per-op evidence tracking. Passes `validatePlugin` contract and supports configurable dialect, schema, security, and search_path options.
- **CLI `.graphql` ops support**: `wesley generate --ops` now discovers and compiles `.graphql` operation files alongside `.op.json` files. GraphQL operations are translated via `TranslateEnv` + `translateOperation` into QIR plans and emitted as SQL views/functions. New `--ops-target` flag selects `postgres` (default) or `supabase` for auth variable compilation.
- **Example `.graphql` ops**: `example/ops/orders_by_user.graphql` (parameterized with nested items) and `example/ops/all_products.graphql` (parameterless).
- **QIR Translator** (`@wesley/core`): GraphQL operation documents → QIR query plans. `translateOperation(gql, env, options)` parses a GraphQL operation string and compiles it into a `QueryPlan` using the Wesley IR for schema introspection. Supports scalar projection, belongsTo (many:1) via LEFT JOIN with `JsonBuildObject`, hasMany (1:N) via LATERAL + `JsonAgg`, WHERE filters (eq/ne/lt/lte/gt/gte/ilike/isNull/isNotNull, AND/OR/NOT, EXISTS via some/none), ORDER BY, LIMIT/OFFSET, and auth variable compilation per target platform (Supabase `auth.uid()` vs vanilla PostgreSQL `current_setting`).
- **`TranslateEnv`** (`@wesley/core`): Schema introspection layer that wraps the Wesley IR and provides query-time lookups — `resolveTable`, `resolveColumn` (with GQL→PG type mapping), `resolveRelation` (belongsTo/hasMany detection via FK directives and naming heuristics), `pkField`, `rlsEnabled`, `tenantField`, and deterministic alias generation.

- **Master Roadmap (`ROADMAP.md`)**: Consolidated strategic roadmap that now acts as the single in-repo roadmap of record, with active backlog and execution tracking moved to GitHub Issues and Milestones. Maps the V2 phase model to workstreams, defines Alpha blockers, critical path (5 phases), and Go Public gate checklist. Includes progress snapshot from `meta/progress.json`, deferred/speculative items with provenance tags, completed milestone archive, and artifact map for planning documents.

### Changed

- **Rust core operation analysis boundary**: Replaced generic Wesley footprint checking APIs with operation selection resolution and directive argument extraction primitives. Echo-specific footprint honesty now belongs to Echo-owned tooling rather than the Wesley core API.

### Removed

- **Native `check-footprint` command**: Removed the root `wesley check-footprint` CLI surface and its JSON contract from the Wesley binary.

### Fixed

- **Git identity release guard**: Added collaborator-neutral preflight and Rust release guard checks that reject known fixture identities in repo-local Git config and the release `HEAD` author/committer metadata before publish prep can proceed.
- **Nested GraphQL list lowering and emission**: L1 type references now retain nested list wrapper depth, and the Rust and TypeScript emitters project nested GraphQL lists as nested vectors/arrays instead of flattening to one level.
- **Schema diff field arguments**: Schema delta now compares object and interface field arguments, including additions, removals, type changes, default changes, and directive changes, so required argument additions are reported as breaking.
- **Operation binding symbol collisions**: Rust and TypeScript operation emitters now include the root operation scope in generated request, response, metadata, and operation binding symbols so schemas can reuse field names across `Query`, `Mutation`, and `Subscription` without duplicate generated declarations.
- **PR readiness checks**: Fixed PR feedback failures by removing an unused fixture-generation import, replacing the CI-breaking docs link to a sibling checkout with repo-local wording, making the legacy CLI package test glob compatible with Node 20 runners, and preparing a passing SHIPME certificate fixture before the certificate workflow verifies it.
- **Docs link preflight and Rust package dry-runs**: The legacy Node docs link checker now ignores Rust `target/` build artifacts, matching the Rust-native docs check and preventing `cargo publish --dry-run` package trees from breaking later preflight runs.
- **Release documentation polish**: Crate README links now resolve from packaged crates, the release install example uses a version placeholder, and committed trailing whitespace from the release branch diff was removed.
- **Module runtime review hardening**: Isolated CLI command registration per invocation, rejected duplicate module command and compile-target names, preserved `file://` module specifiers in env parsing, failed loudly for missing explicit `WESLEY_CONFIG` paths, ignored disabled modules during module allowlist checks, froze normalized capability registry data, and made the front-door CLI docs guard hermetic.
- **Release dependency audit posture**: Added targeted pnpm overrides for vulnerable `brace-expansion`, `picomatch`, and `postcss` lockfile paths, and updated the root PostCSS range so `pnpm audit --json` reports zero vulnerabilities for the current workspace dependency graph.
- **Front-door CLI documentation drift**: Replaced the non-existent `pnpm wesley holmes dashboard` guide example with the real HOLMES package report command plus the static dashboard artifact path, and added a preflight guard that verifies `README.md` and `docs/GUIDE.md` only document registered `pnpm wesley <command>` examples.
- **Module-loading trust controls**: Added `WESLEY_DISABLE_MODULES=1` for no-module diagnostic runs and `WESLEY_MODULE_ALLOWLIST` for CI/client environments that must reject unapproved `wesley.config.mjs` and module imports before trusted Node extension code executes.
- **CodeRabbit PR review scope**: Added repo-owned CodeRabbit auto-review configuration so non-draft pull requests targeting any base branch are reviewed, not only PRs targeting the repository default branch.
- **Stale pre-commit realization guard**: Removed the package-manifest commit hook call and GitHub preflight workflow call to the deleted root `verify:realization` script. Generic Wesley no longer resurrects the old Continuum verifier during commits or PR checks; product-specific realization checks belong behind module capabilities.
- **Moriarty counterfactual module discovery**: Programmatic Moriarty prediction calls now forward their injected environment into counterfactual provider discovery, so `WESLEY_MODULES` and `WESLEY_CONFIG` work outside the CLI process environment too.
- **PR #472 Continuum review follow-up**: `witness-continuum` now rejects missing canonical Echo schema origins, verifies the Echo IR SDL hash, and reports malformed JSONL rows with line context. `bundle-echo` now reports malformed `ir.json` content clearly and only falls back to the workspace generator when `@wesley/generator-echo` is actually missing. The Continuum signposts, backlog packets, and retro verification docs were also tightened to fix canonical-path drift, define the public-surface matrix shape, and clean up wording inconsistencies raised during PR review.
- **SHIPME PR comment ordering**: The PR badge in `.github/workflows/cert-shipme.yml` now waits for the HOLMES suite comment for the current PR head SHA, checks the live HOLMES workflow state while polling, and fails explicitly if that comment never appears, so reviewers no longer see a SHIPME certificate badge race ahead of the current investigation summary or disappear silently behind a stale timeout.
- **PR #467 HOLMES comment workflow follow-up**: The PR comment job now checks out the repository before building the comment, the `pr-comment-cli` helper no longer depends on `commander` so it can run in the lightweight workflow job without installing package dependencies, and the comment summary cleanup now uses linear whitespace and trailing-period normalization that is pinned by direct Holmes comment tests. Successful HOLMES jobs also distinguish missing and invalid JSON report artifacts in the plain-English summary instead of blaming a `success` workflow status for unreadable reports. The expanded raw report sections now tell the same truth about missing markdown artifacts, and unavailable Watson or Moriarty reports now add explicit recovery steps to the suggested next actions list instead of failing silently.
- **PR #467 Holmes comment test hardening**: The Holmes PR comment regression tests now use case-insensitive word-boundary matching to keep unexplained score acronyms out of the visible summary, and the missing-report tempdir fixture test now has an explicit timeout so the suite fails fast instead of hanging on a stuck report loader.
- **PR #467 Holmes comment ownership guard**: The HOLMES PR comment workflow now updates only the marker-tagged `github-actions[bot]` comment, and it warns instead of overwriting legacy bot comments that merely contain the Holmes title text. This prevents the PR comment updater from clobbering unrelated bot comments such as CodeRabbit replies.
- **PR #467 Holmes next-action and status follow-up**: The Holmes PR comment builder now preserves at least one suggested action from Holmes, Watson, and Moriarty before truncating the visible list, so non-Holmes recovery steps do not disappear behind a Holmes-heavy action queue. Omitted workflow-status flags also no longer masquerade as unknown workflow failures when readable Holmes-suite artifacts are already present, and the regression is pinned by direct comment-builder tests.
- **PR #467 Holmes workflow and CLI hardening follow-up**: The SHIPME workflow now fails explicitly if no matching `wesley-holmes.yml` run appears after a bounded poll window and no longer double-filters runs by SHA after the API already scoped them. The Holmes PR comment CLI now imports without side effects, accepts both `--flag value` and `--flag=value` forms, and the shared test fixtures plus loader diagnostics now keep comment-builder tests reusable and easier to debug when report artifacts are malformed or unreadable.
- **PR #463 cert failure JSON assertions**: The HOLMES failure-path cert E2E tests now assert against the first JSON document emitted by `cert-verify
--json`, splitting presence and value checks for `holmesPassed`, `holmesVerdict`, `eligibleToShip`, and `reasons`, so missing fields and wrong values fail independently while staying robust when the command also emits the framework error envelope.
- **PR #463 HOLMES fixture and scoring follow-up**: The cert E2E HOLMES fixtures now share one parameterized builder, preserve the weak-evidence and strong-evidence profiles used by SHIPME coverage, include representative `testResults` payloads, and the scoring tests now pin both sides of index coverage semantics with clearer scenario names and an explicit “indexed but uncovered” regression.
- **HOLMES workflow schema selection and SHIPME cert fixture**: The HOLMES CI workflow now honors `HOLMES_SCHEMA` before falling back to repository-wide GraphQL discovery, TCI now treats “no indexed fields” as a fully covered performance obligation instead of an automatic miss, and the SHIPME workflow now exercises a clean schema fixture that can honestly clear HOLMES before certificate verification.
- **HOLMES-backed SHIPME certification**: The certificate workflow now emits a real Wesley bundle before running HOLMES, `cert-create` builds HOLMES summaries from bundle-embedded scores instead of requiring a separate `scores.json`, `cert-verify` reports normalized HOLMES verdicts, and the HOLMES workflow jobs now declare the generated bundle/schema dependency explicitly.
- **SHIPME PR comment matching**: Hardened the certificate workflow to anchor bot comments with a stable HTML marker, paginate comment lookup, and target `github-actions[bot]` explicitly before updating an existing PR comment.
- **`@wesley/core` npm lockfile drift**: Regenerated `packages/wesley-core/package-lock.json` so the npm lockfile now matches the `@supabase/pg-parser` `^0.1.7` dependency declared in `package.json`.
- **Website TipTap content sync**: Removed the unsupported `preserveCursor` option from the `RichEditor` `setContent()` call and added a regression test so future TipTap bumps do not silently reintroduce the unsupported API usage.

### Removed

- **Built-in Holmes `git-warp` provider**: Removed direct `@git-stunts/*` dependencies and `git-warp` provider defaults from `@wesley/holmes`; product counterfactual providers now belong in external modules.
- **QIR duck-typing fallbacks (SR-m2)**: Removed 3 duck-typing fallbacks from `renderExpr` and 1 from `renderRelation` in `lowerToSQL.mjs`. Objects without explicit `kind` tags now throw `Unsupported expr kind` / `Unsupported relation
kind` instead of being silently accepted via structural duck-typing. All current callers already use proper `Nodes.mjs` constructors — no behavioral change for well-formed input.

### Refactored

- **`guessPrimaryKeyRef`**: Uses `new ColumnRef(alias, 'id')` constructor instead of a raw object literal, consistent with the rest of the QIR codebase.

- **`unwrapType`**: extracted from three inline copies in `generator-echo` (`index.mjs`, `emitWasmAbiCodec.mjs`, `emitWasmAbiCodecTs.mjs`) into shared `src/graphql-utils.mjs` with 7 dedicated tests

### Added

#### WASM ABI Codec Generation

- **`emitWasmAbiCodec`**: Generates `wasm_abi_codec.generated.rs` with deterministic binary encode/decode for all Echo WASM FFI response types (`DispatchResponse`, `HeadInfo`, `StepResponse`, `ChannelData`, `DrainResponse`, `RegistryInfo`, `AbiError`), plus binary envelope helpers (`encode_ok`, `encode_err`, `decode_envelope`) — replaces CBOR encoding at the WASM boundary
- **`emitWasmAbiCodecTs`**: Generates matching `wasm_abi_codec.generated.ts` with TypeScript encode/decode functions (byte-identical wire format to Rust), `AbiResult<T>` discriminated union, `decodeEnvelope` generic decoder, and per-response-type convenience envelope decoders
- **`schemas/echo-wasm-abi.graphql`**: Canonical GraphQL schema defining WASM ABI response types with custom scalars (`Hash32`, `Bytes`, `U32`, `U64`)
- **Custom ABI scalar wire formats**: `Hash32` encodes as raw 32 bytes (no length prefix — fixed-size BLAKE3 hashes), `Bytes` as u32 LE length-prefixed blob, `U32`/`U64` as unsigned little-endian integers
- **Envelope wire format**: Success `[0x01][payload...]`, Error `[0x00][u32 LE code][u32 LE msg_len][UTF-8 msg...]`
- 53 tests (30 Rust codec, 23 TypeScript codec) covering struct generation, scalar encoding, envelope functions, optional/nested/list field handling, schema drift, and integration

### Fixed

- **Rust codec `decode_raw_le_at`**: offset parameter now correctly uses `&mut` instead of by-value, matching the mutable-offset convention used by all other decode helpers
- **`InvalidEnvelopeTag`** error variant added to Rust `AbiError` enum for exhaustive envelope tag matching
- **`toSnakeCase`** now correctly handles consecutive capitals (e.g. `schemaSha256Hex` → `schema_sha256_hex` instead of `schema_sh_a256_hex`)
- **TS codec**: removed redundant `| undefined` from optional interface properties (the `?` modifier already implies `undefined`)
- **TS codec `_encodeOption`**: signature changed from `T | null | undefined` to `T | null` for consistency with interface types
- **Shared SDL fixture**: test suites now import from a single canonical `test/fixtures/wasm-abi-sdl.mjs` to prevent schema drift between Rust and TS codec tests

### Changed

- **`CONTRACT_VERSION`** bumped from `1.1.0` to `1.2.0` — reflects new WASM ABI codec artifact files (`wasm_abi_codec.generated.rs`, `wasm_abi_codec.generated.ts`)
- **`EchoPlugin.plan()`** now declares 10 potential artifacts (was 8)

#### Other

- `@wesley/test-fixtures` package with shared test schema builders (`simpleUser`, `userWithProfile`, `multiTenant`, `ecommerce`, `allDataTypes`, `empty`, `circularForeignKeys`), re-exported `MockDatabase`, `testFixtures`, `dbAssert`, and property-testing utilities for cross-package use.
- CLI command auto-discovery in `program.mjs` — new commands are registered automatically by dropping a `.mjs` file in `commands/` without editing any registration file (fixes Open/Closed principle violation).

### Changed

- `ConcurrentSafetyError`, `BackpressureError`, and `SafetyValidationError` now extend `WesleyError` instead of bare `Error`, unifying the error hierarchy under a single base class with `code` + `meta` semantics. Backward-compatible: `.context` / `.details` properties preserved.

### Removed

- Dead duplicate generators in `wesley-generator-supabase`: `repair.mjs`, `trigger.mjs`, `rollback.mjs` (byte-for-byte copies of the canonical files in `wesley-core/src/domain/generators/`, never imported or exported).

### Fixed

- `backpressure-controller.test.mjs` and `concurrent-safety-analyzer.test.mjs` imported nonexistent underscore-prefixed exports (`_BackpressureActivated`, `_ConcurrentAnalysisStarted`, etc.) — corrected to match actual export names.

### Changed

- **License**: Standardized all `package.json` files to `Apache-2.0`, matching the project's `LICENSE` file. Removed appended MIND-UCAL text from `LICENSE`. Added `NOTICE` file per Apache 2.0 requirements.
- **IR**: `GraphQLAdapter.parseSDL()` now emits the `WesleyIR.schema.ts` shape: structured `FieldType` objects (`{ base, isList, listItemNullable }`), structured `TableDirectives`/`FieldDirectives`, top-level `version`, `metadata`, `enums`, `scalars`, `relationships`, and `table.fields` (not `columns`). The backward-compat shim (`table.columns`, `table.primaryKey`, `table.foreignKeys`, `table.tenantBy`) has been removed — all consumers now use the new shape directly.

### Removed

- **IR**: Backward-compat shim properties (`table.columns`, `table.primaryKey`, `table.foreignKeys`, `table.tenantBy`) removed from `GraphQLAdapter`, `BrowserParserPort`, and `ir.schema.json`. Legacy helper methods (`applyBackwardCompatShim`, `mapGraphQLTypeToPostgreSQL_fromFieldType`, `gqlScalarToPostgreSQL`, `flattenFieldDirectives`) deleted.

### Added

- **Transmutations architecture spec**: Design doc at `docs/architecture/transmutations.md` covering source-to-generator mappings, per-element evidence tracking, contextual HOLMES scoring, and Moriarty dual-layer prediction (Phase 0–6).
- **`WesleyError` base class** (`@wesley/core`): Structured error with `code`, `meta`, and optional `cause` (forwarded to native ES2022 `Error.cause` chain). `OpsError` and `PluginError` extend it. Replaces ad-hoc `e.code =` patterns.
- **`TransmutationRunner`** (`@wesley/core`): Unified orchestrator merging `GenerationPipeline` and `PluginRunner`. Named transmutations, per-element evidence collection, evidence merging, and `buildTaskGraph()` DAG descriptor.
- **`irToSchema` in core**: Adapter moved from CLI into `@wesley/core`. CLI re-exports.

- **Exit code registry** (`@wesley/core`): `ExitCodes.mjs` is the single source of truth for error-code → exit-code mappings. `exitCodeFor()`, `isRegistered()`, and `getRegistry()` exported from `@wesley/core/domain/ExitCodes`. Both `WesleyCommand.exitCodeFor()` and the legacy `utils.exitCodeFor()` now delegate to the core registry instead of maintaining independent switch/map copies.
- **`validateGenerateResult()` port function** (`@wesley/core`): Extracted inline generate-result validation from `PluginRunner` and `TransmutationRunner` into a reusable port function in `GeneratorPlugin.mjs`, following the `validatePlan()` pattern. Validates both legacy `Record<string, content>` and transmutation-aware `{ files, evidence }` shapes, returning a normalized `{ artifacts, evidence }` object. WPLY003 errors are thrown consistently via the port.

### Fixed

- **`up.mjs` migration helpers**: Eliminated diverged local copies of `buildAdditivePlan`, `explainPlan`, `lockFor`, and `emitMigrations` in favor of the shared `_migration-plan.mjs` module. The local copies had silently diverged, introducing 4 bugs:
  1. Index dedup ignored USING method — two indexes on the same fields with different methods (btree vs gin) were silently skipped.
  2. Falsy default coercion — `lockFor` used truthiness check instead of `!= null`, so defaults of `0`, `false`, `''` triggered ACCESS EXCLUSIVE instead of SHARE ROW EXCLUSIVE.
  3. NOT NULL / DEFAULT coupling — DEFAULT was only emitted when the column was also NOT NULL, and NOT NULL was never emitted at all.
  4. No SQL injection guards — shared module validates `s.type`, `s.using`, and `s.default` against safe regexes; local copies had zero validation.
- **`TransmutationRunner`**: Full null-safety at plugin return shape boundaries. `files` validated as non-null, non-array object; `evidence` validated as non-null, non-array object; evidence entries with missing/invalid `.artifacts` silently skipped instead of throwing. All invalid shapes produce structured `WPLY003` errors that respect best-effort mode.
- **Ops manifest validation**: `OpsError` wrapping now reads AJV errors from `e.meta.errors` (where `assertValid` puts them) instead of `e.errors`.
- **Exit code mappings**: Added 11 missing error codes (`DIRTY_WORKTREE`, `CERT_INVALID`, `EEXIST`, `EARGS`, `EUSAGE`, `ERR_MISSING_ARGUMENT`, `NO_DSN`, `REALM_FAILED`, `OPS_MANIFEST_INVALID`, `INVALID_TARGET`, `TTD_COMPILE_FAILED`) so CLI exits with stable, semantic exit codes.
- **`TransmutationRunner`**: Validate phase correctly labeled `'validate'` (was `'init'`). `generateRunId` pads to consistent 6-char suffix. `evidenceMap.toJSON()` serialized once. `structuredClone` replaces `JSON.parse(JSON.stringify(...))` for config cloning. Plugin evidence `errors` and `warnings` forwarded to `EvidenceMap`.
- **`irToSchema`**: Preserves `listItemNullable` → `itemNonNull` on `Field` construction (was silently dropped, widening `[T!]` to `[T]`).
- **`assertCleanGit` wrappers**: Removed redundant try/catch in `generate.mjs` and `plan.mjs` since `assertCleanGit` now throws `WesleyError` directly.
- **CLI**: Named exports standardized across all 19 command files (removed `export default`).
- **CLI**: Revived `models`, `typescript` (alias `ts`), and `zod` commands, wired to existing generators in `@wesley/generator-js`:
  - `wesley models --schema <file> --target ts|js --out-dir <dir>`
  - `wesley typescript --schema <file> [--out-file <file>]`
  - `wesley zod --schema <file> [--out-file <file>]`
- **CLI framework**: `irToSchema` adapter bridging parser IR to core domain `Schema`/`Table`/`Field` objects for TypeScript and Zod generators.

### Fixed

- `GeneratorCommand` and `FileOutputGeneratorCommand` constructors now accept DI context as first argument, matching `WesleyCommand`.

### Removed

- **host-node**: Removed public `MigrationDiffEngine` export from `index.mjs`. The internal stub in `adapters/index.mjs` is unchanged.

### Security

- **S:** Resolved 15 GitHub dependabot alerts (11 high, 4 moderate) — bumped `@playwright/test` 1.49→1.58.2 (SSL cert verification), `dependency-cruiser` 17.1→17.3.8, `ajv` ^8.12→^8.18 in `@wesley/cli` (ReDoS); added pnpm overrides for transitive `minimatch` (ReDoS), `js-yaml` (prototype pollution), `markdown-it` (ReDoS)

### Fixed

- **F:** Per-op `ResultSchema` now wraps list result types with `z.array()` and nullable results with `.optional()` — previously `buildOpsFromSDL` dropped `list`/`required` metadata from result types, causing e.g. `listUsers: [User!]!` to generate `ListUsersResultSchema = UserSchema` instead of `z.array(UserSchema)`
- **F:** Generated `parseViewOps` now throws on trailing garbage bytes (1–7 bytes after the last complete envelope) instead of silently accepting them — critical for deterministic replay and envelope integrity
- **F:** Client/pump integration tests now `eval` the actual generated `parseViewOps`/`createPump` functions instead of reimplementing parsing logic inline, ensuring regressions in generated client behavior are caught
- **F:** `EchoPlugin.plan()` now declares all 8 potential artifacts (was missing conditional Rust/TS codecs, joins, guarded views)
- **F:** `emitOps.mjs` `findOpId(name)` aligned to two-arg `findOpId(kind, name)` matching `emitClient.mjs` — one-arg form could collide when a Query and Mutation share the same field name
- **F:** `evidenceMap.record()` for field source locations moved inside `buildTable` field loop (was misplaced at module scope) — fixes #337
- **F:** `sanitizeGraphQL()` in Node host aligned with browser runtime — BOM and null byte stripping now use identical char-code logic instead of regex with embedded control characters

### Added

#### Utility Helpers

- **A:** `mustFind()` and `mustMatch()` guard helpers in `@wesley/core` — centralise the recurring find-or-throw and match-or-throw pattern

#### Ops DSL

- **A:** `schemas/op.schema.json` — JSON Schema for `*.op.json` ops DSL (filters, joins, lists, params)
- **A:** `packages/wesley-core/src/domain/qir/op.schema.mjs` — ESM companion for runtime Ajv validation, re-exported from `qir/index.mjs`
- **A:** `example/ops/all_products.op.json` — example op fixture
- **A:** `scripts/dev/setup-bats-plugins.sh` — pinned installer for bats test plugins (bats-support, bats-assert, bats-file)

#### Infrastructure

- **A:** Docker Compose fixture + `scripts/smoke/postgres-fixture.sh` for Postgres fixture smoke tests (`pnpm run smoke:postgres-fixture`)

#### WES — Documentation & Compatibility

- **A:** Updated `README.md` for `@wesley/generator-echo` — documents one-pass profile, full artifact list, client/pump API, contract versioning, plugin usage
- **A:** Updated `README.md` for `@wesley/generator-vue` — documents unified `VuePlugin` entrypoint, legacy function API
- **A:** Updated `docs/specs/echo-ir-v2.md` — documents `contract_version` field, type/op ordering rules, version bump policy

#### WES-005 — Unify generator-vue Ownership/Entrypoint

- **A:** `VuePlugin` class implementing `GeneratorPlugin` contract — canonical unified entrypoint
- **A:** Package exports `./plugin` subpath for plugin-based invocation
- **A:** Vue plugin test suite (`vue-plugin.test.mjs`) with 12 tests covering contract, lifecycle, capabilities, and backward compatibility

### Changed

- **C:** `CONTRACT_VERSION` bumped from `1.0.0` to `1.1.0` — reflects `KIND:name` keyed `OP_INDEX` and two-arg `findOpId(kind, name)` in generated artifacts
- **C:** Legacy `generateVue()` function remains available but documented as non-primary path

#### WES-004 — One-Pass App Codegen Profile (schema → IR/Rust/TS)

- **A:** `profile` metadata in `generateEcho()` output describing artifact sets (IR, TS, Rust targets)
- **A:** Types sorted alphabetically in IR for deterministic output independent of SDL declaration order
- **A:** One-pass profile test suite (`one-pass-profile.test.mjs`) with 15 tests covering atomic generation, cross-artifact parity, no-duplicate-transform verification, and performance baseline

#### WES-003 — Artifact Contract Versioning + Deterministic Output Tests

- **A:** `contract_version` (semver) field added to IR, `ops.generated.ts`, and `client.generated.ts` HANDSHAKE
- **A:** Types in IR now sorted alphabetically for ordering stability across SDL variations
- **A:** Contract determinism test suite (`contract-determinism.test.mjs`) with 22 tests covering byte-for-byte stability, ordering, edge cases, and version bump policy
- **A:** Version bump policy codified in tests (major/minor/patch rules)

#### WES-002 — Integration-Ready TS Runtime Client/Pump

- **A:** Complete `emitClient.mjs` rewrite — generates self-contained TypeScript client with typed dispatch/query APIs
- **A:** Canonical pump loop (`createPump`) for view-op envelope parsing and routing
- **A:** `parseViewOps` for binary envelope decoding (u32le op_id + u32le length + payload)
- **A:** `HANDSHAKE` constants exported for registry handshake / integration gates
- **A:** `DiagnosticsChannel` interface for unknown op / decode error surfacing
- **A:** Client/pump test suite (`client-pump.test.mjs`) with 22 tests covering compilation, dispatch, query, pump routing, and edge cases

#### WES-001 — Per-Op Var/Result Schema Wiring

- **A:** `emitSchemas.mjs` now generates `VarsSchema` and `ResultSchema` for every operation in the ops catalog
- **A:** `OP_SCHEMAS` registry map exported for runtime op-to-schema lookup
- **A:** TTD `ts-zod.mjs` now emits per-op result schemas alongside existing args schemas
- **A:** Schema completeness test suite (`schema-completeness.test.mjs`) with 11 tests covering completeness, edge cases, and ordering stability

#### Alpha Playground — Browser-Based "Try Wesley"

- **A:** `/try` route, TryNow page, workspace state, file tree UI, Tiptap-based schema editor with GraphQL highlighting
- **B:** `compileSchemaInBrowser()` API in `@wesley/host-browser` — regex-based parser, in-memory pipeline, SQL migration generation
- **C:** PGLite integration — `DbSession` with `applyMigrations`/`reset`/`query` (100-row limit), `FakeDbSession` for tests, `DatabasePanel` with table view and schema inspector
- **D1.1a:** Centralized error panel for compile, migration, query, and DB init errors
- **D1.1b:** "Reset Playground" with confirmation modal (resets schemas, DB, compile state)
- **D2.1b:** `docs/guides/browser-playground.md` architecture guide
- **D2.2:** CI test step added to `wesley-website.yml` workflow; deploy gated to push-to-main only
- 10 TryNow component tests (incl. individual error dismissal), 5 PGLite integration tests, 4 FakeDbSession regression tests
- Stable error IDs (monotonic counter) for race-free individual error dismissal
- Per-error dismiss for compile errors (no longer resets `lastSuccess`)
- Guard against false "success" when no `migrations.sql` in compiled output
- DDL detection regex uses word boundaries to avoid false triggers
- `PlaygroundNavbar` handleSelect fallback to no-op prevents TypeError
- Fixed `PlaygroundNavbar` crash when tutorial props are absent
- `wesley-website` bumped to v0.1.0
- ROADMAP-ALPHA.md marked 343/343 complete (100%)

#### E0 — Plugin Pipeline Stabilization

- **E0.1:** `GeneratorPlugin` contract with `apiVersion`, error isolation (WPLY001–004), `--best-effort` mode, per-plugin status summary, `PluginRunner` orchestrator with frozen context
- **E0.1:** `ArtifactWriter` with overwrite detection, conflict reporting, atomic writes via temp staging, dry-run support
- **E0.2:** Plugin discovery and registration via `wesley.config.mjs` `generators` array (`package`, `config`, `enabled` fields)
- **E0.2:** `ConfigValidator` with `experimental` flag support (`irV2`, `rawLe`, `join`) and unknown-flag warnings
- **E0.3:** `testGenerator(plugin, sdl, config?)` test harness with `testGeneratorPlan()` and `expectArtifact()` assertion helpers
- **E0.4:** Generator plugin authoring guide (`docs/guides/generator-plugins.md`)
- **E0.5:** `wesley doctor` CLI command — checks Node version, config, plugins, crypto, experimental flags; `--format json`

#### E1 — Boundary Grammar & Schema Hash Pinning

- **E1.1:** `canonicalize(sdl)` — deterministic AST serialization with lexicographic sorting, `extend type` folding, NFC normalization
- **E1.2:** `schemaHash(sdl)` — SHA-256 of canonical AST bytes, 64-char lowercase hex
- **E1.3:** `registryHash(obj)` and `canonicalizeJSON(obj)` — deterministic registry blob hashing
- **E1.4:** `computeHashChain()` — full provenance: `sdl_hash → schema_hash → ir_hash → registry_hash → bundle_hash`
- **E1.5:** `echo-ir/v2` format — `schema_hash`, `registry_hash`, `hash_chain`, per-type `type_id`/`layout_hash`, per-field `join`
- **E1.6:** `computeDelta(oldSDL, newSDL)` — machine-readable schema diff with breaking change detection
- **E1.7:** `wesley diff` CLI — `--format text|json|summary`, `--breaking-only`, `--exit-code`

#### E2a — Canonical Encodings

- **E2a.1:** `emitRawLeCodec` — generates `raw_le_codec.generated.rs` with per-type `encode_raw_le`/`decode_raw_le`, `DecodeError` enum, alphabetical field order, LE numerics, NaN canonicalization (`0x7FC00000`), `Option<T>` prefix tags, length-prefixed strings
- **E2a.2:** `emitRawLeTsCodec` — generates `raw_le_codec.generated.ts` with browser-safe `DataView`/`Uint8Array` encode/decode, byte-identical to Rust, TypeScript interfaces for all types
- **E2a.3:** `computeLayoutHash(type, typeIndex)` — stable per-type layout descriptor → SHA-256, integrated into `echo-ir/v2` as `layout_hash` per type

#### E2b — Core Type Schemas

- **E2b.1:** Echo core storage types in Wesley SDL (`schemas/echo-core-types.graphql`): `WorldlineTickPatchV1`, `SnapshotManifest`, `ClaimRecord`, `PrivateAtomRefV1`, `OpaqueRefV1`, `FieldPatch`

#### E2c — Guarded Views

- **E2c.1:** `emitGuardedViews` — generates `guarded_views.generated.rs` with per-rule `ReadView`/`WriteView` structs from `@wes_view` directive, `from_full` and `apply_write` methods

#### E2d — Cross-Platform Determinism

- **E2d.1:** Golden vector test suite — 44 checked-in JSON vectors across 12 fixture files (Boolean, Int, Float, String, ID, List, Option, Enum, nested objects, multi-field, optional list, privacy types) with reference encoder harness

#### E3 — @wes_join Directive

- **E3.1:** `@wes_join(strategy: "union"|"max"|"lww")` directive parsing and validation
- **E3.2:** Rust `JoinFn` trait codegen — `emitJoinImpls()` generates `impl JoinFn` with per-field lattice calls, `has_join` per-type IR metadata
- **E3.3:** Join directive documentation (`docs/guides/wes-join-directive.md`)

#### E4 — Privacy Types

- **E4.1:** Privacy type canonical encoding verification — 28 tests for `ClaimRecord`, `PrivateAtomRefV1`, `OpaqueRefV1` round-trip encoding, Rust codegen field order, optional field handling

#### Previous (pre-Echo roadmap)

- Generators: `@wesley/generator-vue` minimal TS type emission (enums + interfaces)
- Generators: hardened `@wesley/generator-echo` with explicit SDL validation and package README
- Generators: ops helpers tests (`ops.generated.ts`) for ops-catalog wiring
- Core (QIR): `lowerToSQL` for SELECT/JOIN/LATERAL/ORDER BY/LIMIT/OFFSET
- Core (QIR): `emitView` and `emitFunction` (RETURNS SETOF jsonb)
- Tests: unit + snapshot tests for lowering and emission
- Docs: `docs/guides/qir-ops.md`; PR template and CODEOWNERS
- CI: Ubuntu-only CLI matrix; stabilized architecture-boundaries workflow

### Changed

#### PR Self-Review (qir/phase-c)

- **Cursor encoding**: Use `charCodeAt()` instead of `codePointAt()` for Latin1 binary string decoding (atob output is always 0-255)
- **Lock-level readability**: Break dense `add_column` lock ternary into named boolean (`canAvoidRewrite`) with multi-line conditional; also fixes `step.default` truthy check (`0`/`''` are valid defaults)
- **ESLint flat config**: Migrate from legacy `.eslintrc.json` to `eslint.config.js` for ESLint 9 compatibility; install missing `eslint-plugin-promise`; fix all 612 pre-existing lint errors across the codebase
- **Pre-commit hook**: Add lint enforcement guard to `.githooks/pre-commit` (skippable via `WESLEY_SKIP_LINT_HOOK=1`)

#### Other

- `generator-echo` now emits `echo-ir/v2` (was `echo-ir/v1`)
- `schema_sha256` in IR uses canonical AST hash (was raw SDL hash)
- **CR-13/14/20/21:** `docs/guides/qir-ops.md` — remove stale "Discovery Modes (planned)" section, add `version` field to registry example, update shipped features to present tense, prune shipped roadmap bullets
- **CR-32:** `docs/spec/ir-family-spec.md` — replace `\n` with `<br/>` in Mermaid node labels so line breaks render correctly
- **CR-17:** `docs/spec/ir-family.md` — add `## ` heading markers to Cross-references, Versioning, Validation, and Envelope sections
- **CR-18:** `docs/spec/qir.md` — insert blank lines after all `##` headings for consistent markdown formatting
- **CR-19:** `docs/spec/qir.md` — add `distinctOn?` field to QueryPlan Top Level section
- **CR-28:** Add cross-reference blockquotes linking `ir-family.md` and `ir-family-spec.md`
- **CR-29:** `docs/README.md` — add IR Family Overview, IR Family Specification, and QIR Specification links under Core Concepts

### Fixed

#### PR Self-Review (qir/phase-c)

- **Double JSON output**: Commands that write their own JSON (cert-verify, cert-create, plan, rehearse, up) no longer trigger the framework's duplicate JSON wrapper, fixing `jq` pipeline breakage and cert-e2e test failures
- **SHIPME.md marker ordering**: `extractJsonBlock()` now throws a descriptive error instead of returning null when certificate markers are present but out of order
- **SQL comment injection**: `emitMigrations()` quotes table names in SQL comments using the same `q()` function used for all other identifiers
- **Param index lookup**: `lowerToSQL` uses nullish coalescing (`??`) instead of `||` for parameter index lookups, preventing index `0` from being swallowed
- **Missing imports**: Fixed `CompilerError` import in inprocess-compiler, `ev1` typo in compiler-inprocess, removed unreachable code in GraphQLAdapter

#### QIR Phase C — Self-Code Review (PR #392)

- **C1:** `Predicate.isNull()`/`isNotNull()` now emit `{ kind: 'Compare', op: 'isNull' }` matching `lowerToSQL` expectations (was runtime crash)
- **C2:** Validate `ParamRef.typeHint` against safe-type regex to prevent SQL injection
- **C3:** Validate `Literal.type` against safe-type regex to prevent SQL injection
- **C4:** Validate ORDER BY `nulls` to `'first'`|`'last'` only (was injectable)
- **C5:** `cert-sign` canonicalizes with `{ ...json, signatures: [] }` to match `cert-verify`, fixing multi-signature verification
- **M1:** `qir` subcommand `.action()` handlers merge parent program opts (`--verbose`, `--quiet`, `--json`)
- **M2:** `validateRealm` in rehearse error path wrapped in try/catch to prevent masking original error
- **M3:** Migration SQL emission validates `s.type`, `s.using`, `s.default` against safe regexes
- **M4:** `LIMIT`/`OFFSET` validated as finite non-negative numbers (was emitting `NaN`)
- **M5:** `Cursor.mjs` exported from barrel `index.mjs`
- **M6:** `Cursor.mjs` uses `btoa`/`atob` instead of `Buffer` for browser compatibility
- **M7:** `ir-family-spec.md` references correct `plan-report.schema.json`
- **M8:** `ParamCollector` throws on unrecognized predicate kinds (defense-in-depth)
- **m1:** `generate.mjs` uses local `logger` instead of `this.ctx.logger` for ops registry validation
- **m2:** `cert-sign.mjs` and `cert-verify.mjs` use `fs.read()` to match host adapter contract
- **m3:** `generate.mjs` uses `this.ctx.env` and `this.ctx.shell` instead of `process.env`/`globalThis`
- **m4:** Extract shared migration helpers to `_migration-plan.mjs` (eliminates duplication)
- **m5:** `emit.mjs` delegates to shared `sanitizeIdentBase` from `identifiers.mjs`
- **m6:** `decodeCursor` strips `__proto__`/`constructor` keys after `JSON.parse`
- **m7–m9:** Documentation uses present tense for shipped schemas; correct bats test paths
- **m10–m11:** Remove dead `DistinctOn`, `Cast`, `CaseWhen` branches from `ParamCollector`
- **n1:** Remove pointless `catch (e) { throw e }` in `cert-verify.mjs`
- **n2:** Bats tests use robust `setup()` with `ROOT_DIR`/`CLI` pattern and `WESLEY_REPO_ROOT`
- **n3:** `renderJsonAgg` passes `opts` to `renderOrderBy`
- **n4:** Moot — the private RESERVED set in `emit.mjs` was removed when `sanitizeIdentBase` was consolidated (see m5)
- **n5:** Remove trivial `escIdent` wrapper; use `renderIdent` directly
- **n6:** `qir-envelope-schema.bats` removes redundant `export` (keeps `env` prefix)
- **n7:** `plan-report.schema.json` removes redundant `additionalProperties: true`
- **CR-22:** `plan-report.schema.json` — add `additionalProperties: false` to Phase items, Mapping items, and Radar object (Step/StepWithLock intentionally omitted due to `allOf` + draft-07 interaction)
- **CR-23:** `shipme.schema.json` — normalize `$ref` from absolute URL to relative path (`realm.schema.json#`)
- **CR-30:** Strip extra trailing newlines from JSON schema files (`qir`, `ir-envelope`, `ir`, `ops-manifest`, `ops-registry`, `realm`); add missing trailing newline to `evidence-map`
- **CR-35:** `qir.schema.json` — simplify `Literal.value` from verbose `oneOf` (6 JSON types) to equivalent `{}`
- **CR-16:** `assertCleanGit` prefers async `shell.exec()` over awaiting synchronous `execSync`
- **CR-34:** `lockFor` in `_migration-plan.mjs` — add clarifying comment explaining PG 11+ ADD COLUMN lock behavior

#### ESLint Fixes — Promise, Async, and Misc Rules

- Fix `promise/param-names` in `BatchOptimizer.mjs` and `TasksSlapsBridge.mjs` — rename unused resolve parameter from `_` to `_resolve`
- Fix `promise/always-return` in `ErrorRecovery.mjs` and `DocumentationGenerator.mjs` — add `return undefined` in `.then()` callbacks
- Fix `no-async-promise-executor` in `AdvisoryLockManager.mjs` — replace async executor with `Promise.resolve().then()` chain
- Fix `no-constant-binary-expression` in `StandardSanitizer.mjs` — remove redundant constant `\`SET ${nextTok}\``on left side of`&&`
- Fix `no-return-await` in `sql-executor.test.mjs` — remove redundant `await` from `return await`
- Fix `no-control-regex` in `createNodeRuntime.mjs` — add `eslint-disable-next-line` comment for intentional null byte detection

#### QIR Phase C — Self-Review Round 3

- **SR-M1:** `lowerToSQL` LIMIT/OFFSET now requires integer values (`Number.isInteger`) — fractional values like `5.5` are rejected instead of producing invalid SQL
- **SR-M2:** `renderLiteral` rejects `NaN` and `Infinity` number values — previously emitted as bare `NaN`/`Infinity` SQL tokens
- **SR-M3:** DISTINCT ON prefix logic rewritten — removes matching entries from orderBy first, then prepends in distinctOn order (preserves user direction/nulls); prevents duplicate ORDER BY entries when user orderBy has the same expressions in a different order
- **SR-M4:** `encodeCursor`/`decodeCursor` use TextEncoder/TextDecoder pipeline for UTF-8-safe base64 — previously crashed on multi-byte Unicode (emoji, CJK) via Latin1-only `btoa`
- **SR-M5:** `emitMigrations` emits `DEFAULT` for any column with a default value and `NOT NULL` for non-nullable columns — previously only emitted `DEFAULT` when `nullable === false`, silently dropping defaults on nullable columns
- **SR-M6:** Migration `DEFAULT` validation switched from denylist regex to strict allowlist (`SAFE_DEFAULT_RE`) — accepts numeric literals, booleans, bare function calls (`now()`), and single-quoted strings only
- **SR-M7:** `loadMoriartyHistory` receives env via parameter — removed direct `process.env` access for `WESLEY_BASE_REF`, `GITHUB_BASE_REF`, `WESLEY_DEFAULT_BRANCH`, `GITHUB_DEFAULT_BRANCH`
- **SR-M8:** `loadMoriartyHistory` receives logger via parameter — replaced four `console.warn` calls with injected `logger.warn`
- **SR-M9:** `plan.mjs` `assertCleanGit` accepts `shell` parameter from `this.ctx.shell` and uses async `shell.exec()` — removed `globalThis` access and synchronous `execSync`
- **SR-M10:** `schemaValidator.mjs` `loadSchemaFile` prefers `ctx.cwd?.()` over bare `process.cwd()` fallback; added `await` on import.meta.url fallback path; added directory math comment
- **SR-M11:** Document mixed JSON Schema drafts (draft 2020-12 vs draft-07) in `docs/spec/ir-family-spec.md`
- **SR-M12:** `plan-report.schema.json` adds `additionalProperties: false` to `plan`, `explain`, and root objects; adds `description` to `Step` definition explaining why `additionalProperties` is intentionally omitted (draft-07 `allOf` constraint)
- **SR-M13:** `realm-schema.bats` test renamed from "validates against realm.schema.json" to "emits plan-report shape" — dry-run output is plan-report, not realm; added `mapping` and `radar` key assertions
- **SR-m2:** `renderExpr` duck-typing fallbacks marked as backward-compat shims; logged to `.claude/bad_code.md`
- **SR-m3:** `identifiers.mjs` RESERVED set updated to PostgreSQL 16 — added `alter`, `any`, `cast`, `drop`, `grant`, `index`, `revoke`, `set`, `trigger`, `window`, `with`
- **SR-m9:** `cert-sign.mjs` uses `TextEncoder` for UTF-8 data signing instead of `Buffer.from()`
- **SR-m13:** `generate.mjs` repo root resolution prefers `ctx.cwd?.()` over bare `process.cwd()` fallback
- **SR-m14:** `generate.mjs` registry read uses `String()` instead of `.toString('utf8')` for host-adapter compatibility
- **SR-m15:** `generate.mjs` ops registry and entry `schema` fields use `normalizedSchema` (lowercased) to match emitted SQL
- **SR-n1:** `decodeCursor` uses `JSON.parse` reviver to filter `__proto__`, `constructor`, and `prototype` keys during parsing
- **SR-n5:** Default join alias uses full table name (`j_${table}`) instead of first character to prevent collisions
- **SR-n6:** `renderSearchPath` JSDoc documents lowercase-folding behavior
- **SR-n10:** Remove duplicate `-v, --verbose` option from `generate` subcommand (already on root program)
- **SR-n12:** `WesleyCommand.mjs` `process.env.WESLEY_LOG_FORMAT` mutation documented as known DI violation
- **SR-n15:** `qir.schema.json` root self-reference `QueryPlan: { "$ref": "#" }` logged to BACKLOG for future tooling compatibility
- **SR-n17:** `ops-explain.bats` `--i-know-what-im-doing` flag documented with inline comment
- **SR-n18:** `cert-e2e.bats` jq assertions simplified from fragile `if has(...) then ... else empty end` to direct `.validSignatures == 2` / `.ok == true`
- **SR-n19:** `qir-schema.bats` header comment explains why bats-assert plugins are not loaded (inline Node.js test)

#### QIR Phase C — Self-Review Round 2

- **SR-m1:** Document `findIndexByNameOnly` fallback in `lowerToSQL.mjs` — explains when the name-only param lookup legitimately triggers and its silent-binding risk
- **SR-m4:** `ParamCollector` now visits `distinctOn` expressions — previously skipped, causing uncollected params when `distinctOn` referenced a `ParamRef`
- **SR-m5:** `emit.mjs` imports `RESERVED` from `identifiers.mjs` instead of maintaining a separate (diverged) local copy
- **SR-m6:** `OpPlanBuilder.parseRef` array branch explicitly checks for empty-string, null, and undefined table elements instead of relying on falsy coercion
- **SR-n2:** `emitFunction` wrapping alias `q` is now quoted via `sqlQuoteIdent` — consistent with strict identifier policy
- **SR-n3:** Remove dead `forceCast`/`!/::/.test(typeHint)` guard in `renderParam` — `SAFE_TYPE_RE` already prevents `::` in type hints
- **SR-n4:** `PredicateCompiler.mjs` re-exported from QIR barrel `index.mjs`

#### Pre-review fixes

- **QIR:** `lowerToSQL` recursive calls (Subquery, Lateral, ScalarSubquery, Exists) now pass full `opts` — preserves `pkResolver` and `identPolicy` in nested queries; also threads `opts` through `renderOrderBy`
- **QIR:** `lowerToSQL` join-type handling is now explicit (LEFT, INNER) and throws on unsupported types instead of silently defaulting to JOIN
- **QIR:** `lowerToSQL` DISTINCT ON prefix uses position-based matching — preserves existing direction/nulls, supports multi-column distinctOn
- **Cert:** `cert-sign` now validates key type is ed25519 before signing, preventing silent algorithm mismatch
- **Cert:** `cert-verify` no longer masks infrastructure errors (import/parse) as `VALIDATION_FAILED`
- **Ops:** `resolveManifestEntries` exclude matching uses normalized absolute-path prefix comparison (handles subtree excludes and Windows paths)
- **Ops:** `compileOpsIfRequested` reuses parsed manifest for `allowEmpty` check instead of re-reading file (fixes TOCTOU)
- **Ops:** Manifest auto-discovery no longer overrides explicit `--ops` flag
- **Schema:** `realm.schema.json` now requires `error` field when `verdict` is `FAIL`
- **Schema:** `shipme.schema.json` SHA field constrained to hex hash pattern (40 or 64 chars); signature identity fields (`signer`, `keyId`, `signature`) require non-empty strings
- **Schema:** `ops-manifest.schema.json` `schema` property rejects empty strings
- **CI:** `ops-explain.bats` and `qir-schema.bats` use fallback repo root when `WESLEY_REPO_ROOT` is unset
- **Preflight:** CLI binary existence check — removed broken `node_modules/.bin/wesley` shell-shim fallback; fails fast when primary entry point is missing
- **Preflight:** `git diff`/`git ls-files` failure now detected and reported instead of silently skipping validations
- **Preflight:** Registry path matching is now path-separator-agnostic (Windows-safe)
- **E2a.2:** TS codec NaN canonicalization used big-endian instead of little-endian — now matches Rust `to_le_bytes`
- **E2a.2:** TS codec nested object decode closure did not advance offset — caused corrupt state in lists/options
- **E0.1:** `ArtifactWriter` path traversal vulnerability — artifact keys with `..` or absolute paths are now rejected
- **E2d.1:** Golden vector reference encoder used `localeCompare` (non-deterministic across platforms) — now uses byte-order comparison
- **E1.7:** `wesley diff --breaking-only --format json` now emits only filtered `{ changes }` (no unfiltered delta arrays)
- **E2a.2:** Replace all `localeCompare` with byte-order comparison across codegen (emitRawLeCodec, emitRawLeTsCodec, emitGuardedViews, index.mjs)
- **E2a.2:** TS codec nested encode now uses in-place `_encode` helpers — eliminates intermediate `Uint8Array` allocation per nested object
- **E2d.1:** Golden vector `resolveNanSentinels` now recurses into arrays and array fields
- **E2d.1:** Golden vector `unwrapType` now throws on missing node name instead of returning `'Unknown'`
- **E2d.1:** Golden vector test runner now guards against missing `typeName` in fixture files

#### Self-Review Round 7 — Error Handling, Hardening, and Hygiene

- **SR-m7:** `verifySig` in `cert-verify.mjs` now distinguishes crypto mismatches (returns `false`) from infrastructure errors (re-throws) instead of swallowing all errors via bare `catch {}`
- **SR-m8:** `extractJsonBlock` in `_cert-utils.mjs` asserts marker ordering (`begin < fence < fenceEnd < end`) after position lookup, returning `null` on misordered markers
- **SR-m10:** `qir-validate.mjs` parent `qir` command now shows help when invoked without a subcommand instead of throwing
- **SR-m11:** `qir-validate.mjs` subcommand `.action()` handlers use dynamic root-walk (`while (root.parent) root = root.parent`) instead of hardcoded `command.parent?.parent?.opts?.()`
- **SR-m12:** Health probe SQL in `rehearse.mjs` escapes double quotes in table names (`replace(/"/g, '""')`) to prevent SQL injection via `t.name`
- **SR-m18:** Snapshot.json read failures in `plan.mjs` and `rehearse.mjs` now distinguish `ENOENT` (silent) from parse/infrastructure errors (logged via `logger.warn`)
- **SR-n7:** `canonicalize` in `_cert-utils.mjs` uses explicit comparator `(a, b) => a < b ? -1 : a > b ? 1 : 0` instead of locale-dependent `.sort()`
- **SR-n8:** `hashArtifacts` in `cert-create.mjs` logs debug message on file hash failure instead of swallowing errors via bare `catch {}`
- **SR-n9:** `cert-create.mjs` uses static `import { createHash } from 'node:crypto'` instead of dynamic `await import('node:crypto')` inside `hashArtifacts`

#### Self-Review Round 8 — Schema, Docs, and Hygiene

- **SR-n14:** `realm.schema.json` `if` condition now includes `"required": ["verdict"]` so the conditional `then` clause only fires when `verdict` is actually present
- **SR-n16:** `shipme.schema.json` `alg` field gains a description noting supported values (`"ed25519"` or null)
- **SR-n11:** Index dedup signature in `_migration-plan.mjs` now includes the `using` method (defaults to `btree`), preventing false dedup of indexes on the same columns with different access methods
- **SR-m16:** `docs/spec/ir-family.md` now documents Plan IR, REALM IR, Ops Manifest, and Ops Registry alongside Schema IR and QIR
- **SR-n20:** `docs/build-artifacts.md` changes `out/ops/` description from "Experimental" to "Generated" to match current enabled status
- **SR-m17:** `docs/guides/qir-ops.md` "See also" reference reformatted as a proper markdown link (target file exists)
- **SR-n22:** Strip extra trailing blank lines from fixture JSON files (`sample-flat.qir.json`, `sample-envelope.json`, `ops.manifest.json`)
- **SR-n23:** Strip extra trailing blank lines from spec docs (`qir.md`, `ir-family.md`)
- **SR-m19:** `qir-envelope-schema.bats` now asserts output content (not just exit code) after `envelope-validate`
- **SR-m20:** Verified: `holmes-setup/action.yml` omits explicit pnpm version because `pnpm/action-setup@v4` reads `packageManager` from `package.json` — no change needed

#### CodeRabbit Round-6 (PR #392)

- **CR-R6-1 (Critical):** `renderSearchPath` in `emit.mjs` now preserves PostgreSQL special variables (`$user`, `pg_temp`) verbatim instead of mangling them through `sanitizeIdentBase`
- **CR-R6-2 (Critical):** `collectParams(plan)` in `emitFunction` no longer called twice — result is now passed to `lowerToSQL` as `paramEnv`
- **CR-R6-3 (P2):** `emitOpArtifacts` normalizes `targetSchema` via `sanitizeIdentBase` before `CREATE SCHEMA IF NOT EXISTS`, ensuring schema name matches function emission
- **CR-R6-4 (Major):** Extract shared `schemaValidator.mjs` helper — centralises Ajv instantiation, format registration, and dual-path schema resolution (WESLEY_REPO_ROOT → import.meta.url fallback) across cert-verify, generate, plan, qir-validate, and rehearse commands
- **CR-R6-5 (Major):** `plan.mjs` catch block no longer mislabels infrastructure errors (import/parse) as `VALIDATION_FAILED`
- **CR-R6-6 (Major):** `rehearse.mjs` dry-run now validates and emits the same shape (full plan-report with mapping/radar stubs)
- **CR-R6-7 (Major):** `qir-validate.mjs` four nearly identical branches consolidated into `_validate()` dispatcher
- **CR-R6-8 (Major):** Join ambiguity diagnostic in `OpPlanBuilder` now catches all unqualified string refs, not just `'id'`
- **CR-R6-9 (Minor):** `decodeCursor` now returns `{}` for non-object payloads (arrays, primitives)
- **CR-R6-10 (Minor):** `plan.mjs` non-JSON path now returns `{ phases, steps }` matching JSON return shape
- **CR-R6-11 (Minor):** `qir-ops.md` markdown lint fix — add blank line after fenced code block
- **CR-R6-12 (Trivial):** `emitView`/`emitFunction` comments clarify intentional `identPolicy` default difference vs `lowerToSQL`
- **CR-R6-13 (Trivial):** `pkResolver` in `generate.mjs` gains JSDoc documenting single-table/left-deep limitation
- **CR-R6-14 (Trivial):** `ops-registry.schema.json` `params` array gains description noting uniqueness enforced at generation time
- **CR-R6-15 (Trivial):** Bats tests `plan-report-schema.bats` and `realm-schema.bats` now assert output content, not just exit status
- **CR-R6-16 (Trivial):** Test coverage: cursor null/undefined/non-object edge cases, qualified join refs positive path, builder-based pkResolver test, LIKE/CONTAINS param guard tests

## Initial public repository layout - 2025-09-01

- Initial public repository layout

[Unreleased]: https://github.com/flyingrobots/wesley/compare/v0.4.0-alpha.2...HEAD
[0.4.0-alpha.2]: https://github.com/flyingrobots/wesley/compare/v0.3.0-alpha.4...v0.4.0-alpha.2
[0.3.0-alpha.4]: https://github.com/flyingrobots/wesley/compare/v0.3.0-alpha.3...v0.3.0-alpha.4
[0.3.0-alpha.3]: https://github.com/flyingrobots/wesley/compare/v0.3.0-alpha.2...v0.3.0-alpha.3
[0.3.0-alpha.2]: https://github.com/flyingrobots/wesley/compare/v0.3.0-alpha.1...v0.3.0-alpha.2
[0.3.0-alpha.1]: https://github.com/flyingrobots/wesley/compare/v0.2.0...v0.3.0-alpha.1
[0.2.0]: https://github.com/flyingrobots/wesley/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/flyingrobots/wesley/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/flyingrobots/wesley/compare/v0.0.5...v0.1.0
[0.0.5]: https://github.com/flyingrobots/wesley/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/flyingrobots/wesley/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/flyingrobots/wesley/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/flyingrobots/wesley/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/flyingrobots/wesley/releases/tag/v0.0.1
