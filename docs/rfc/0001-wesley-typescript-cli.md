---
title: Wesley TypeScript CLI target (wesley-typescript-cli)
subtitle: External IR consumer for typed CLI parsers, domain types, JSON Schema, and optional Zod and Parley-vous bindings
summary: Design for an external Wesley IR target that compiles GraphQL SDL with CLI directives into typed TypeScript argument parsers, domain types, JSON Schemas, and optional Zod and Parley-vous bindings.
type: decision
status: draft
visibility: public
audience: Wesley maintainers, external target authors, and TypeScript CLI maintainers
authors: [James Ross, Gemini 4 Hydrogen]
created: 2026-12-06T16:00:40-08:00
related: [../README.md, ../topics/compiler/README.md]
---

# Wesley TypeScript CLI target (`wesley-typescript-cli`)

This RFC proposes `wesley-typescript-cli`, a standalone external Wesley target repository that compiles GraphQL Schema Definition Language (SDL) lowered through `wesley schema lower` into zero-dependency TypeScript CLI argument parsers, domain types, error types, and JSON Schemas, with opt-in `--zod` (via [`flyingrobots/wesley-zod`](https://github.com/flyingrobots/wesley-zod)) and `--parley-vous` output modes.

## Table of contents

- [Executive summary](#executive-summary)
- [1. Motivation and scope](#1-motivation-and-scope)
  - [1.1. Motivation](#11-motivation)
  - [1.2. Scope](#12-scope)
- [2. Architecture and repository placement](#2-architecture-and-repository-placement)
  - [2.1. Repository placement](#21-repository-placement)
  - [2.2. Compiler pipeline](#22-compiler-pipeline)
- [3. GraphQL directives and CLI grammar](#3-graphql-directives-and-cli-grammar)
  - [3.1. Directive set](#31-directive-set)
  - [3.2. Compile-time rules and runtime escape hatch](#32-compile-time-rules-and-runtime-escape-hatch)
- [4. Generated TypeScript outputs](#4-generated-typescript-outputs)
- [5. Optional `--zod` and `--parley-vous` modes](#5-optional---zod-and---parley-vous-modes)
  - [5.1. Optional `--zod` mode](#51-optional---zod-mode)
  - [5.2. Optional `--parley-vous` mode](#52-optional---parley-vous-mode)
- [6. Testing and verification strategy](#6-testing-and-verification-strategy)
  - [6.1. Compiler and property tests](#61-compiler-and-property-tests)
  - [6.2. Generated-artifact witness and determinism](#62-generated-artifact-witness-and-determinism)
- [Appendices](#appendices)
  - [Glossary](#glossary)
  - [Prior art](#prior-art)
  - [References](#references)
  - [Colophon](#colophon)

## Executive summary

Every TypeScript CLI in the Continuum stack (`qw`, `git-warp`, `warp-ttd`) repeats the same boilerplate: tokenizing `argv`, enforcing positional and mutually-exclusive flags, defining domain and error types, and keeping `parley-vous` result JSON Schemas synchronized with handler types. Rather than adding CLI semantics to Wesley's core crates or reviving Weslaw's YAML constraint layer (removed in `e6aaf00b`), `wesley-typescript-cli` sits as an external IR consumer alongside `wesley-typescript`, `wesley-rust`, and `wesley-zod`. Table 1 summarizes the design options considered.

| Option | Pros | Cons | Decision |
| --- | --- | --- | --- |
| Standalone `wesley-typescript-cli` repo consuming Wesley IR | Matches `wesley-typescript` / `wesley-zod` external-target model; independent release cycle; zero changes to Wesley core | Requires maintaining a separate repo and provenance manifest | **Recommended** |
| Monorepo inside `wesley-typescript` | Single checkout for TypeScript targets | Mixes Rust data/codec generation with CLI-specific `--zod` / `--parley-vous` flags and npm/Bun release cadence | Rejected |
| Hand-written per-CLI parsers + manual JSON Schemas | Zero codegen setup for small 1-command tools | Duplicates `argv` validation, usage text, domain types, and `parley-vous` schemas across stack CLIs | Rejected for multi-CLI stack |
| Hexagonal host-specific `argv` adapters (Node vs Bun vs Deno) | Separates runtime `parseArgs` calls behind ports | `argv` is already `readonly string[]`; separate adapters introduce flag-parsing drift for zero benefit | Rejected |

_Table 1. Design options evaluated for generating TypeScript CLI parsers from Wesley IR._

We recommend creating `wesley-typescript-cli` as a standalone repository that emits zero-dependency TypeScript + JSON Schema by default, with `--zod` delegating to `wesley-zod` (`emit_contract_zod`) and `--parley-vous` emitting `defineTool` and `emits` bindings.

## 1. Motivation and scope

Stack CLIs repeat argument parsing and schema boilerplate across repositories, so this RFC defines a single-source GraphQL-to-TypeScript-CLI pipeline with explicit boundaries.

### 1.1. Motivation

Stack CLIs (`qw`, `git-warp`, `warp-ttd`) share a common vertical slice: a command tree, typed options, usage diagnostics, domain result types, and machine-readable output schemas. Today, tools like `qw` hand-write argument loops, `UsageError` classes, and placeholder JSON Schemas separately, which invites drift between what a CLI accepts, what its handlers receive, and what `qw --schema` advertises. Wesley already lowers GraphQL SDL—including directive syntax—into a versioned JSON Intermediate Representation (`wesley schema lower`) and leaves directive interpretation to external consumer targets (`flyingrobots/wesley#857`, `flyingrobots/wesley#882`).

### 1.2. Scope

This RFC covers CLI `argv` parsing, typed `CLIArgs` containers, `CliError` types, JSON Schemas, and optional `--zod` and `--parley-vous` integration for TypeScript CLIs. It explicitly excludes reviving Weslaw's general-purpose YAML rule engine (`weslaw/v1`) or modifying Wesley's core structural compiler.

The goal is one authored `.graphql` contract per CLI that produces deterministic, runtime-validated TypeScript artifacts without coupling Wesley core to CLI conventions.

## 2. Architecture and repository placement

`wesley-typescript-cli` is organized as an external IR consumer repository so Wesley core remains structural and TypeScript CLI tooling evolves independently.

### 2.1. Repository placement

`wesley-typescript-cli` lives in its own repository (`~/git/wesley-typescript-cli`) rather than inside `wesley` or `wesley-typescript`, following the same pattern as `wesley-rust`, `wesley-typescript`, `wesley-json-schema`, and `wesley-zod`. Keeping `wesley-typescript-cli` separate isolates CLI-specific flags (`--zod`, `--parley-vous`) and npm/Bun release cadences from `wesley-typescript`'s Rust data and codec emitters.

### 2.2. Compiler pipeline

Wesley core parses SDL and emits the versioned IR without knowing about `--flag`, `@exclusive`, or `parley-vous`. Figure 1 shows how `wesley-typescript-cli` reads that lowered IR on standard input and fans out to the default and opt-in emitters.

```mermaid
flowchart LR
  SDL["Tool SDL (.graphql + directives)"] -->|"wesley schema lower"| IR["Wesley L1 JSON IR"]
  IR -->|"wesley-typescript-cli"| Model["Normalized CLI Model"]
  Model -->|"default"| Plain["parseCli() + CLIArgs + JSON Schema"]
  Model -->|"--zod (via wesley-zod)"| Zod["ContractSchema -> Zod 4 Validators"]
  Model -->|"--parley-vous"| Parley["defineTool() + emits + resolved()"]
```

_Figure 1. Compilation pipeline from GraphQL SDL through Wesley IR to TypeScript CLI artifacts._

`wesley-typescript-cli` emits target TypeScript files alongside a provenance manifest matching the [compiler contract](../topics/compiler/README.md). For tools like `qw` that bootstrap Wesley itself, the generated files are checked into the consumer repository so runtime execution has no dependency on `wesley`.

## 3. GraphQL directives and CLI grammar

A small, fixed directive set expresses CLI commands, flags, positionals, and mutual exclusion without turning GraphQL SDL into a general-purpose constraint language.

### 3.1. Directive set

`wesley-typescript-cli` defines six directives covering tool metadata, command entry points, positionals, flags, mutual-exclusion groups, and Parley-vous result envelopes. Listing 1 illustrates how a subset of `qw` would be declared in GraphQL SDL.

```graphql
# Illustrative — wesley-typescript-cli directives are proposed, not yet implemented.
directive @cliTool(name: String!, version: String!, intent: String!) on SCHEMA
directive @cliCommand(name: String!, intent: String!, idempotent: Boolean = true, network: Boolean = false) on OBJECT
directive @pos(index: Int!, rest: Boolean = false) on FIELD_DEFINITION
directive @flag(name: String!, short: String) on FIELD_DEFINITION
directive @exclusive(group: String!) on FIELD_DEFINITION
directive @parleyResult(id: String!, version: String!) on OBJECT

type InstallArgs @cliCommand(name: "install", intent: "Lock, sync, project runtime, and verify a WARPspace", network: true) {
  manifestPos: String @pos(index: 0) @exclusive(group: "manifestSource")
  manifestFlag: String @flag(name: "--manifest") @exclusive(group: "manifestSource")
  root: String @flag(name: "--root")
  lock: String @flag(name: "--lock")
  allowDirty: Boolean! = false @flag(name: "--allow-dirty")
  skipSync: Boolean! = false @flag(name: "--skip-sync")
  quiet: Boolean! = false @flag(name: "--quiet", short: "-q")
}

type InstallResult @parleyResult(id: "qw.install.result", version: "1.0.0") {
  kind: String!
  ok: Boolean!
  manifestPath: String!
  lockPath: String!
  root: String!
}
```

_Listing 1. Illustrative GraphQL SDL for `qw install` arguments and result schema using proposed CLI directives._

### 3.2. Compile-time rules and runtime escape hatch

Table 2 documents the exact semantics of each proposed directive and what the lowering pass rejects at compile time.

| Directive | Target | Semantics | Compile-time rejection |
| --- | --- | --- | --- |
| `@cliCommand` | `OBJECT` | Registers a top-level command (or dotted subcommand such as `"warpspace.sync"`) | Duplicate command names or empty `intent` |
| `@pos` | `FIELD_DEFINITION` | Binds a zero-based positional argument; `rest: true` collects trailing positionals | Gap in positional indices, or `rest: true` not last |
| `@flag` | `FIELD_DEFINITION` | Binds a `--long` flag and optional `-s` short alias | Duplicate `--long` or `-s` within the same command |
| `@exclusive` | `FIELD_DEFINITION` | Places fields into a named mutual-exclusion group; at most one may be supplied | Group containing fewer than two fields |
| `@parleyResult` | `OBJECT` | Marks a result payload and assigns its Parley-vous `_schema` `id` and `version` | Invalid semver in `version` or missing `id` |

_Table 2. Proposed GraphQL directives and compile-time validation rules._

Directives handle single-field bindings and named mutual-exclusion groups cleanly, while an optional hand-written `validate(parsed)` hook handles rare cross-command rules (such as requiring `--root` on `warpspace sync` while keeping it optional on `warpspace verify`). This avoids turning GraphQL directives into a general-purpose constraint language.

## 4. Generated TypeScript outputs

Generated code follows TypeScript strictness conventions: no `any`, `unknown` only at raw I/O boundaries, exhaustive discriminated unions (`switch` with a `never` check), and ESM imports. Rather than wrapping Node, Bun, and Deno in separate Hexagonal `ArgvPort` adapters, the generated parser accepts `readonly string[]` directly and runs a pure, host-independent tokenizer—eliminating runtime adapter drift while remaining trivial to test. Listing 2 shows the illustrative shape of the generated `CLIArgs` container and parser signature.

```ts
// Illustrative — generated TypeScript surface for a two-command CLI.
export type CliErrorCode =
  | "cli.unknown_command"
  | "cli.unknown_option"
  | "cli.missing_value"
  | "cli.unexpected_positional"
  | "cli.missing_required"
  | "cli.mutually_exclusive"
  | "cli.invalid_type";

export interface CliError {
  readonly code: CliErrorCode;
  readonly message: string;
  readonly usage: string;
}

export interface InstallArgs {
  readonly manifestPos?: string;
  readonly manifestFlag?: string;
  readonly root?: string;
  readonly lock?: string;
  readonly allowDirty: boolean;
  readonly skipSync: boolean;
  readonly quiet: boolean;
}

export type CliArgs =
  | { readonly command: "install"; readonly args: InstallArgs }
  | { readonly command: "init"; readonly args: InitArgs };

export type ParseResult =
  | { readonly ok: true; readonly value: CliArgs }
  | { readonly ok: false; readonly error: CliError };

export function parseCli(argv: readonly string[]): ParseResult {
  // Generated pure tokenizer + @exclusive checks + usage renderer.
  throw new Error("Illustrative stub");
}
```

_Listing 2. Illustrative generated `CliArgs` tagged union, `CliError` type, and pure `parseCli` entry point._

By default (without `--zod`), `wesley-typescript-cli` emits:

1. `cli.types.ts` — domain interfaces for each command's parsed arguments, the `CliArgs` discriminated union, `CliError`, and `@parleyResult` domain types.
2. `cli.parser.ts` — pure `parseCli(argv: readonly string[]): ParseResult` and `renderUsage(command?: string): string` with zero external dependencies.
3. `cli.schemas.ts` — static JSON Schema objects for every `@parleyResult` type (compatible with `ajv` and `parley-vous`).

Because `parseCli` is a pure function over `readonly string[]`, callers and tests never mock `process.argv`, clocks, or host APIs.

## 5. Optional `--zod` and `--parley-vous` modes

Two opt-in CLI flags layer ecosystem integrations onto the default output without forcing dependencies on tools that do not want them.

### 5.1. Optional `--zod` mode

When `--zod` is passed, `wesley-typescript-cli` lowers each `@cliCommand` input and `@parleyResult` type into a `ContractSchema` and delegates validator generation to [`flyingrobots/wesley-zod`](https://github.com/flyingrobots/wesley-zod) (`emit_contract_zod`). `wesley-zod` already emits Zod 4 schemas whose `z.infer` is statically verified against `wesley-typescript` declarations; `wesley-typescript-cli` adds `.refine(...)` clauses for `@exclusive` groups on top of the emitted `parseCli` output. Consumers that pass `--zod` take `zod` (`^4.0.0`) as a runtime dependency, while default builds remain dependency-free.

### 5.2. Optional `--parley-vous` mode

When `--parley-vous` is passed, `wesley-typescript-cli` emits a `cli.parley.ts` module exporting a pre-wired `defineTool(...)` specification (`intent`, `effects`, `emits` carrying the generated JSON Schemas) and a `resolved(args, command)` adapter that calls `parseCli` and throws a `CliError` before `run.bootstrap()` when `argv` is invalid.

Keeping `--zod` and `--parley-vous` as composable layers over one normalized CLI model prevents codegen logic from diverging across output modes.

## 6. Testing and verification strategy

`wesley-typescript-cli` verifies both its own compiler logic and its emitted TypeScript artifacts against fixed oracles, rather than generating tautological self-tests into consumer repositories.

### 6.1. Compiler and property tests

Unit and property tests verify IR lowering, `@pos` gap detection, duplicate `@flag` rejection, and `@exclusive` group validation on minimal Wesley IR fixtures. A property test checks that arbitrary valid flag and positional permutations parse identically regardless of flag ordering, and every new test or materially changed assertion is calibrated with one observed failure before passing.

### 6.2. Generated-artifact witness and determinism

`scripts/witness.sh` lowers a real multi-command fixture (modeled on `qw`), emits both default and `--zod --parley-vous` outputs, typechecks under `tsc --strict --noEmit` with `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes`, and executes runtime `parseCli` boundary cases (missing values, mutually-exclusive flags, `--` passthrough, and `parley-vous` `startup.arguments_invalid` exit status `3`) in Bun. The witness also emits the same IR twice and asserts byte-for-byte identical TypeScript output and provenance manifests.

Verification stays inside `wesley-typescript-cli`'s own test suite and witness script, keeping consumer repositories free of generated test boilerplate.

## Appendices

### Glossary

| Term | Meaning |
| --- | --- |
| Wesley L1 IR | The versioned JSON intermediate representation emitted by `wesley schema lower`. |
| Parley-vous | Output protocol and `parley-vous/write` library for JSON Lines runs, schemas, and on-disk receipts. |
| `wesley-zod` | External Wesley target (`flyingrobots/wesley-zod`) that emits Zod 4 schemas from L1 IR and `ContractSchema`. |
| `CLIArgs` | Generated discriminated union pairing a command tag with its validated argument domain type. |

_Table 3. Terms used in this RFC._

### Prior art

- `wesley-typescript` (`~/git/wesley-typescript`) and `wesley-rust` (`~/git/wesley-rust`) establish the standalone external-target repository layout and provenance contract used here.
- `wesley-zod` ([`flyingrobots/wesley-zod`](https://github.com/flyingrobots/wesley-zod)) establishes `ContractSchema` lowering to Zod 4 and compile-time equivalence checks against `wesley-typescript`, while leaving directive semantics to consumer targets.
- Weslaw (`weslaw/v1`, removed in `e6aaf00b`) demonstrated the cost of embedding application semantics inside Wesley core; this RFC keeps CLI directive semantics strictly in an external IR consumer.

### References

[^1]: J. Ross, *Wesley Compiler Contract*, `docs/topics/compiler/README.md`, 2026. Establishes how external targets consume lowered L1 IR and emit provenance manifests.
[^2]: J. Ross, *Wesley Zod*, `flyingrobots/wesley-zod`, 2026. [Online]. Available: https://github.com/flyingrobots/wesley-zod. Defines `emit_contract_zod`, `ContractSchema`, and the separation of directive meaning from generic IR targets.
[^3]: J. Ross, *Parley-vous Specification v0.3.0*, `flyingrobots/parley-vous`, 2026. [Online]. Available: https://github.com/flyingrobots/parley-vous. Defines `defineTool`, `emits` schemas, `resolved`, and `startup.arguments_invalid` exit codes.

### Colophon

This RFC was drafted on 2026-12-06 by James Ross and Gemini 4 Hydrogen following a design session in `continuum` after wiring `qw` to `parley-vous`. It conforms to the house Markdown, Documentation, TypeScript, and Testing standards (`wide-md --check` clean) and awaits human review in `wesley`.
