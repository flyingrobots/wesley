# Compiler contract checks

Use this index to find the executable specification for each compiler contract. The suites contain the examples, expected values and assertions.

| Contract IDs | Consumer guarantee                                                                                                 | Executable specification                                                                            |
| ------------ | ------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------- |
| IR-01–IR-03  | Lowered documents match the wire schema. Typed consumers preserve explicit nulls and can read older unit metadata. | [Producer schema and consumer compatibility](../../../crates/wesley-core/tests/ir_json_contract.rs) |
| IR-04        | Enum-member directive applications retain source order.                                                            | [Enum directive lowering and compatibility](../../../crates/wesley-core/tests/enum_directives.rs)   |
| OPS-01       | Root-operation bindings identify argument and result types.                                                        | [Operation analysis](../../../crates/wesley-core/tests/operation_analysis.rs)                       |

_Table 1. Implemented contracts and the suites that exercise them._

Run `cargo test -p wesley-core --test ir_json_contract --test operation_analysis --test enum_directives` from the workspace root to exercise these contracts. Use the [compiler guide](README.md) to identify the contract a new consumer depends on.
