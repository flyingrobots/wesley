# Architecture

Wesley has seven publishable Rust crates, the `xtask` runner, and Node repository tooling. This page says what each part owns and how a schema moves through them. It describes the code as it is; for why a change was made, read the commit and the pull request.

## The pipeline

Wesley reads SDL along two paths. Both start with the same input, and the model emitters can use their results together.

```text
GraphQL SDL
    │
    ├── wesley-core: lower ──────►  L1 IR  ──►  registry hash, schema diff
    │                                 │
    └── wesley-core: operations ──►  root operations
                                      │
        L1 IR + root operations ──────┤
                                      ├──►  wesley-emit-rust         models, bindings
                                      ├──►  wesley-emit-typescript   declarations, bindings
                                      └──►  wesley-emit-codec        codec plan
                                                   ├──►  LE-binary codecs in Rust
                                                   └──►  LE-binary codecs in TypeScript
```

_Figure 1. The lowerer and operation reader feed the schema comparison and code generation paths._

The SDL is parsed twice. `lower_schema_sdl` produces the L1 IR. `list_schema_operations_sdl` parses the same text again, independently, to list the root operations; it does not read the IR. A change to lowering therefore does not automatically change the operation list, and the two must be kept in agreement by tests.

The emitters never see SDL. They take the IR and the operation list, which is why two emitters cannot disagree about what a field is: neither of them parsed it.

## The crates

Choose the smallest library that owns the data you consume.

| Crate                    | In release | Owns                                               |
| ------------------------ | ---------- | -------------------------------------------------- |
| `wesley-ir`              | yes        | Serializable L1 IR types and wire version          |
| `wesley-cli-canon`       | yes        | CLI Canon v1 wire model, validator and fingerprint |
| `wesley-core`            | yes        | Parsing, lowering, hashing, diffing, operations    |
| `wesley-emit-codec`      | yes        | The language-neutral plan for the LE-binary codecs |
| `wesley-emit-rust`       | yes        | Rust output                                        |
| `wesley-emit-typescript` | yes        | TypeScript output                                  |
| `wesley-bin`             | yes        | The `wesley` binary                                |

_Table 1. Responsibilities of the crates and tools in the workspace._

The published crates are versioned in lockstep and pin each other exactly (`=X.Y.Z`), so a given `wesley-bin` always builds against the `wesley-core` it was released with.

### wesley-ir

Targets use `wesley-ir` to deserialize the L1 IR without the compiler. Other languages use [the IR JSON Schema](../schemas/ir.schema.json).

The IR carries a wire version independently of the Cargo package version. Lowering emits `1.2.0` for every schema. Version `1.2.0` adds the required `operationRoots` object, which names the object type serving each operation kind (`query`, `mutation`, `subscription`) after implicit defaults, `schema` and `extend schema` are resolved. A kind without a root is absent, and `{}` means the schema has no roots. `operationRoots` is part of the bytes `compute_registry_hash` hashes, so two schemas that differ only in their roots have different schema ids. The per-type closures behind `compute_type_hashes` carry no roots, and their hashes are unchanged. `enumValues` lists member names in SDL order. The optional `enumValueDirectives` object maps enum names to their annotated members and the directive uses on each member. Each member has an ordered array of applications. Each application carries its `name` and an `arguments` object, empty for a directive without arguments. Interleaved and repeated directive names retain their SDL order. Targets decide what the applications mean.

Versions `1.0.0` and `1.1.0` (the latter added `enumValueDirectives`) did not record roots. The Rust reader accepts all three versions through `WesleyIR::ensure_supported_version`. It reads a `1.0.0` or `1.1.0` document with no roots and never reconstructs them from type names. It refuses a `1.2.0` document without `operationRoots`, and an older document that carries one. An older reader that supports only `1.0.0` and `1.1.0` rejects `1.2.0` by name before using its fields.

An optional field added with compatible meaning is a minor version change. Removing or renaming a field, making an optional field required, or changing a field's type or meaning requires a major version change. Corrections that leave the wire contract unchanged can keep the same version. The initial checked contract includes the optional `directiveDefinitions` already emitted by the compiler. Historically open objects still accept undeclared extension fields. The schema now checks the types of fields that Wesley already emits, such as a field's argument list. Custom values at those field names can fail validation. CI checks real lowering with a stricter producer view of the same schema, so new typed fields must also be declared there.

