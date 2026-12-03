#![cfg_attr(
    not(test),
    deny(
        clippy::expect_used,
        clippy::unwrap_used,
        clippy::panic,
        clippy::unreachable
    )
)]
#![deny(warnings)]
#![deny(missing_docs)]

//! AST-based TypeScript declaration emitter for Wesley L1 IR.

use std::collections::BTreeSet;
use wesley_core::{
    Field, OperationArgument, OperationType, SchemaOperation, TypeDefinition, TypeKind,
    TypeReference, WesleyIR,
};

mod string_literal;
use string_literal::print_string_literal;
mod le_binary;
mod printer;
use printer::print_program;

pub use le_binary::{DEFAULT_CODEC_IMPORT, emit_le_binary_typescript};

/// Stable generator identifier recorded in native emit metadata.
pub const GENERATOR_NAME: &str = "wesley-emit-typescript";

/// Version of the TypeScript emitter crate recorded in native emit metadata.
pub const GENERATOR_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Stable generator identifier for the LE binary codec TypeScript emitter.
pub const LE_BINARY_GENERATOR_NAME: &str = "wesley-emit-typescript:le-binary";

/// Emits TypeScript declarations for a Wesley L1 IR document.
pub fn emit_typescript(ir: &WesleyIR) -> String {
    let program = TsProgram::from_ir(ir);

    print_program(&program)
}

