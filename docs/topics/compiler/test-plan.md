# Compiler contract checks

These checks cover the reader path from a schema file to a downstream consumer. Each requirement names the evidence that would reveal a regression.

| ID     | Case                                        | Oracle and evidence                                                                                                                                                                                              | Status      |
| ------ | ------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| IR-01  | Lower the standalone SDL fixtures           | Validate emitted documents against the producer schema in [`every_standalone_sdl_fixture_lowers_to_the_declared_ir_schema`](../../../crates/wesley-core/tests/ir_json_contract.rs).                              | Implemented |
| IR-02  | Read a default explicitly set to null       | Check its value after a typed Rust round trip in [`rust_targets_preserve_explicit_null_defaults_in_lowered_ir`](../../../crates/wesley-core/tests/ir_json_contract.rs).                                          | Implemented |
| IR-03  | Read older unit metadata                    | Compare the missing optional package with its expected representation in [`rust_targets_admit_schema_valid_metadata_from_older_documents`](../../../crates/wesley-core/tests/ir_json_contract.rs).               | Implemented |
| IR-04  | Preserve ordered enum-member directives     | Compare the lowered member array against the original directive order, including repeats, in [`lower_preserves_each_members_opaque_applications`](../../../crates/wesley-core/tests/enum_directives.rs).         | Implemented |
| OPS-01 | List root fields with arguments and results | Compare operations against expected names, arguments, return types and directives in [`lists_schema_operations_with_arguments_results_and_directives`](../../../crates/wesley-core/tests/operation_analysis.rs). | Implemented |

_Table 1. Compatibility and operation checks with their executable evidence._

Run `cargo test -p wesley-core --test ir_json_contract --test operation_analysis --test enum_directives` from the workspace root to exercise these contracts. Use the [compiler guide](README.md) to identify the contract a new consumer depends on.