### wesley-core

The compiler kernel depends on `wesley-ir` for the serialized types.

- `adapters::apollo` parses SDL with `apollo-parser` and lowers it. The entry points are re-exported at the crate root: `lower_schema_sdl`, `normalize_schema_sdl`, `diff_schema_sdl`, `diff_schema_sdl_with_profile`, `list_schema_operations_sdl`, `resolve_operation_selections`, and `extract_operation_directive_args`.
- `domain::ir` re-exports the L1 IR types and defines the hashes. Use `compute_registry_hash` for an IR, `compute_type_hashes` for per-object-type transitive closures, and `compute_content_hash` for text.
- `domain::schema_delta` groups changes per root (`OBJECT`) type over its transitive closure, records `description` changes, and classifies compatibility under `DiffProfile::Graphql` (default) or `DiffProfile::JsonWire` (`SemverBump`: `patch`, `minor`, `major`).
- `domain::operation` and `domain::operation_artifact` describe root operations and the artifacts compiled from them.
- `domain::project_manifest` reads `wesley.config.json` and its YAML forms.

The kernel is synchronous. An async `LoweringPort`, and a wrapper that adds a cooperative timeout through the `ninelives` crate, sit behind the `resilience` feature. That feature is on by default. With `default-features = false` the crate compiles without `tokio`, `tower`, `ninelives`, or `async-trait`, and `cargo xtask lean-core-check` fails the build if any of them comes back.

Directives are lowered as data: a name and its arguments, attached to the type or field they were written on. Schema-level directive applications (`schema @...` and `extend schema @...`) are recorded in the optional `schemaDirectives` map on `WesleyIR` and omitted when empty. A directive the core attaches no meaning to, such as `@audited(level: 2)`, is lowered unchanged and means whatever the tool that reads the IR says it means, as long as the schema declares it.

