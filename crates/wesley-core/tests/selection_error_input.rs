//! Input provenance follows the origin of the unresolved name.

use wesley_core::{SelectionInput, resolve_operation_selections_with_schema_input};

fn reported_input(schema: &str, operation: &str) -> SelectionInput {
    resolve_operation_selections_with_schema_input(schema, operation)
        .expect_err("invalid selections must fail")
        .input
}

#[test]
fn unknown_return_type_belongs_to_schema() {
    assert_eq!(
        reported_input("type Query { viewer: Missing }", "{ viewer { id } }"),
        SelectionInput::Schema
    );
}

#[test]
fn unknown_field_belongs_to_operation() {
    assert_eq!(
        reported_input("type Query { id: ID }", "{ other }"),
        SelectionInput::Operation
    );
}

#[test]
fn unknown_fragment_belongs_to_operation() {
    assert_eq!(
        reported_input("type Query { id: ID }", "{ ...Missing }"),
        SelectionInput::Operation
    );
}

#[test]
fn subfields_of_builtin_scalar_belong_to_operation() {
    assert_eq!(
        reported_input("type Query { id: ID }", "{ id { other } }"),
        SelectionInput::Operation
    );
}
