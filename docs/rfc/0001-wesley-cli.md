---
title: Wesley CLI Canon
subtitle: One CLI contract, faithful native realizations
summary: Establishes a language-neutral CLI semantic compiler over Wesley L1 IR, a canonical CLI IR, and the TypeScript backend as its first implementation.
type: decision
status: accepted
visibility: public
audience: Wesley maintainers, external target authors, CLI maintainers
authors: [James Ross, Gemini 4 Hydrogen]
created: 2026-12-06T16:00:40-08:00
updated: 2026-12-06T18:08:12-08:00
related: [../README.md, ../topics/compiler/README.md, ../adr/ADR-0001-adopt-wesley-cli-canon.md]
---

# RFC 0001 — Wesley CLI Canon

**Editor's Edition™ · Accepted by [ADR 0001](../adr/ADR-0001-adopt-wesley-cli-canon.md)**

## Table of contents

- [Executive summary](#executive-summary)
- [1. Motivation and scope](#1-motivation-and-scope)
  - [1.1 Release scope](#11-release-scope)
  - [1.2 Alternatives](#12-alternatives)
- [2. Architecture, naming, and ownership](#2-architecture-naming-and-ownership)
  - [2.1 Repository and package naming](#21-repository-and-package-naming)
  - [2.2 Authority boundaries](#22-authority-boundaries)
  - [2.3 Prerequisite capability witness](#23-prerequisite-capability-witness)
- [3. Authoring profile](#3-authoring-profile)
  - [3.1 Declaration admission](#31-declaration-admission)
  - [3.2 Argument value profile](#32-argument-value-profile)
  - [3.3 Exclusive groups and other rules](#33-exclusive-groups-and-other-rules)
- [4. Normative CLI grammar](#4-normative-cli-grammar)
  - [4.1 Input and controls](#41-input-and-controls)
  - [4.2 Scanning a leaf command](#42-scanning-a-leaf-command)
  - [4.3 Validation order and diagnostics](#43-validation-order-and-diagnostics)
  - [4.4 Fixed examples](#44-fixed-examples)
- [5. Canonical CLI IR and fingerprint](#5-canonical-cli-ir-and-fingerprint)
- [6. Generated TypeScript and shared schemas](#6-generated-typescript-and-shared-schemas)
  - [6.1 JSON Schema semantics](#61-json-schema-semantics)
- [7. Opt-in integrations](#7-opt-in-integrations)
  - [7.1 Zod (`--zod`)](#71-zod---zod)
  - [7.2 Parley-vous (`--parley-vous`)](#72-parley-vous---parley-vous)
- [8. Evidence, compatibility, and delivery](#8-evidence-compatibility-and-delivery)
  - [8.1 Language-neutral conformance corpus](#81-language-neutral-conformance-corpus)
  - [8.2 Reproducibility and manifests](#82-reproducibility-and-manifests)
  - [8.3 Test and host matrix](#83-test-and-host-matrix)
  - [8.4 Bootstrap, stale generation, and pilot](#84-bootstrap-stale-generation-and-pilot)
  - [8.5 Delivery gates and nonclaims](#85-delivery-gates-and-nonclaims)
- [9. MUST / SHOULD / COULD / DON'T](#9-must--should--could--dont)
- [10. SENSEI WISDOM™](#10-sensei-wisdom)
- [11. COOL IDEAS™ — explicitly nonblocking](#11-cool-ideas--explicitly-nonblocking)
- [Appendices](#appendices)
  - [References](#references)
  - [Review notes](#review-notes)
  - [Colophon](#colophon)

## Executive summary

A command-line interface is a contract, not a TypeScript implementation detail. Wesley already supplies a structural intermediate representation (L1 IR). This RFC establishes an external semantic compiler, `wesley-cli`, that interprets a restricted set of CLI directives into a versioned, language-neutral **CLI Canon**. `wesley-cli-typescript` is the first native realization. Future Rust, Python, and other backends must preserve the same observable behavior, not reinterpret the source directives.

One authored GraphQL SDL contract yields a pure argument parser, typed arguments, structured usage errors, usage/help text, result types, and JSON Schemas. Optional Zod and Parley-vous integrations derive from the same Canon. The default generated TypeScript has no runtime package dependencies. Wesley's structural compiler does not acquire CLI semantics; Weslaw is not revived.

The governing principle is **one meaning, many faithful realizations**. A backend that cannot realize a supported contract faithfully MUST reject it during generation. A successful build is not itself proof of semantic equivalence; conformance evidence is required.

## 1. Motivation and scope

The original proposal identified duplicated parsing, domain types, error handling, usage, and output schemas in Continuum-stack tools including `qw`, `git-warp`, and `warp-ttd`. The duplication is semantic, not language-specific. It creates an opportunity to apply The Canon's hourglass architecture to command-line interfaces without requiring a general-purpose canonical language project or a new application framework.

### 1.1 Release scope

The first release MUST include the CLI semantic profile defined below, the canonical IR and its identity rules, the TypeScript backend, a shared conformance corpus, a reproducibility witness, and a real `qw`-shaped pilot. Zod and Parley-vous are opt-in integrations with independent capability and release gates. A base-only release is permitted if either integration is not yet supported; unsupported flags MUST fail clearly and MUST NOT silently emit incomplete bindings. All four generation-mode combinations are required before claiming full v1 integration support.

Rust and Python backends, shell completions, man pages, interactive prompting, and additional semantic profiles are future work, not v1 dependencies. No command execution, application state mutation, filesystem access, environment-variable expansion, shell interpretation, network access, or handler implementation is generated by the parser. Host entrypoints may explicitly perform those tasks outside the pure parser. No promises of automatic safe execution follow from metadata.

The tool's own generator implementation language is not part of the Canon. Rust SHOULD be the default for new compiler infrastructure where compatible with the existing external-target toolchain; the initial implementation may use a compatible existing language/toolchain if the choice and rationale are recorded. Generated TypeScript remains the v1 target. Do not ship a second emitter merely to demonstrate architectural intent.

### 1.2 Alternatives

Six architectural options were evaluated before settling on an external language-neutral semantic compiler with a first TypeScript realization. Table 1.1 summarizes each option and its ruling.

| Option                                                                   | Ruling                  | Reason                                                                            |
| ------------------------------------------------------------------------ | ----------------------- | --------------------------------------------------------------------------------- |
| External language-neutral semantic compiler and first TypeScript emitter | Accept                  | One interpretation, independent from Wesley core and the emitter language.        |
| TypeScript-specific semantic lowering                                    | Reject                  | Future targets would have to reverse engineer or duplicate semantics.             |
| Put CLI directives in Wesley core                                        | Reject                  | Mixes application semantics with structural lowering.                             |
| Hand-maintained parsers and schemas for every tool                       | Reject as stack default | Allows semantic drift; remains available for tools outside the supported profile. |
| Node/Bun/Deno parser ports                                               | Reject                  | The portable input is already an array of tokens.                                 |
| General-purpose constraint language                                      | Reject for v1           | Introduces an unbounded semantic surface and portability burden.                  |

_Table 1.1. Architectural alternatives considered for CLI compilation._

Separating semantic lowering from target emission preserves a single source of truth without inflating Wesley core or tying the contract to TypeScript.

## 2. Architecture, naming, and ownership

The CLI compiler sits downstream of Wesley L1 IR as an external semantic family (`wesley-cli`) whose canonical output drives `wesley-cli-typescript` and future language backends. Figure 2.1 illustrates the end-to-end data flow and verification boundary.

```mermaid
flowchart TD
  SDL[GraphQL SDL and CLI directives] --> L1[Wesley L1 IR]
  L1 --> LOWER[wesley-cli semantic lowering]
  LOWER --> CANON[Versioned CLI Canon]
  CANON --> TS[wesley-cli-typescript]
  CANON --> SCHEMA[Shared JSON Schema emission]
  CANON --> FUTURE[Future Rust and Python backends]
  CANON --> DOCS[Future docs and completions targets]
  TS --> ZOD[Optional Zod integration]
  TS --> PARLEY[Optional Parley-vous integration]
  CORPUS[Language-neutral conformance corpus] -. verifies .-> TS
  CORPUS -. verifies .-> FUTURE
```

_Figure 2.1. Architecture of `wesley-cli`, the canonical CLI IR, and downstream language targets._

### 2.1 Repository and package naming

Use `wesley-cli` for the external semantic family and `wesley-cli-<target>` for its realizations. Begin with one external repository, proposed `flyingrobots/wesley-cli`, containing independently identifiable semantic and TypeScript emitter components. Repository splitting is not required; the semantic boundary is. The target executable/package is logically `wesley-cli-typescript`. Actual published registry identifiers MAY be scoped where necessary; record the mapping. Do not create placeholders, empty backend packages, or redundant repos.

The existing Wesley executable crate currently has package name `wesley-cli` and binary name `wesley` (see `flyingrobots/wesley/crates/wesley-cli/Cargo.toml`, inspected during review; blob `2c256938da9995ab6c00bd419806993b42a2f1d9`). The preferred migration is to name that native executable crate `wesley-bin`, retaining binary `wesley`. This is a separately tracked compatibility migration, not a precondition to semantic implementation. Audit workspace paths, lockfiles, package dependencies, `cargo install` and `cargo -p` invocations, docs.rs links, packaging, CI, release workflows, distribution tooling, and registry ownership before changing it. An old published crate identity, if present, remains governed by registry policy; renaming does not free or transfer it. Preserve supported installation paths with an explicit compatibility/deprecation plan. If needed, use a scoped or distinct registry identity for the new semantic component. No existing repository, crate, or executable is renamed by acceptance of this RFC.

### 2.2 Authority boundaries

- Wesley L1 IR is the authority for lowered structural declarations and source provenance.
- `wesley-cli` owns directive validation, type/profile admission, command resolution semantics, canonicalization, and language-neutral test vectors.
- The CLI Canon is the only semantic input to an emitter; emitters do not consume SDL or reinterpret L1 directive applications.
- Shared structural targets MAY supply lossless domain-type, JSON Schema, or Zod emission through pinned public interfaces; any adapter MUST preserve the admitted Canon profile.
- Application handlers own application rules, IO, effects, exit policy outside the protocol adapter, and execution authorization.

A TypeScript target front door MAY orchestrate lowering, but it must expose the same semantic compiler as the standalone Canon path. It MUST also support emission from a validated Canon artifact without original SDL, a live Wesley process, or language-specific data embedded in the Canon.

### 2.3 Prerequisite capability witness

Before implementation depends on existing APIs, pin and inspect the Wesley compiler contract, L1 version, and applicable structural-target versions. A real `wesley schema lower` fixture MUST show that the supported structural forms, input object fields, directives on schema/input objects/input fields, directive arguments, field defaults (including absent vs explicit null), enum definitions, type references, descriptions, and result output objects survive lowering unambiguously. Schema directive visibility and default semantics must be evidenced, not assumed.

If L1 loses information, report the exact counterexample and file a narrowly scoped structural capability change upstream. Do not parse SDL a second time, invent recovered defaults, or put CLI semantics in Wesley core. If the current IR cannot carry the accepted profile, the affected capability is blocked until the prerequisite is met. The compiler contract's actual artifact manifest requirements remain authoritative.

## 3. Authoring profile

The v1 directive declarations are normative; the example is a complete illustrative SDL document, not a claim of current support. The schema root is a GraphQL structural placeholder; it does not describe an HTTP or GraphQL execution service.

```graphql
"""CLI contract, not a GraphQL execution service."""
schema @cliTool(name: "qw", version: "1.0.0", intent: "Manage WARPSpace") {
  query: Query
}
type Query { _cli: Boolean }

directive @cliTool(name: String!, version: String!, intent: String!) on SCHEMA
directive @cliCommand(
  name: String!
  intent: String!
  idempotent: Boolean!
  network: Boolean!
  emits: [String!]! = []
) on INPUT_OBJECT
directive @pos(index: Int!, rest: Boolean = false) on INPUT_FIELD_DEFINITION
directive @flag(name: String!, short: String) on INPUT_FIELD_DEFINITION
directive @exclusive(group: String!) on INPUT_FIELD_DEFINITION
directive @cliResult(id: String!, version: String!) on OBJECT

"""Install a WARPSpace."""
input InstallArgs @cliCommand(
  name: "install"
  intent: "Lock, sync, project runtime, and verify a WARPSpace"
  idempotent: false
  network: true
  emits: ["InstallResult"]
) {
  manifestPos: String @pos(index: 0) @exclusive(group: "manifestSource")
  manifestFlag: String @flag(name: "--manifest") @exclusive(group: "manifestSource")
  root: String @flag(name: "--root")
  lock: String @flag(name: "--lock")
  allowDirty: Boolean! = false @flag(name: "--allow-dirty")
  skipSync: Boolean! = false @flag(name: "--skip-sync")
  quiet: Boolean! = false @flag(name: "--quiet", short: "-q")
}

enum VerifyMode { FAST FULL }
input VerifyArgs @cliCommand(
  name: "warpspace.verify"
  intent: "Verify a local WARPSpace"
  idempotent: true
  network: false
) {
  mode: VerifyMode! = FAST @flag(name: "--mode")
  roots: [String!]! @pos(index: 0, rest: true)
}

type InstallResult @cliResult(id: "qw.install.result", version: "1.0.0") {
  kind: String!
  ok: Boolean!
  manifestPath: String!
  lockPath: String!
  root: String!
}
```

_Listing 3.1. Illustrative GraphQL SDL for `qw` using the normative v1 CLI directives._

`@cliResult` replaces the unimplemented proposal's protocol-specific `@parleyResult`. The result contract belongs to the CLI family even when Parley-vous is absent. `emits` names declared result object types, not arbitrary strings with implicit meaning. The semantic compiler resolves the references to stable result identities. It is legal for a command to declare no emitted result schemas and for multiple commands to share one result. An unreferenced annotated result is rejected to catch misspellings and orphaned public contracts; unrelated GraphQL declarations outside the reachable contract are not emitted.

### 3.1 Declaration admission

All authored declarations MUST be valid GraphQL SDL. In particular, argument field defaults belong to input fields, never output fields. Use a pinned structural parser; the semantic compiler validates only facts recoverable from L1. Each CLI contract has exactly one schema-level `@cliTool`, at least one leaf command, unique command names, and nonempty intent strings. Metadata strings and token strings must be Unicode scalar sequences, with no NUL. Tool and result versions use strict SemVer 2.0.0 without a `v` prefix. Result IDs use portable ASCII dot-separated nonempty segments of letters, digits, `_`, or `-`, beginning with a letter; the pinned Parley-vous adapter may further restrict them, but may not rewrite them. Each result ID is unique within the contract (one version per ID). References and directive declarations must match the profile; unknown applied directives on admitted CLI types, fields, or reachable result types MUST be rejected unless explicitly recognized as nonsemantic by the profile. Unrelated L1 declarations may carry unrelated directives.

Command names consist of one or more dot-separated segments matching `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`; the command token path is the segments separated by argv token boundaries, not dots. The tool name follows the same single-segment pattern. No callable command is a strict prefix of another callable command. Branches are derived from leaf paths and are not independently callable. No default command, global option, command alias, implicit root command, or option before a completed command path exists in v1.

Each command input field has exactly one `@flag` or `@pos`. Long names match `--[a-z][a-z0-9]*(?:-[a-z0-9]+)*`; short aliases are `-` followed by one ASCII letter. Names are case-sensitive; aliases share one field identity. Duplicate flag names/aliases within a command are invalid; the same spelling in separate commands is permitted. `--help`, `-h`, and `--version` are reserved in all commands. A flag spelling collision with a reserved control is a compile error. Position indices are contiguous starting at zero; negative indices, repeated indices, gaps, nonterminal rest, and multiple rest fields are errors. A required positional cannot follow an optional positional, including an optional-before-required-rest combination. The semantic compiler must detect generated identifier/path collisions before emission; target-specific escaping must be injective, deterministic, and reflected in a symbol map, or the emitter refuses. Figure 3.1 summarizes the admitted identifier and flag syntax.

```mermaid
railroad-ebnf-beta
title "v1 Declaration Identifier and Flag Syntax"
tool_name = segment ;
command_name = segment ( "." segment )* ;
long_flag = "--" segment ;
short_flag = "-" ascii_letter ;
result_id = id_segment ( "." id_segment )* ;
segment = lower ( lower | digit )* ( "-" ( lower | digit )+ )* ;
id_segment = ascii_letter ( ascii_letter | digit | "_" | "-" )* ;
```

_Figure 3.1. Railroad grammar for admitted tool names, command paths, flags, and result IDs._

A command may declare explicit `idempotent` and `network` booleans only through the required directive arguments; omission is not interpreted as true or false. They are unverified author assertions, not evidence, permissions, a complete effect model, or proof of safety. An integration MUST NOT invent an effect category or infer no side effects from `network: false`. Where a downstream protocol requires richer declarations, the integration MUST refuse unsupported mappings or require separately authored, versioned metadata via an explicitly approved profile revision.

### 3.2 Argument value profile

The normalized argument domain is a JSON-compatible object with named fields. Optional fields are absent when unsupplied; they never contain explicit null or undefined. All field names are the authored GraphQL names. A non-null field without a supported default is required except as constrained below. Defaults are materialized only after successful scanning and presence checks. A required flag with a default is not required in argv but is required in normalized output. No environment-derived, host-derived, implicit, or computed default exists.

| SDL form                              | Binding                                | Normalized behavior                                                                        |
| ------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------ |
| `String`, `Int`, enum                 | flag or positional                     | Optional scalar; absent unless supplied.                                                   |
| `String!`, `Int!`, enum `!`           | flag or positional                     | Required scalar unless supported flag default exists.                                      |
| `Boolean`                             | flag only                              | Optional presence switch; supplied means literal `true`; absent means missing.             |
| `Boolean! = false`                    | flag only                              | Presence switch; always present as `false` or `true`.                                      |
| `[T!]`, `[T!]!` for String, Int, enum | repeated flag or final rest positional | Nonempty list in occurrence order when supplied; non-null list requires at least one item. |

_Table 3.1. Admitted SDL argument forms and their normalized behavior._

Scalar non-null value-taking flags may have legal, exactly typed SDL defaults. Optional-field defaults, positional defaults, explicit null defaults, Boolean defaults other than `Boolean! = false`, required Boolean without a default, Boolean lists, nullable elements, nested lists, input-object values, custom scalars, Float, ID, and unsupported coercions MUST be rejected in the v1 argument profile. This restriction deliberately keeps conversion exact and cross-target parity tractable. New shapes require a semantic profile revision with cross-form conformance evidence. GraphQL descriptions and field names do not implicitly alter grammar.

Strings preserve the input token exactly. Empty strings are valid string values. Int accepts decimal `0` or `-?[1-9][0-9]*` in the signed 32-bit GraphQL Int range; leading plus, leading zero, negative zero, whitespace, fractional/exponential notation, overflow, and locale-dependent syntax fail. Enums accept exact, case-sensitive declared names. No trimming, normalization, path resolution, interpolation, numeric guessing, comma splitting, or Boolean text coercion occurs. Host adapters must not silently replace invalid native argument encoding with Unicode replacement characters; invalid host encodings are rejected at the boundary.

### 3.3 Exclusive groups and other rules

`@exclusive(group: ...)` defines at most one supplied member of a command-local group. Group names follow GraphQL name syntax; every group has at least two distinct fields. V1 permits each field in at most one group. All group members MUST be optional, have no default, and preserve absence in normalized values. Required members and defaulted switches are rejected; otherwise presence semantics would be lost after defaults. An optional Boolean member, when supplied, is literally true. Repeated list options count as one supplied member, not one per occurrence. Aliases are one field. Required-one-of, dependent defaults, conditions, arbitrary executable predicates, and general-purpose logic are out of scope.

Because group presence is represented by property existence in the normalized object, the parser, JSON Schema, and Zod can agree on valid normalized inputs without hidden presence state. If a future profile introduces defaulted exclusive members, it must introduce an explicit presence model or other lossless representation and demonstrate equivalent validation.

Custom application validation takes a validated invocation and returns application-level success/failure outside `parseCli`. It MUST NOT alter canonical parsing behavior, inject undeclared defaults, silently reinterpret tokens, or imply generated schemas validate business rules. If a rule is expressible using distinct command field declarations, declare it there rather than adding a hook. Application refinements with public cross-target meaning belong in a future versioned semantic profile, not arbitrary code passed to the parser.

## 4. Normative CLI grammar

All conforming backends must accept and reject the exact same `argv` token sequences, standalone controls, option forms, and strict integer literals. Figure 4.1 shows the top-level token grammar for `cli/v1` invocations before sections 4.1–4.4 specify scanning, precedence, and diagnostics.

```mermaid
railroad-ebnf-beta
title "cli/v1 Invocation and Leaf Token Grammar"
invocation = root_control | command_path ( branch_help | leaf_body ) ;
root_control = "--help" | "-h" | "--version" ;
branch_help = "--help" | "-h" ;
leaf_body = [ "--help" | "-h" ] | ( leaf_token )* [ "--" ( positional )* ] ;
leaf_token = long_flag "=" value | long_flag value | short_flag value | long_switch | short_switch | positional ;
int_literal = "0" | [ "-" ] nonzero_digit ( digit )* ;
```

_Figure 4.1. Railroad grammar for `cli/v1` invocations, standalone controls, leaf flags, and strict 32-bit integer literals._

Each stage of this grammar—token validation, control resolution, leaf scanning, and post-scan checks—is normative across all realizations.

### 4.1 Input and controls

The parser accepts an immutable sequence of already-tokenized strings, excluding the executable and host launcher. Token indices are zero-based. It never splits on spaces, reads a shell, opens response files, or expands glob patterns. Reject tokens containing NUL or invalid Unicode scalar sequences before command resolution, reporting the lowest invalid index. The empty string is a legitimate token, not an absent one.

Command resolution consumes exact command path segments from the beginning. At an unresolved branch, end of input is `cli.missing_command`; an unmatched next segment is `cli.unknown_command`. `--help` or `-h` as the sole remaining token at root or a recognized branch/leaf requests help for that exact node. Root-only `--version` as the sole token requests the declared tool version. These are successful control actions, not commands, and invoke no application handler. The controls are deliberately standalone: at a leaf, an unconsumed reserved control mixed with other tokens before `--` yields `cli.unexpected_control`; before leaf selection at a branch it is an unmatched command unless it is the sole valid help token. After `--`, control-looking tokens are ordinary positionals. A string option can receive control-looking text using `--name=--help`.

### 4.2 Scanning a leaf command

Scan left-to-right, starting with options enabled. Recognize `--` as a delimiter only when encountered as the next scanning token with options enabled; it disables further option interpretation and is not a positional. Subsequent `--` tokens are ordinary positionals. `-` is an ordinary positional (or scalar value). Options and positionals may be interleaved; positionals are assigned by declared index, with a final rest collecting remaining positional tokens in order. No hidden positional reservation or backtracking occurs.

The following forms are supported before the delimiter:

- `--name value` and `--name=value` for value-taking long flags; split at the first equals sign.
- `-s value` for value-taking short aliases.
- `--switch` and `-s` for Boolean presence switches, with no value.
- Repetition of a value-taking list flag to append exactly one item per occurrence.

Short clusters, attached short values, short `=value`, automatic `--no-` aliases, long abbreviation, and implicit Boolean text arguments are not supported. An undeclared `--no-foo` is an unknown option; a separately declared flag of that spelling behaves as declared. An exact known long Boolean with `=...` produces `cli.unexpected_value`, even for `=true`, `=false`, or empty. Unrecognized option-looking tokens (any token beginning with `-` and longer than one character) produce `cli.unknown_option`, except for the negative Int positional rule below. A `--name=value` for an unknown long flag produces `cli.unknown_option`.

A separate value-taking flag consumes its next token only if that token does not look like an option, is exactly `-`, or matches `^-[0-9]+$` and the expected element type is Int. Otherwise it produces `cli.missing_value` at the flag index without consuming the next token; this includes a bare `--`. Use the equals form for dash-prefixed string values or enum tokens; after a positional delimiter strings are taken literally. A negative decimal candidate before `--` is interpreted as the next positional only if that positional expects Int; it is then subjected to strict Int validation, even when out of range or noncanonical. A valid short alias cannot conflict with this negative decimal syntax. After `--`, all values are ordinary positional tokens and use their declared type conversion rules.

A scalar field may be supplied at most once, including across aliases; repeated Boolean switches are duplicate options. A list flag may repeat across aliases; order is preserved. Rest positionals are always lists and receive one item per token. Detect duplicate scalar options immediately after resolving the spelling and before value inspection. For first occurrences, reject invalid form, missing value, or invalid conversion before committing the value to the normalized field. Report an unexpected positional immediately if none can receive it. No last-wins policy or speculative parse is permitted.

### 4.3 Validation order and diagnostics

After token validity and command/control resolution, scanning returns the first error encountered left-to-right. On successful scan, check exclusive groups by ascending ASCII group name, then required fields (positionals in index order followed by required flags in ascending long-name ASCII order), then materialize defaults. Figure 4.2 illustrates this validation pipeline and where each diagnostic class short-circuits.

```mermaid
flowchart LR
  TOK["1. Token validity"] -->|"NUL / bad scalar"| E1["cli.invalid_token"]
  TOK --> CMD["2. Command & control"]
  CMD -->|"missing / unknown / mixed control"| E2["cli.missing_command / cli.unknown_command / cli.unexpected_control"]
  CMD -->|"--help / --version"| CTRL["Control action (no handler)"]
  CMD --> SCAN["3. Left-to-right leaf scan"]
  SCAN -->|"bad flag / missing val / bad type / dup / extra pos"| E3["cli.unknown_option / missing_value / invalid_type / ..."]
  SCAN --> EXCL["4. @exclusive groups (ASCII)"]
  EXCL -->|"2+ members supplied"| E4["cli.mutually_exclusive"]
  EXCL --> REQ["5. Required fields (pos index, then flag ASCII)"]
  REQ -->|"absent required"| E5["cli.missing_required"]
  REQ --> DEF["6. Materialize defaults -> CliAction"]
```

_Figure 4.2. Normative validation precedence and short-circuit diagnostics for `parseCli`._

For an exclusive conflict, report the group, supplied field names ordered by first occurrence, and token index of the second distinct supplied member; if a group has more than two members the field list includes all supplied members. For missing required fields, report the first field according to the above order. Help/version bypass command argument validation only under the explicit standalone control rules.

Errors are a discriminated stable taxonomy. Human wording may evolve with an emitter revision; machine consumers use code and structured coordinates, not message scraping.

| Code                        | Required structured details beyond code                                        |
| --------------------------- | ------------------------------------------------------------------------------ |
| `cli.invalid_token`         | tokenIndex                                                                     |
| `cli.missing_command`       | commandPrefix (possibly empty)                                                 |
| `cli.unknown_command`       | commandPrefix, tokenIndex                                                      |
| `cli.unexpected_control`    | command, tokenIndex                                                            |
| `cli.unknown_option`        | command, tokenIndex                                                            |
| `cli.duplicate_option`      | command, field, tokenIndex, firstTokenIndex                                    |
| `cli.missing_value`         | command, field, tokenIndex of flag                                             |
| `cli.unexpected_value`      | command, field, tokenIndex of flag                                             |
| `cli.invalid_type`          | command, field, tokenIndex of value (flag index for equals form), expectedType |
| `cli.unexpected_positional` | command, tokenIndex                                                            |
| `cli.mutually_exclusive`    | command, group, fields, tokenIndex                                             |
| `cli.missing_required`      | command, field                                                                 |

_Table 4.1. Normative runtime diagnostic codes and required structured fields._

For every listed code the normalized diagnostic has precisely the named fields plus `code`; language-specific error wrappers may contain separately identified message/usage. `command` is the canonical dotted leaf ID; `commandPrefix` is the recognized dotted prefix or empty string. `expectedType` is `String`, `Int`, or the declared enum name (or its element type for lists). Field names are SDL names. No raw token text, arbitrary handler data, or secrets are echoed in structured errors, generated messages, usage, or protocol records by default. Render usage for the recognized leaf or branch, falling back to root when none is known. Compile-time diagnostics are a separate stable namespace with declaration coordinates, not runtime `cli.*` errors.

The parser MUST be total on validly typed finite input sequences under available resources: no throws for user syntax errors, no process exit, and no partial invocation. Resource exhaustion is an operational failure, not an invalid-arguments verdict or license to silently truncate. Scanning SHOULD be linear in input token bytes and occurrences, plus declared-contract validation/output work. There are no arbitrary hidden argv, rest, or repeated-list ceilings. Host allocation failures remain host failures. Implementations MUST NOT use unbounded recursion on token count.

### 4.4 Fixed examples

For the sample `qw` contract (all tokens below exclude the executable):

| argv                               | Expected outcome                                                           |
| ---------------------------------- | -------------------------------------------------------------------------- |
| `install`                          | Success; `allowDirty`, `skipSync`, `quiet` are false; other fields absent. |
| `install --root --quiet`           | `cli.missing_value` at index 1.                                            |
| `install --root=-example`          | Success; root is `-example`.                                               |
| `install --root=`                  | Success; root is the empty string.                                         |
| `install --quiet --quiet`          | `cli.duplicate_option` at index 2.                                         |
| `install -q --quiet`               | `cli.duplicate_option` at index 2.                                         |
| `install --quiet=false`            | `cli.unexpected_value` at index 1.                                         |
| `install -- --quiet`               | Success; manifestPos is `--quiet`, quiet is false.                         |
| `install manifest --manifest=x`    | `cli.mutually_exclusive` for manifestSource, index 2.                      |
| `install --help`                   | Help for `install`; no invocation.                                         |
| `install --help --quiet`           | `cli.unexpected_control` at index 1.                                       |
| `warpspace`                        | `cli.missing_command` with prefix `warpspace`.                             |
| `warpspace --help`                 | Help for branch `warpspace`.                                               |
| `warpspace.verify`                 | `cli.unknown_command` at index 0.                                          |
| `warpspace verify --mode FULL a b` | Success; mode FULL, roots `["a", "b"]`.                                    |
| `warpspace verify`                 | `cli.missing_required` for roots.                                          |
| `--version`                        | Root version action, version `1.0.0`.                                      |

_Table 4.2. Normative input-to-outcome test vectors for the illustrative `qw` contract._

Every conforming backend must reproduce these exact outcomes and diagnostic coordinates.

## 5. Canonical CLI IR and fingerprint

The Canon is a versioned serialization of all supported observable contract semantics, not a TypeScript AST. Implementations MUST publish a machine-readable schema, decoder, validator, canonicalizer, and precise format documentation for `wesley.cli.canon/v1`. A decoded artifact is untrusted until version, shape, semantic invariants, and identity have been checked. Reject unknown fields, duplicate JSON keys (before conversion to an ordinary map), unsupported versions/features, unresolved references, and noncanonical serialization on the strict artifact path. Do not silently drop unknown fields. No language-specific code or opaque evaluator is admitted.

The v1 top-level model contains `format` (the identifier above), `profile` (`cli/v1`), `tool`, `commands`, `results`, and `types`. `tool` contains authored name/version/intent and optional description; `commands` contains canonical dotted IDs and path segments, argument domain IDs, declared effect claims, descriptions, normalized field binding/default/type records, exclusive groups, and resolved result IDs/versions; `results` contains result identities and root type references; `types` contains the reachable normalized structural type graph (enum and output object declarations with explicit field types/nullability/list element types). Exact wire keys and variant schema MUST be ratified with the first format fixture before a stable public format is advertised; this is a bounded format-definition deliverable, not discretion to change the normative grammar. The serialized model contains no source file paths, locations, timestamps, emitter versions, platform information, or environment data. The profile identity fixes all grammar and diagnostic rules in this RFC. Revisions that change accepted behavior require a new profile identity; a compatible representation-only change may use a new format version.

Canonicalize semantic sets by explicit keys: commands by dotted ASCII ID; flag fields by long spelling; positionals by index; exclusive groups by group name and members by field name; result identities by ID/version; types, fields, and enum members by GraphQL name. Sort command emitted-result sets by result identity. Preserve command path order, list occurrence order at runtime, and any other genuinely ordered data. Normalize redundant defaults only where the profile defines them as equivalent; preserve omitted vs explicitly declared default when meaning differs. Store no meaningless declaration order. Preserve authored prose and default string content exactly; do not normalize Unicode or whitespace inside strings. Include user-visible documentation and metadata in the identity because they affect generated artifacts; an equivalent token grammar with changed help prose is not the same full contract. Name normalization and type aliases beyond this profile are not implied.

Use RFC 8785 JSON Canonicalization Scheme (JCS) over the admitted JSON data (well-formed Unicode, no nonfinite numbers, only exactly representable numeric constants). For non-ASCII JSON property sorting JCS uses UTF-16 code-unit ordering; do not substitute UTF-8 byte order or a host map's order. In v1, semantic keys/identifiers are ASCII; Unicode content remains intact. The Canon bytes are UTF-8 with no BOM or trailing newline. Identity is lowercase hex SHA-256 of `UTF8("wesley.cli.canon/v1") || 0x00 || canonical_bytes`. Figure 5.1 shows how source-independent Canon bytes are separated from source provenance before hashing.

```mermaid
flowchart LR
  MOD["Admitted CLI Model"] --> SORT["Deterministic Key & Set Sort"]
  SORT --> JCS["RFC 8785 JCS (UTF-8, no BOM/LF)"]
  JCS --> PRE["Prefix: wesley.cli.canon/v1 || 0x00 || bytes"]
  PRE --> SHA["SHA-256 -> Canon Fingerprint"]
  PROV["Source paths, L1 digest, emitter build"] -. "external metadata" .-> MAN["Provenance Manifest"]
  SHA -.-> MAN
```

_Figure 5.1. Canonicalization and domain-separated SHA-256 fingerprint pipeline for `wesley.cli.canon/v1`._

The fingerprint is external metadata, not a self-referential field. It identifies a normalized full contract within this profile, not arbitrary program equivalence, the original SDL spelling, a tool binary, or a proof of correctness.

Separate identities MUST be recorded for input/L1 content, Canon content, emitter version/build identity, options, and output bytes. Two equivalent source reorderings may share a Canon fingerprint while having different source provenance. Default and optional generation modes must preserve the same Canon identity. Re-emission of the same Canon from another source path MUST yield identical semantic artifacts; source-specific provenance may differ. A language backend can declare the profiles it supports; unsupported contracts fail closed at generation, with a structured reason. A backend is forbidden to weaken a semantic rule to fit its runtime or type system.

## 6. Generated TypeScript and shared schemas

`wesley-cli-typescript` is a pure host-independent native realization. It emits strict ESM TypeScript with zero runtime dependencies in default mode. The parser does not depend on Node's `parseArgs`, a host adapter, Zod, or Parley-vous. Consumers may supply host argv at their own boundary. Generated files MUST compile with `strict`, `noUncheckedIndexedAccess`, and `exactOptionalPropertyTypes`; no `any`, unchecked casts of raw input, unguarded indexing, `eval`, dynamic code execution, or placeholder functions. `unknown` is appropriate at genuine untrusted boundaries. Use readonly argument and action types; readonly does not imply deep runtime freezing. Own-property semantics must be used throughout; hostile names such as `__proto__` cannot produce prototype mutation or inherited-field acceptance. GraphQL reserved identifiers that are invalid SDL must be rejected earlier. Escape emitted literals using a tested syntax-safe encoder.

Default outputs:

| Artifact                               | Contract                                                                                                                      |
| -------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `cli.types.ts`                         | Named command argument/result types, `CliArgs`, `CliAction`, and discriminated diagnostics.                                   |
| `cli.parser.ts`                        | `parseCli`, `renderUsage`, pure runtime behavior, and deterministic control actions.                                          |
| `cli.schemas.ts`                       | Static JSON Schema objects for each normalized argument domain, the invocation union, and each declared result payload.       |
| Canon artifact and provenance manifest | Versioned semantic source, identity, source/target provenance, and exact output inventory under the Wesley compiler contract. |

_Table 6.1. Default files emitted by `wesley-cli-typescript`._

A shared language-neutral schema emitter produces argument/result schema semantics once; the TypeScript emitter serializes that output, not a second schema interpretation. Optional standalone `.schema.json` files may be added later or emitted as an explicitly inventoried format from identical schema objects.

Listing 6.1 shows the illustrative TypeScript public surface emitted for `qw`.

```ts
// Illustrative — proposed TypeScript public surface.
export interface InstallArgs {
  readonly manifestPos?: string;
  readonly manifestFlag?: string;
  readonly root?: string;
  readonly lock?: string;
  readonly allowDirty: boolean;
  readonly skipSync: boolean;
  readonly quiet: boolean;
}

export interface VerifyArgs {
  readonly mode: "FAST" | "FULL";
  readonly roots: readonly string[];
}

export type CliArgs =
  | { readonly command: "install"; readonly args: InstallArgs }
  | { readonly command: "warpspace.verify"; readonly args: VerifyArgs };

export type CliAction =
  | { readonly kind: "command"; readonly invocation: CliArgs }
  | { readonly kind: "help"; readonly command: string | null; readonly text: string }
  | { readonly kind: "version"; readonly version: string };

export type ParseResult =
  | { readonly ok: true; readonly value: CliAction }
  | { readonly ok: false; readonly error: CliError };
```

_Listing 6.1. Illustrative generated TypeScript action, argument, and parse-result types._

`CliError` contains a discriminated structured diagnostic and separately rendered `message`/`usage`. `parseCli(argv: readonly string[]): ParseResult` returns an action or a typed error. `renderUsage(command?: string): string` accepts a recognized dotted leaf or branch ID, or no ID for root, and is pure; unknown caller-supplied IDs return root usage. Command success always includes fully normalized argument values. Help text uses LF, no ANSI/terminal width detection, a fixed profile-defined ordering, tool and command paths, intent, available children, declared positional arities, flag aliases, defaults, enum alternatives, exclusive groups, and reserved controls as applicable. Exact prose templates may be target-specific but the facts, ordering, and recognized node must agree; the TypeScript backend publishes golden help text. Host entrypoints render/exit explicitly. No usage text is printed during parsing.

Static TypeScript types encode the admitted structural shapes and command tags. They may overapproximate dynamic constraints (32-bit Int, nonempty list, mutual exclusion), so a structurally assignable object is not necessarily a valid normalized invocation. `parseCli` is the constructor for argv-derived validated values. Do not use a type assertion or brand to claim that arbitrary caller-created values are validated. Consumers accepting arbitrary JSON values must use an appropriate validator.

### 6.1 JSON Schema semantics

Use JSON Schema Draft 2020-12 as the default schema dialect, with closed objects (`additionalProperties: false`), required fields as defined by normalized presence, scalar types/Int bounds, enum membership, list items and `minItems: 1` for arguments, and literal true for optional Boolean switches. For each exclusive group, reject all pairs of simultaneously present properties using `not` with `required` over each pair (composed by `allOf`). This implements at-most-one, not exactly-one. Defaults may be documented via `default` but validation MUST NOT materialize them. Argument schemas validate normalized JSON data, never raw argv; input coercion and application rules are outside their scope. Invocation schema is a closed tagged union keyed by `command` using `const` and `oneOf`; each arm binds its own argument schema. Help/error control structures are not argument-domain payloads.

Result schema roots are explicitly named output objects with fields that take no arguments. V1 admits String, Boolean, Int, enums, output objects and lists with GraphQL nullability (including nested list shapes); no Float, ID, custom scalar, union/interface, or recursive result graph is admitted until the shared structural target and adapter profiles prove exact support. All declared output object fields are present, including nullable fields whose values may be null; nullable list elements remain nullable. Lists may be empty. Object shapes are closed and nested references resolve within the schema document using deterministic, portable local definitions or equivalent lossless representation. This payload model is not a GraphQL execution response with partial selections. Generated result types are exact to that structural mapping, including required nullable properties; runtime validation is supplied by the schema/optional validators, not by the argument parser.

Result identity `(id, version)` is metadata paired with its exact payload schema. It does not inject `_schema`, envelope metadata, `kind`, or `ok` fields absent from the contract; the adapter follows its protocol's envelope rules. Never generate placeholder schemas or silently omit unsupported constraints. Do not promise compatibility with every JSON Schema validator or all Parley-vous subsets. Pin dialect, validator versions and configuration (no coercion, removal of additional properties, or default insertion), then demonstrate supported semantics against witnesses. If an existing Wesley target cannot realize the profile, use a narrow explicit adapter or block the affected integration; do not create an independent interpretation of the CLI rules.

## 7. Opt-in integrations

### 7.1 Zod (`--zod`)

The optional `cli.zod.ts` exports validators over normalized argument domains/invocations and declared result payloads. Base files and their bytes remain unchanged; only mode-specific files and provenance change. Reuse pinned `wesley-zod`/`ContractSchema` facilities where they faithfully support the profile. The CLI semantic layer supplies the exact group-presence and normalized-shape predicates; no duplicated token parser and no independent SDL traversal. Generated validators must be strict, noncoercing, nontransforming, reject unknown properties and explicit undefined for optional fields, and preserve successful input data semantically. Validate own data properties and JSON-domain inputs; exotic JS objects/getters/proxies are not promised portable JSON semantics. On normalized JSON test inputs, Zod and JSON Schema must accept and reject exactly the same cases, and every parsed command invocation must satisfy both. No Zod default insertion on normalized objects. Type-level inference checks must distinguish structural assignability from proof of dynamic constraints.

The original proposal names `emit_contract_zod` and Zod 4. Their exact APIs, version and dependency requirements must be confirmed at pinned commits. A successful build MUST record those versions; Zod is a runtime dependency only for consumers of the optional module. If existing APIs cannot generate exact strict objects or group validation, demonstrate the gap, add the narrowest supported adapter or defer the mode. Generated output may not coerce data to manufacture parity.

### 7.2 Parley-vous (`--parley-vous`)

The optional `cli.parley.ts` emits tool/command metadata and per-command allowed result schema associations from the Canon, using the pinned public Parley-vous writer API. It MUST NOT parse argv a second time, derive effects from names, expose unauthorized result associations, or let a protocol layer change parser verdicts. The adapter is a thin translation from one `ParseResult` into protocol startup/action handling. On help/version, no application command handler runs; behavior of protocol initialization for these controls must be explicitly pinned and tested. Invalid arguments must produce the protocol-prescribed startup failure and exit status, without fabricating successful resolution, a successful run, a receipt of execution, or throwing an untyped raw error as a substitute for protocol emission. Application errors are separate from parser errors.

The original RFC cites `defineTool`, `emits`, `resolved`, `run.bootstrap()`, and `startup.arguments_invalid` exit status 3. Treat these as integration hypotheses until verified against a pinned Parley-vous release/source and specification. The integration witness MUST demonstrate the exact actual order of calls, records, schema envelope, exit codes, handling of help/version, and command-to-result authorization; if the protocol requires an actual failure record, emit it before exit. Do not assume that throwing before bootstrap emits anything. If protocol limitations prevent per-command associations, either expose distinct tool definitions through a documented adapter preserving command-level authority or refuse integration pending a protocol enhancement. Do not silently union allowed results for unrelated commands. Only claim output validation/settlement guarantees actually evidenced by the pinned writer; this RFC defines schema and association, not a replacement protocol.

If the supported protocol schema subset cannot express a result shape losslessly, refuse the optional mode for that contract; default TypeScript and JSON Schema generation remain valid. The adapter MUST preserve result IDs/versions and payload types, and integrate with the actual Parley-vous version and validation policy. In particular, no assumption that arbitrary JS-number JSON roundtrips wide integer payloads is allowed; v1 Int is explicitly 32-bit. Zod and Parley-vous must compose without importing each other or changing the base parser. Do not create a second semantic registry for protocol adapters.

## 8. Evidence, compatibility, and delivery

### 8.1 Language-neutral conformance corpus

Publish hand-authored, versioned fixtures with explicit expectations independent of generated code, including valid/invalid SDL and L1 cases, expected normalized Canon bytes/fingerprints, raw argv, normalized invocation or structured diagnostics, controls, expected usage facts, schema-valid/invalid normalized data, and result payload vectors. No generated implementation is the sole oracle. The corpus has its own version and digest tied to the profile. Every future emitter must pass the exact same applicable vectors; compare normalized JSON and structured diagnostic fields rather than host object layouts or human prose. Golden help facts and target-local golden text distinguish semantics from formatting.

Include witnesses for: invalid GraphQL directive locations/defaults; missing IR information; branch/leaf collision; unknown and duplicate options; alias collisions; required/optional/rest ordering; repeated list order; numeric boundaries and lexical rejections; empty values; dash-prefixed values; nested command paths; controls and delimiter; defaults and exclusive-group rejection; multiple failures and diagnostic precedence; Unicode and escaping; source-order invariance; unsupported scalars; schema closure and explicit null; invalid enum and bounds; result ID/version collision and unreferenced results; command-to-result authorization; hostile identifiers; empty input; large argv/rest input; and invalid Canon versions, digest, duplicate JSON keys, and references.

Property tests permute only independent options or complete option-value blocks where semantics cannot change: preserve command path, token pairing, positional order, list occurrence order, delimiter context, and control status. Compare results only when the transformation preserves those conditions. Assert that successful commands satisfy generated argument schemas; when optional Zod is enabled, assert agreement for both positive and negative normalized-domain vectors, including default presence and group constraints. Add seeded adversarial/fuzz tests that demonstrate no syntax-error throws or host mutation. Every new or materially changed behavior witness MUST be calibrated with an observed negative (failing old behavior, injected fault, or equivalent), then pass. Record the negative and positive evidence. Property testing alone is not a formal proof.

### 8.2 Reproducibility and manifests

Honor the pinned Wesley external-target provenance contract rather than redefining it. Extend via its supported mechanisms with an inventory of Canon fingerprint, L1/source digests, profile and format versions, generator/build revision and dependencies, emitter identity, mode flags, corpus digest, and sorted relative output paths with content digests. If the contract has no extension mechanism, use an explicitly versioned sidecar rather than changing the existing manifest schema unilaterally. Manifest self-digest is excluded from its own inventory. Avoid absolute paths, wall clocks, random IDs, machine usernames, or ambient host details in reproducible outputs. Normalize output text to UTF-8 LF. Preserve exact source-specific provenance separately from the canonical semantic digest.

Run emission twice from clean, distinct working directories with identical pinned inputs, across the supported host matrix; compare all deterministic artifact and manifest bytes. Compare base files across `default`, `--zod`, `--parley-vous`, and both enabled; they MUST remain byte-identical. Optional outputs and manifest mode metadata may differ. Verify output inventory, no traversal or write outside the declared output root, and stale-file handling limited to paths owned by the previous verified manifest. Failed validation/emission MUST NOT publish a valid-looking partial artifact set or advance the manifest; stage and verify before publication, with a recoverable/fail-closed publication policy. Do not claim atomic multi-file visibility unless actually implemented and witnessed.

### 8.3 Test and host matrix

The target-owned witness lowers real SDL through a pinned Wesley binary, validates the Canon, emits all supported modes, typechecks, and runs the generated parser and adapter fixtures. Default TypeScript must demonstrate zero runtime package dependencies and no host APIs. Declare tested TypeScript/module-resolution configuration and supported runtime versions. Exercise at least pinned Node and Bun for a host-independence claim; Deno support is claimed only after a Deno witness. Generator builds must be deterministic on declared platforms; unsupported platforms are named, not inferred. Verify under the integration-pinned validator configurations. The corpus and generator tests live in the target repository, not as tautological emitted tests; consumer-specific behavioral/dispatch tests remain the consumer's responsibility.

### 8.4 Bootstrap, stale generation, and pilot

Check generated artifacts and provenance into bootstrap consumers such as `qw`, so running the tool does not require Wesley or the generator. A pinned prebuilt generator or verified hermetic generator image provides a one-way bootstrap path; the generator's build cannot require a `qw` version that requires its own fresh output. Document the dependency DAG and a clean-checkout recovery procedure.

Tier 1 consumer checks are fast, offline inventory/source/manifest consistency checks and do not invoke the generator; they detect stale or altered tracked inputs/outputs but do not prove regenerability. Tier 2 generation checks use a pinned hermetic environment (Wesley, generator, emitter, dependencies, and options), regenerate offline, and byte-compare all owned artifacts. They run at CI generation/release gates and explicitly on demand. An unavailable generator or mismatched version fails the applicable gate; do not rewrite files just to make a check pass.

Migrate a real `qw` command slice only after the shared corpus passes, using a parity inventory of old invocations, argument values, exit behavior, error meanings, and protocol records. Differences such as duplicate rejection, standalone help, or Boolean coercion are deliberate migrations only after review. Preserve existing supported behavior or record/approve the breaking change; do not quietly replace production semantics. Confirm the generated artifacts actually drive the dispatch path rather than coexist with an active legacy parser. The acceptance witness names pinned revisions and demonstrates both successful execution and invalid argv behavior on the integrated path. A modeled fixture alone is not consumer adoption.

### 8.5 Delivery gates and nonclaims

Release readiness is gated on seven sequential witness milestones. Figure 8.1 shows the dependency graph separating the mandatory base release path (`G0`–`G2`, `G5`, `G6`) from the optional `G3` (`--zod`) and `G4` (`--parley-vous`) integration gates, and Table 8.1 summarizes each gate's required witness.

```mermaid
flowchart LR
  G0["G0: L1 Capability"] --> G1["G1: Canon & Corpus"]
  G1 --> G2["G2: TS Base"]
  G2 --> G5["G5: Reproducibility"]
  G2 -. "optional" .-> G3["G3: Zod"]
  G2 -. "optional" .-> G4["G4: Parley-vous"]
  G3 -.-> G5
  G4 -.-> G5
  G5 --> G6["G6: qw Adoption"]
  G6 --> BASE["Base Release"]
  G3 -.-> FULL["Full Integration Release"]
  G4 -.-> FULL
  G6 --> FULL
```

_Figure 8.1. Delivery gate dependency graph for base-only and full-integration releases._

| Gate                        | Required witness                                                                                            |
| --------------------------- | ----------------------------------------------------------------------------------------------------------- |
| G0 — IR capability          | Pinned actual L1 fixture carries the accepted structural profile; dependency gaps tracked.                  |
| G1 — Canon                  | Format schema, canonical bytes, semantic invariants, fingerprint vectors, rejection vectors, shared corpus. |
| G2 — TS base                | Generated artifacts typecheck and run, grammar/schema parity, Node/Bun coverage, dependency-free runtime.   |
| G3 — Zod (optional)         | Pinned public API, exact normalized-domain parity and base-mode invariance.                                 |
| G4 — Parley-vous (optional) | Pinned protocol, correct startup/control/result behavior and exit statuses, allowed emissions.              |
| G5 — Reproducibility        | Clean-directory/host matrix and mode invariance; provenance and stale-check witnesses.                      |
| G6 — Adoption               | Real pilot path, approved compatibility deltas, bootstrap DAG and consumer release checks.                  |

_Table 8.1. Delivery gates and required witness evidence for `wesley-cli` and `wesley-cli-typescript`._

Base-only release requires G0, G1, G2, G5 for enabled modes, and G6 base adoption. Full integration claim requires all gates. A named release artifact, with evidence at its exact revision, is the dependency boundary for downstream adoption; merging a task or publishing a draft does not satisfy it. Any later backend must publish its own profile declaration and conformance witness before being called compatible. No release, migration, formal proof, or live implementation is claimed by this RFC.

## 9. MUST / SHOULD / COULD / DON'T

**MUST** keep CLI semantics outside Wesley core; publish the versioned Canon and independent corpus; use legal SDL; fail closed on unsupported semantics; emit one pure parser; preserve exact absence, defaults, diagnostic codes, and declared result associations; gate integrations on pinned actual API evidence; prove reproducibility and pilot adoption before release.

**SHOULD** co-locate the first semantic compiler and backend; reuse structural emitters through pinned public boundaries; prefer a Rust compiler implementation when practical; keep host wrappers trivial; preserve the user-facing `wesley` executable through any package migration; make evidence cheap to reproduce.

**COULD** add native Rust/Python emitters, shell completion or documentation targets, a CLI contract diff tool, and richer versioned semantics after the base release has evidence. These are not implied acceptance criteria for v1.

**DON'T** build a CLI framework, embed application predicates in the Canon, derive safety from metadata, invent protocol calls, require an optional dependency in base code, accept silent coercion, generate self-fulfilling tests, ship unverified backend names, or reopen Weslaw under a different name.

## 10. SENSEI WISDOM™

The emitter is not the authority. The semantic contract is. A parser that accepts more than its contract is not friendlier; it is a different language. A schema that rejects a value the parser returns is not extra safety; it is evidence of drift. A fingerprint identifies meaning only to the extent that the Canon defines meaning. And a conformance corpus is strongest when its witnesses can falsify every realization, including the first one.

## 11. COOL IDEAS™ — explicitly nonblocking

- **Semantic CLI diff:** Compare two Canon artifacts and classify removed commands, changed defaults, narrowed accepted inputs, diagnostic changes, changed effect claims, and result-contract changes before a release; conservative unknowns require review.
- **Translation receipts:** Publish emitter identity, Canon fingerprint, conformance corpus digest, and exact witness results as inspectable provenance, not a purported formal proof.
- **Parser observatory:** Show the token-by-token trace, bound field, and rejecting rule without revealing raw tokens by default; deterministic traces are opt-in diagnostics and must not change behavior.
- **Portable completions and docs:** Generate Bash/Zsh/Fish scripts, man pages, Markdown, and interactive command explorers from one Canon; treat dynamic filesystem/network suggestions as external effects.
- **Invocation builder:** Produce a typed argument-to-argv encoder with a roundtrip law `parse(encode(value)) = value` over a documented encodable subset; return typed refusal for unrepresentable values. Never generate shell source in place of argv.
- **Agent capability surface:** Derive an inspectable command/result catalog for tools and agents, with declared effects and required arguments; authorization remains a separate policy and no effect declaration is proof of safety.
- **Differential replay lab:** Run the same captured, redacted argv fixtures against old/new and cross-language realizations, with a first-divergence report and a machine-readable compatibility summary.
- **Canonical middle-layer reuse:** Extract a reusable domain-Canon pattern only after at least two independent domains demonstrate common machinery; do not prematurely generalize this into a universal compiler framework.

## Appendices

### References

- Superseded draft: `0001-wesley-typescript-cli.md` (James Ross and Gemini 4 Hydrogen, 2026-12-06; replaced by this Editor's Edition).
- Wesley compiler contract: [docs/topics/compiler/README.md](../topics/compiler/README.md) in Wesley; pin the applicable revision at G0.
- GraphQL specification: <https://spec.graphql.org/> — directive locations and input field default semantics.
- RFC 8785: <https://www.rfc-editor.org/rfc/rfc8785> — canonical JSON representation.
- JSON Schema 2020-12: <https://json-schema.org/draft/2020-12> — default validation dialect.
- SemVer 2.0.0: <https://semver.org/spec/v2.0.0.html>.
- Wesley native executable manifest: <https://github.com/flyingrobots/wesley/blob/main/crates/wesley-cli/Cargo.toml> (inspected blob noted above; publication and migration readiness not established).
- `wesley-zod`: <https://github.com/flyingrobots/wesley-zod> — pinned integration capability to be verified.
- Parley-vous: <https://github.com/flyingrobots/parley-vous> — pinned protocol integration capability to be verified.

### Review notes

This revision was accepted by [ADR 0001](../adr/ADR-0001-adopt-wesley-cli-canon.md) as a design decision, not a report that tests or integrations have run. It intentionally makes profile choices (strict controls, duplicate refusal, restricted data types/defaults, explicit result associations, canonical identity) that bind future implementation gates.

### Colophon

This Editor's Edition was authored on 2026-12-06 by James Ross with editorial review and conformance updates by Gemini 4 Hydrogen, superseding the initial TypeScript-only draft. Formatted to the house Markdown, Documentation, TypeScript, and Testing standards (`wide-md --check` clean).