`normalize_schema_sdl` renders a schema as canonical SDL text, and the rule for that text is that it must not erase a distinction in meaning (decided in [#1110](https://github.com/flyingrobots/wesley/issues/1110)). The schema's own definition follows the rule in four ways. First, root bindings are compared by meaning: when the effective roots equal the implicit defaults (`Query`, `Mutation` and `Subscription`, for the object types of those names the document declares) and the schema has no description, no binding is written, so `schema { query: Query }` beside a lone `type Query` normalizes to the same bytes as the type alone. Second, any other set of roots is written as one `schema` definition that lists every root in the order `query`, `mutation`, `subscription`, whether a binding came from `schema` or from `extend schema`; a kind missing from that list has no root when the text is read again, which keeps `schema { query: Query }` beside a `type Mutation` distinct from the implicit form. Third, the schema's description and its schema-level directives are kept. A description always causes the `schema` definition to be written, with its roots, because only a definition can hold one; directives go on that definition when one is written, and otherwise on a single `extend schema @...` line, which adds no binding. Fourth, both are spelled so that they read back unchanged. The description is a block string when a block string holds the value as written and a quoted string with escapes otherwise. Directive arguments are written from the literals in the source, not from the IR's JSON values, so an enum name, a string and an integer too wide for 64 bits each keep their kind; numbers take the spelling used elsewhere in normalized SDL. Arguments and the fields of an object literal are written in name order, and a repeated argument name, a repeated field name in an object literal, or a literal nested more than 64 levels deep is refused with a lowering error in the `directive` area. A document with more than one `schema` definition, or with a `schema` definition that lists no root operation type, is refused during root resolution in `adapters/apollo/schema_roots.rs` with a lowering error in the `schema` area across lowering, operation listing, and normalization. The types and the renderer are in `domain/normalized_schema_definition.rs`, the directive arguments are spelled in `adapters/apollo/schema_directive_spelling.rs`, and the choice between the forms is `schema_definition_form` in `adapters/apollo/schema_roots.rs`.

The rule is not yet met everywhere. Descriptions and directive arguments below the schema level keep an older spelling, rendered from the IR in `domain/normalized_sdl.rs` and `domain/normalized_literal.rs`, that does not read back for some values ([#1133](https://github.com/flyingrobots/wesley/issues/1133)). The IR holds an enum name and a string of one spelling as one value ([#1134](https://github.com/flyingrobots/wesley/issues/1134)). Directives at one site are sorted by name, so the order of differently named directives does not reach the text ([#1129](https://github.com/flyingrobots/wesley/issues/1129)).

The L1 IR also carries the directive definitions the schema declares, in `directiveDefinitions`: each one's canonical name, description, arguments with their types and defaults, sorted locations, and whether it is repeatable, sorted by name. Lowering holds every usage of a declared directive to its definition, and every usage of a GraphQL built-in (`@deprecated`, `@specifiedBy`, `@oneOf`, `@skip`, `@include`) to the specification's definition: the location must be one the definition lists, every argument must be declared, every required argument present, every literal must fit its declared type, and a directive may repeat at one site only if its definition is repeatable. The definitions are checked as well: argument types must be input types the schema defines, and defaults must fit them. A violation is a lowering error in the `directive` area that names the directive, the location, and the schema coordinate, such as `OBJECT 'A'` or `FIELD_DEFINITION 'A.id'`. Usages are recorded exactly as written; an omitted argument's default lives on the definition and is not copied into the usage. These checks live in `adapters/apollo/directive_definitions.rs`, `directive_usage.rs`, and `directive_literal.rs`.

The compatibility boundary for existing IR consumers: `directiveDefinitions` is optional and absent when a schema declares no directives, so such a schema's IR and registry hash are what they were before the member existed. A schema that declares directives hashes differently, because its definitions are part of the IR. A schema whose usages break their declared or built-in definitions used to lower and is now rejected. A directive with no definition in the schema is rejected as unknown, unless it is a GraphQL built-in or in Wesley's reserved `wes_` (or `wesley_`) namespace. Those pass through unchecked beyond the rule that they may not repeat, because there is no definition in the document to hold them to; schemas that take their `wes_*` definitions from a directive pack, such as wesley-postgres's database directives, rely on that. A schema that used an undeclared directive outside that namespace used to lower and is now rejected.

The core knows no directive families of its own. Every directive is recorded under the name it was written with, so `@table`, `@wesley_table`, and `@wes_table` are three different directives with three different IRs. Database directives such as `@wes_table`, `@wes_pk`, and `@wes_rls`, and any spellings of them, belong to wesley-postgres, which declares them and gives them meaning. The core attaches no database, runtime, or product behavior to any directive.

#### Semantic profiles

Call `lower_schema_sdl_with_profile` from a Rust application to apply a consumer-owned `SemanticProfile`. Wesley lowers the SDL through its usual GraphQL path, checks named shape references, and passes the resulting shape to the profile once. The profile defines which annotations it supports, how to validate their arguments, and what diagnostics it supplies. The sample profile rejects unsupported annotations and invalid values with field coordinates. Wesley returns an envelope only when both stages succeed.

Profiles that read directives on the schema itself implement `SemanticProfile::normalize_schema`. The method receives the ordinary shape and every application from `schema` and `extend schema` in SDL order, including each occurrence of a repeatable directive and its supplied arguments. Each argument includes the original SDL literal so the profile can interpret custom scalars without premature narrowing. Profiles that implement only `normalize` keep their existing entry point. These applications are available during normalization without adding them to the plain shape or its registry hash.

Targets read a [versioned semantic IR envelope](../schemas/wesley-semantic-ir-v1.schema.json) through `wesley-ir`. The envelope contains the original shape IR, a versioned profile identity, and the normalized model. A target calls `model_for` with the identity it implements. Envelope and shape versions are checked independently. Each profile defines and versions its own model and controls deterministic encoding of that model. JSON object member order has no meaning on the wire. Existing shape-only lowering, CLI output, and registry hashing continue to use the L1 IR contract.

For annotations that require the original spelling, call `wesley_core::ProfileSource::parse` to inspect declaration offsets and ordered arguments before lowering. A string literal retains its decoded value. A bare enum name has no string value. Calling `lower` on the same source reuses the parsed document, checks the shape and runs the selected profile. Only this opt-in path limits SDL to 256 KiB and names to 256 bytes.

#### TOML contract lowering

Call [`wesley_bin::lower_toml_schema_sdl`](../crates/wesley-bin/src/toml_profile.rs) with SDL and an exact object or input object root name. The experimental `wesley.toml/v1` profile returns a serializable semantic envelope in memory. Its model contains the root and maps of reachable closed tables and enums. Each key records the source field, requiredness and value shape. Each enum maps wire strings to member names. Lowering performs no I/O. Use [TOML contract bundles](toml-bundles.md) to emit and check a schema and starter.

In the [vendor fixture](../crates/wesley-bin/tests/toml_profile/vendor.graphql), `treeDigest` becomes `tree_digest`, `HTTPServer` becomes `http_server` and `APACHE_2` maps to `"Apache-2.0"`. Fields default to ASCII snake case and enum strings to uppercase snake case. A capital starts a word after a lowercase letter or digit, or at the end of a capital run before a lowercase letter. Existing underscores remain. Use `@wes_toml(key: "vendor-id")` on a field or `@wes_toml(value: "Apache-2.0")` on an enum member to override the spelling. The directive can be omitted from the declarations. If declared, it must match the fixture’s non-repeatable signature. Each use requires exactly one nonempty string. Keys admit only ASCII letters, digits, underscores and hyphens. Collisions within a table or enum report both source positions.

Non-null fields require keys. Nullable fields allow omission. The profile accepts signed 32-bit integers, booleans, strings, IDs, enums, nested tables and one list layer with non-null elements. The [v1 mappings](rfc/0004-toml-contracts.md#1-wt01-lowering) for `IsoDate`, `Sha256` and `RelativePosixPath` require declared scalars. Checking values against those rules belongs to the consumer. Lowering rejects recursion, field arguments, input defaults and unsupported types. Traversal counts the root as the first of at most 32 table levels and counts each use of a shared table toward the limit of 4,096 expanded fields. The [lowering tests](../crates/wesley-bin/tests/toml_profile.rs) show both accepted models and diagnostic locations.

### wesley-emit-codec

Lowers the IR to a plan for the little-endian binary codecs: which values are scalars, enums, nested structs, options, or lists, and in what order. The Rust and TypeScript emitters both consume this plan, so they share one decision about structure and field order. That is not a guarantee that the bytes agree: each emitter still renders its own implementation against its own `Writer` and `Reader`, and no test yet round-trips a value between the two languages. The [testing standard](testing-standard.md) records that gap.

### wesley-emit-rust and wesley-emit-typescript

The model emitters build a syntax model of the output and print it. `emit_rust` and `emit_typescript` take an IR. The `..._with_operations` forms also take the root operations and add a request type, a response type, and metadata for each.

### wesley-bin

Parses the command line, reads files, calls the libraries for the compiler work, and prints the result. `wesley doctor` reports whether the pieces it needs are present.

## Repository layout

When tracing a failing contract, start with its schema, the fixture used to exercise it and the crate that owns its implementation.

```text
crates/       the publishable Rust crates
schemas/      JSON Schemas for the artifacts Wesley reads and writes
test/         bats suites and fixtures
xtask/        repository automation: cargo xtask <command>
scripts/      Node and shell helpers used by the hooks and by CI
.github/      workflows, issue templates, the pull request template
.continuum/   the release profile
```

_Listing 1. Source, contracts, fixtures and automation have distinct homes in the checkout._

For example, to trace an unexpected IR field, compare the declaration in `schemas/ir.schema.json` with the output checked by the [compiler contract suites](topics/compiler/test-plan.md).

## Automation

`cargo xtask` is the entry point for everything a contributor or a workflow runs: `preflight`, `docs-check`, `docs-replay`, `built-cli`, `lean-core-check`, `release-prep-guard`, `release-check`, `release-guard`, `release-autotag-plan`, `package-crates`, `verify-published-crates`, and `publish-crates`. Run `cargo xtask help` for the list. [CI](ci.md) says which of them run where, and [RELEASE.md](../RELEASE.md) covers the release commands.