/// Emits TypeScript declarations and operation bindings for a Wesley L1 IR document.
pub fn emit_typescript_with_operations(ir: &WesleyIR, operations: &[SchemaOperation]) -> String {
    let program = TsProgram::from_ir_and_operations(ir, operations);

    print_program(&program)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsProgram {
    declarations: Vec<TsDeclaration>,
}

impl TsProgram {
    fn from_ir(ir: &WesleyIR) -> Self {
        Self::from_ir_and_operations(ir, &[])
    }

    fn from_ir_and_operations(ir: &WesleyIR, operations: &[SchemaOperation]) -> Self {
        let mut declarations = Vec::new();
        let root_type_names = operations
            .iter()
            .map(|operation| operation.root_type_name.as_str())
            .collect::<BTreeSet<_>>();

        for type_def in &ir.types {
            if root_type_names.contains(type_def.name.as_str()) {
                continue;
            }

            match type_def.kind {
                TypeKind::Scalar if is_builtin_scalar(&type_def.name) => {}
                TypeKind::Scalar => declarations.push(TsDeclaration::TypeAlias(TsTypeAlias {
                    name: ts_type_name(&type_def.name),
                    type_expr: TsTypeExpr::Unknown,
                })),
                TypeKind::Object | TypeKind::Interface | TypeKind::InputObject => {
                    declarations.push(TsDeclaration::Interface(interface_from_type(type_def)));
                }
                TypeKind::Enum => declarations.push(TsDeclaration::TypeAlias(TsTypeAlias {
                    name: ts_type_name(&type_def.name),
                    type_expr: string_literal_union(&type_def.enum_values),
                })),
                TypeKind::Union => declarations.push(TsDeclaration::TypeAlias(TsTypeAlias {
                    name: ts_type_name(&type_def.name),
                    type_expr: type_reference_union(&type_def.union_members),
                })),
            }
        }

        declarations.extend(
            operations.iter().map(|operation| {
                TsDeclaration::Operation(operation_binding_from_schema(operation))
            }),
        );

        Self { declarations }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TsDeclaration {
    Interface(TsInterface),
    TypeAlias(TsTypeAlias),
    Operation(TsOperationBinding),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsInterface {
    name: String,
    extends: Vec<String>,
    properties: Vec<TsProperty>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsTypeAlias {
    name: String,
    type_expr: TsTypeExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsOperationBinding {
    operation_type: &'static str,
    field_name: String,
    const_name: String,
    request: TsInterface,
    response_alias: TsTypeAlias,
    operation_alias: TsTypeAlias,
    directives_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsProperty {
    name: String,
    optional: bool,
    type_expr: TsTypeExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TsObjectMember {
    name: String,
    readonly: bool,
    type_expr: TsTypeExpr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum TsTypeExpr {
    String,
    Number,
    Boolean,
    Unknown,
    Never,
    Null,
    Reference(String),
    Typeof(String),
    StringLiteral(String),
    Object(Vec<TsObjectMember>),
    Array(Box<TsTypeExpr>),
    Union(Vec<TsTypeExpr>),
}

impl TsTypeExpr {
    fn union(types: Vec<Self>) -> Self {
        let mut unique = Vec::new();

        for type_expr in types {
            if !unique.contains(&type_expr) {
                unique.push(type_expr);
            }
        }

        if unique.len() > 1 {
            Self::Union(unique)
        } else {
            unique.pop().unwrap_or(Self::Never)
        }
    }
}

fn interface_from_type(type_def: &TypeDefinition) -> TsInterface {
    let is_input = type_def.kind == TypeKind::InputObject;

    TsInterface {
        name: ts_type_name(&type_def.name),
        extends: if is_input {
            Vec::new()
        } else {
            type_def
                .implements
                .iter()
                .map(|interface| ts_type_name(interface))
                .collect()
        },
        properties: type_def
            .fields
            .iter()
            .map(|field| property_from_field(field, is_input))
            .collect(),
    }
}

fn property_from_field(field: &Field, is_input: bool) -> TsProperty {
    TsProperty {
        name: field.name.clone(),
        optional: is_input && field.r#type.nullable,
        type_expr: type_expr_from_reference(&field.r#type),
    }
}

fn operation_binding_from_schema(operation: &SchemaOperation) -> TsOperationBinding {
    let request_type_name = operation_type_name(operation, "Request");
    let response_type_name = operation_type_name(operation, "Response");
    let const_name = operation_const_name(operation);

    TsOperationBinding {
        operation_type: operation_type_literal(operation.operation_type),
        field_name: operation.field_name.clone(),
        const_name: const_name.clone(),
        request: TsInterface {
            name: request_type_name.clone(),
            extends: Vec::new(),
            properties: operation
                .arguments
                .iter()
                .map(property_from_operation_argument)
                .collect(),
        },
        response_alias: TsTypeAlias {
            name: response_type_name.clone(),
            type_expr: type_expr_from_reference(&operation.result_type),
        },
        operation_alias: TsTypeAlias {
            name: operation_type_name(operation, "Operation"),
            type_expr: TsTypeExpr::Object(vec![
                TsObjectMember {
                    name: "request".to_string(),
                    readonly: false,
                    type_expr: TsTypeExpr::Reference(request_type_name),
                },
                TsObjectMember {
                    name: "response".to_string(),
                    readonly: false,
                    type_expr: TsTypeExpr::Reference(response_type_name),
                },
                TsObjectMember {
                    name: "metadata".to_string(),
                    readonly: false,
                    type_expr: TsTypeExpr::Typeof(const_name),
                },
            ]),
        },
        directives_json: operation.directives_json(),
    }
}

fn property_from_operation_argument(argument: &OperationArgument) -> TsProperty {
    TsProperty {
        name: argument.name.clone(),
        optional: argument.r#type.nullable || argument.default_value.is_some(),
        type_expr: type_expr_from_reference(&argument.r#type),
    }
}

fn type_expr_from_reference(type_ref: &TypeReference) -> TsTypeExpr {
    let base = match type_ref.base.as_str() {
        "ID" | "String" => TsTypeExpr::String,
        "Int" | "Float" => TsTypeExpr::Number,
        "Boolean" => TsTypeExpr::Boolean,
        name => TsTypeExpr::Reference(ts_type_name(name)),
    };

    if !type_ref.list_wrappers.is_empty() {
        let mut type_expr = if type_ref.leaf_nullable.unwrap_or(true) {
            TsTypeExpr::union(vec![base, TsTypeExpr::Null])
        } else {
            base
        };

        for wrapper in type_ref.list_wrappers.iter().rev() {
            type_expr = TsTypeExpr::Array(Box::new(type_expr));
            if wrapper.nullable {
                type_expr = TsTypeExpr::union(vec![type_expr, TsTypeExpr::Null]);
            }
        }

        return type_expr;
    }

    let mut type_expr = if type_ref.is_list {
        let item = match type_ref.list_item_nullable {
            Some(true) | None => TsTypeExpr::union(vec![base, TsTypeExpr::Null]),
            Some(false) => base,
        };
        TsTypeExpr::Array(Box::new(item))
    } else {
        base
    };

    if type_ref.nullable {
        type_expr = TsTypeExpr::union(vec![type_expr, TsTypeExpr::Null]);
    }

    type_expr
}

fn string_literal_union(values: &[String]) -> TsTypeExpr {
    TsTypeExpr::union(
        values
            .iter()
            .map(|value| TsTypeExpr::StringLiteral(value.clone()))
            .collect(),
    )
}

fn type_reference_union(values: &[String]) -> TsTypeExpr {
    TsTypeExpr::union(
        values
            .iter()
            .map(|value| TsTypeExpr::Reference(ts_type_name(value)))
            .collect(),
    )
}

fn is_builtin_scalar(name: &str) -> bool {
    matches!(name, "ID" | "String" | "Int" | "Float" | "Boolean")
}

fn property_name(name: &str) -> String {
    if is_identifier_name(name) {
        name.to_string()
    } else {
        let mut out = String::new();
        print_string_literal(&mut out, name);
        out
    }
}

fn ts_type_name(name: &str) -> String {
    if is_identifier_name(name) && !is_reserved_type_name(name) {
        return name.to_string();
    }

    let mut sanitized = String::from("_");
    for (index, ch) in name.chars().enumerate() {
        if (index == 0 && is_identifier_start(ch)) || (index > 0 && is_identifier_continue(ch)) {
            sanitized.push(ch);
        } else {
            sanitized.push('_');
        }
    }

    sanitized
}

fn operation_type_name(operation: &SchemaOperation, suffix: &str) -> String {
    ts_type_name(&format!(
        "{}{}{suffix}",
        operation_scope_type_name(operation.operation_type),
        upper_first(&operation.field_name)
    ))
}

fn operation_const_name(operation: &SchemaOperation) -> String {
    let candidate = format!(
        "{}{}Operation",
        operation_scope_const_prefix(operation.operation_type),
        upper_first(&operation.field_name)
    );
    if is_identifier_name(&candidate) && !is_reserved_type_name(&candidate) {
        return candidate;
    }

    ts_type_name(&candidate)
}

fn operation_scope_type_name(operation_type: OperationType) -> &'static str {
    match operation_type {
        OperationType::Query => "Query",
        OperationType::Mutation => "Mutation",
        OperationType::Subscription => "Subscription",
    }
}

fn operation_scope_const_prefix(operation_type: OperationType) -> &'static str {
    match operation_type {
        OperationType::Query => "query",
        OperationType::Mutation => "mutation",
        OperationType::Subscription => "subscription",
    }
}

fn upper_first(value: &str) -> String {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };

    let mut out = String::new();
    out.push(first.to_ascii_uppercase());
    out.extend(chars);
    out
}

fn operation_type_literal(operation_type: OperationType) -> &'static str {
    match operation_type {
        OperationType::Query => "QUERY",
        OperationType::Mutation => "MUTATION",
        OperationType::Subscription => "SUBSCRIPTION",
    }
}

fn is_identifier_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };

    is_identifier_start(first) && chars.all(is_identifier_continue)
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch == '$' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    is_identifier_start(ch) || ch.is_ascii_digit()
}

fn is_reserved_type_name(name: &str) -> bool {
    matches!(
        name,
        "any"
            | "as"
            | "boolean"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "declare"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "from"
            | "function"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "infer"
            | "instanceof"
            | "interface"
            | "keyof"
            | "let"
            | "module"
            | "namespace"
            | "never"
            | "new"
            | "null"
            | "number"
            | "object"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "readonly"
            | "require"
            | "return"
            | "satisfies"
            | "static"
            | "string"
            | "super"
            | "switch"
            | "symbol"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "type"
            | "typeof"
            | "undefined"
            | "unique"
            | "unknown"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
    )
}

#[cfg(test)]
mod tests;
