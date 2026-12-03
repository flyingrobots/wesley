# Test Fixtures

The table lists selected fixture sets and where they are used.

## Directory Overview

| Directory                                    | Purpose                                                                                                                                       | Consumed By                                                                                              |
| -------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| `examples/`                                  | Example GraphQL schemas.                                                                                                                      | CLI walkthroughs and documentation snippets.                                                             |
| `consumer-models/`                           | Hermetic consumer-shaped GraphQL schemas used by fixture extensions.                                                                          | Wesley core operation catalog tests, Rust emitter tests, TypeScript emitter tests.                       |
| `extensions/`                                | Descriptor-only fixture extension packages that point at schemas, vectors, and intended capabilities without becoming Wesley product modules. | Boundary tests and emitter tests that need external-consumer realism.                                    |
| `extension-generation/`                      | Domain-empty semantic source, generated output, and canonical input/provenance/review artifacts.                                              | `wesley-core` extension-generation contract and JSON Schema tests.                                       |
| `blade/`                                     | Two standalone SDL schemas with database directives.                                                                                          | Recursive IR JSON Schema conformance test.                                                               |
| [Reference schema](reference/schema.graphql) | Historical schema with database and relation directives.                                                                                      | The [sample project manifest](../../wesley.config.json) selects it when files under `reference/` change. |
| `rls-schema.graphql`                         | Focused schema exercising RLS directives.                                                                                                     | Historical example excluded from standalone IR validation.                                               |

_Table 1. Fixture directories and the readers that exercise them._

For a successful lowering example, use [the ecommerce schema](examples/ecommerce.graphql). Lowering the historical reference schema alone reports an undeclared `@hasMany` on `User.posts`. The [standalone conformance suite](../../crates/wesley-core/tests/ir_json_contract.rs) excludes that schema.

Always treat fixtures as immutable inputs. If you need to regenerate outputs, do so in a temporary workspace and update the fixture intentionally with accompanying tests/docs.

## Catalog service vectors

The catalog service fixture pairs three operations with byte vectors in `consumer-models/catalog-service-vectors.json`. The example serializes its arguments as UTF-8 key-value pairs. The tests preserve those bytes and the declared target codec as metadata.

## Fixture Extension Boundary

Consumer-shaped schemas may use product-like nouns because they emulate external repositories. They do not grant Wesley base platform ownership over those nouns.

When a fixture needs more than standalone SDL, describe it under `extensions/<name>/` as a fixture extension package. The descriptor should point at the schema, vectors, and expected capability surfaces. Tests may consume those files as hermetic inputs, but generic unit tests and public emitter docs should stay domain-neutral.
