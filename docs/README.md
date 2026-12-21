# Wesley documentation

Start with the [first schema](../README.md#compile-your-first-schema) to turn SDL into machine-readable JSON. Choose a guide below for the next task.

| Reader task                                                               | Guide                                                                                                                          |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Install Wesley, inspect a schema and catch a breaking change              | [Getting started](getting-started.md)                                                                                          |
| Emit and validate a TOML starter                                          | [TOML contract bundles](toml-bundles.md)                                                                                       |
| Look up commands, flags and output options                                | [Generated CLI reference](cli.md)                                                                                              |
| Check declared versions in a schema diff                                  | [Checking declared versions](schema-version-check.md)                                                                          |
| Read compiler output in another tool                                      | [Compiler contract](topics/compiler/README.md) and [contract checks](topics/compiler/test-plan.md)                             |
| Exercise staged generation in a disposable tree                           | [Generation staging](generation-stage.md)                                                                                      |
| Compare native generation inputs and output bytes                         | [Generation input vectors](generation-inputs.md)                                                                               |
| Reproduce native outputs in two independent directories                   | [Native generation verification](generation-verification.md)                                                                   |
| Trace data through the workspace                                          | [Architecture](architecture.md)                                                                                                |
| Set up a contributor checkout and verify a change                         | [Contributing](../CONTRIBUTING.md), [CI](ci.md), [Rust standard](rust-standard.md) and [testing standard](testing-standard.md) |
| Publish a release or inspect release history                              | [Release procedure](../RELEASE.md) and [changelog](../CHANGELOG.md)                                                            |
| Get support, report a security issue or understand community expectations | [Support](../SUPPORT.md), [security](../SECURITY.md) and [code of conduct](../CODE_OF_CONDUCT.md)                              |

_Table 1. Guides organized by the outcome you need._

Library users can go directly to the [IR types](../crates/wesley-ir/README.md), [CLI Canon](../crates/wesley-cli-canon/README.md), [compiler kernel](../crates/wesley-core/README.md), [CLI](../crates/wesley-bin/README.md), [codec planner](../crates/wesley-emit-codec/README.md), [Rust emitter](../crates/wesley-emit-rust/README.md) or [TypeScript emitter](../crates/wesley-emit-typescript/README.md). Contributors adding a schema or test consumer should consult the [fixture guide](../test/fixtures/README.md).

## Current specifications and proposals

Read the active request for comments (RFC) alongside its architecture decision record (ADR). Git preserves earlier versions and review history. [Taskalisk issues](https://github.com/flyingrobots/wesley/issues/1195) track the RC-3 backlog, dependencies and delivery status.

| Design                         | Specification                                                                                      | Decision                                                           |
| ------------------------------ | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Wesley CLI Canon               | [RFC 0001](rfc/0001-wesley-cli.md)                                                                 | [Accepted design](adr/ADR-0001-adopt-wesley-cli-canon.md)          |
| Generation integrity (WG)      | [RFC 0002](rfc/0002-generation-integrity.md)                                                       | [Proposed](adr/ADR-0002-generation-integrity.md)                   |
| Domain symbol collisions (WS)  | [RFC 0003](rfc/0003-domain-symbol-collisions.md) and [WS01 corpus](rfc/collision-corpus/README.md) | [Proposed](adr/ADR-0003-domain-symbol-collisions.md)               |
| TOML contracts (WT)            | [RFC 0004](rfc/0004-toml-contracts.md)                                                             | [Proposed](adr/ADR-0004-toml-contracts.md)                         |
| ProjectManifest target binding | `wesley.project-manifest/v1` & `wesley-target-*-v1` schemas                                        | [Accepted design](adr/ADR-0005-project-manifest-target-binding.md) |

_Table 2. The three RC-3 proposals leave the accepted CLI Canon in force._

The [RC-3 delivery plan](rfc/rc3-plan.md) links each workstream to its prerequisites and acceptance evidence. Consult the [CLI reference](cli.md) for available commands.
