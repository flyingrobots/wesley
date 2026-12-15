# Wesley documentation

Start with the [first schema](../README.md#compile-your-first-schema) to turn SDL into machine-readable JSON. Choose a guide below for the next task.

| Reader task                                                               | Guide                                                                                                                          |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| Install Wesley, inspect a schema and catch a breaking change              | [Getting started](getting-started.md)                                                                                          |
| Look up commands, flags and output options                                | [Generated CLI reference](cli.md)                                                                                              |
| Check declared versions in a schema diff                                  | [Checking declared versions](schema-version-check.md)                                                                          |
| Read compiler output in another tool                                      | [Compiler contract](topics/compiler/README.md) and [contract checks](topics/compiler/test-plan.md)                             |
| Trace data through the workspace                                          | [Architecture](architecture.md)                                                                                                |
| Set up a contributor checkout and verify a change                         | [Contributing](../CONTRIBUTING.md), [CI](ci.md), [Rust standard](rust-standard.md) and [testing standard](testing-standard.md) |
| Publish a release or inspect release history                              | [Release procedure](../RELEASE.md) and [changelog](../CHANGELOG.md)                                                            |
| Get support, report a security issue or understand community expectations | [Support](../SUPPORT.md), [security](../SECURITY.md) and [code of conduct](../CODE_OF_CONDUCT.md)                              |

_Table 1. Guides organized by the outcome you need._

Library users can go directly to the [IR types](../crates/wesley-ir/README.md), [CLI Canon](../crates/wesley-cli-canon/README.md), [compiler kernel](../crates/wesley-core/README.md), [CLI](../crates/wesley-bin/README.md), [codec planner](../crates/wesley-emit-codec/README.md), [Rust emitter](../crates/wesley-emit-rust/README.md) or [TypeScript emitter](../crates/wesley-emit-typescript/README.md). Contributors adding a schema or test consumer should consult the [fixture guide](../test/fixtures/README.md).
