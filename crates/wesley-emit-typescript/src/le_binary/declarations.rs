//! Builds codec declarations from the language-neutral field plan.

use super::{
    TsDeclaration, TsExpr, TsFunction, TsInterface, TsObjectProperty, TsParam, TsProperty,
    TsStatement, TsSwitchCase, TsTypeAlias, TsTypeExpr, pascal_case,
};
use wesley_core::OperationType;
use wesley_emit_codec::{CodecOp, FieldPlan, ScalarKind, StructKind};

pub(super) fn enum_declarations(source_name: &str, values: &[String]) -> Vec<TsDeclaration> {
    let name = pascal_case(source_name);

    vec![
        TsDeclaration::Comment(format!("─── enum {source_name} ───")),
        TsDeclaration::TypeAlias(TsTypeAlias {
            name: name.clone(),
            type_expr: if values.is_empty() {
                TsTypeExpr::Never
            } else {
                TsTypeExpr::StringLiteralUnion(values.to_vec())
            },
        }),
        TsDeclaration::Function(encode_enum_function(&name, values)),
        TsDeclaration::Function(decode_enum_function(&name, values)),
        TsDeclaration::Function(encode_value_function(&name)),
        TsDeclaration::Function(decode_value_function(&name)),
    ]
}

fn encode_enum_function(name: &str, values: &[String]) -> TsFunction {
    let default = if values.is_empty() {
        vec![TsStatement::Comment("no variants".to_string())]
    } else {
        vec![TsStatement::Throw(invalid_codec_error(
            &format!("invalid {name} variant: "),
            ident("v"),
        ))]
    };

    TsFunction {
        name: format!("_enc{name}"),
        params: vec![
            TsParam {
                name: "w".to_string(),
                type_expr: TsTypeExpr::Reference("Writer".to_string()),
            },
            TsParam {
                name: "v".to_string(),
                type_expr: TsTypeExpr::Reference(name.to_string()),
            },
        ],
        return_type: TsTypeExpr::Void,
        body: vec![TsStatement::Switch {
            expr: ident("v"),
            cases: values
                .iter()
                .enumerate()
                .map(|(index, value)| TsSwitchCase {
                    match_expr: TsExpr::StringLiteral(value.clone()),
                    body: vec![
                        TsStatement::Expression(method_call(
                            ident("w"),
                            "writeU32Le",
                            vec![TsExpr::NumberLiteral(index)],
                        )),
                        TsStatement::ReturnVoid,
                    ],
                })
                .collect(),
            default,
        }],
    }
}

fn decode_enum_function(name: &str, values: &[String]) -> TsFunction {
    TsFunction {
        name: format!("_dec{name}"),
        params: vec![TsParam {
            name: "r".to_string(),
            type_expr: TsTypeExpr::Reference("Reader".to_string()),
        }],
        return_type: TsTypeExpr::Reference(name.to_string()),
        body: vec![
            TsStatement::Const {
                name: "d".to_string(),
                expr: method_call(ident("r"), "readU32Le", vec![]),
            },
            TsStatement::Switch {
                expr: ident("d"),
                cases: values
                    .iter()
                    .enumerate()
                    .map(|(index, value)| TsSwitchCase {
                        match_expr: TsExpr::NumberLiteral(index),
                        body: vec![TsStatement::Return(TsExpr::StringLiteral(value.clone()))],
                    })
                    .collect(),
                default: vec![TsStatement::Throw(invalid_codec_error(
                    &format!("invalid {name} discriminant: "),
                    ident("d"),
                ))],
            },
        ],
    }
}

fn encode_value_function(name: &str) -> TsFunction {
    TsFunction {
        name: format!("encode{name}"),
        params: vec![TsParam {
            name: "v".to_string(),
            type_expr: TsTypeExpr::Reference(name.to_string()),
        }],
        return_type: TsTypeExpr::Uint8Array,
        body: vec![
            TsStatement::Const {
                name: "w".to_string(),
                expr: TsExpr::New {
                    callee: "RuntimeWriter".to_string(),
                    args: Vec::new(),
                },
            },
            TsStatement::Expression(call_fn(
                &format!("_enc{name}"),
                vec![ident("w"), ident("v")],
            )),
            TsStatement::Return(method_call(ident("w"), "finish", vec![])),
        ],
    }
}

fn decode_value_function(name: &str) -> TsFunction {
    TsFunction {
        name: format!("decode{name}"),
        params: vec![TsParam {
            name: "b".to_string(),
            type_expr: TsTypeExpr::Uint8Array,
        }],
        return_type: result_type(TsTypeExpr::Reference(name.to_string())),
        body: vec![TsStatement::Return(call_fn(
            "decodeWithBoundary",
            vec![
                ident("b"),
                TsExpr::Arrow {
                    params: vec!["r".to_string()],
                    body: Box::new(call_fn(&format!("_dec{name}"), vec![ident("r")])),
                },
            ],
        ))],
    }
}

pub(super) fn struct_declarations(
    source_name: &str,
    kind: StructKind,
    fields: &[FieldPlan],
) -> Vec<TsDeclaration> {
    let name = pascal_case(source_name);
    let label = match kind {
        StructKind::Input => "input",
        StructKind::Interface => "interface",
        StructKind::Object => "type",
    };

    vec![
        TsDeclaration::Comment(format!("─── {label} {source_name} ───")),
        TsDeclaration::Interface(TsInterface {
            name: name.clone(),
            properties: fields.iter().map(property_from_field_plan).collect(),
        }),
        TsDeclaration::Function(encode_struct_function(&name, fields)),
        TsDeclaration::Function(decode_struct_function(&name, fields)),
    ]
}

fn property_from_field_plan(field: &FieldPlan) -> TsProperty {
    TsProperty {
        name: field.name.clone(),
        type_expr: ts_type_for_op(&field.op),
    }
}

fn encode_struct_function(name: &str, fields: &[FieldPlan]) -> TsFunction {
    TsFunction {
        name: format!("_enc{name}"),
        params: vec![
            TsParam {
                name: "w".to_string(),
                type_expr: TsTypeExpr::Reference("Writer".to_string()),
            },
            TsParam {
                name: "v".to_string(),
                type_expr: TsTypeExpr::Reference(name.to_string()),
            },
        ],
        return_type: TsTypeExpr::Void,
        body: fields
            .iter()
            .map(|field| encode_field_statement(ident("v"), field))
            .collect(),
    }
}

fn decode_struct_function(name: &str, fields: &[FieldPlan]) -> TsFunction {
    TsFunction {
        name: format!("_dec{name}"),
        params: vec![TsParam {
            name: "r".to_string(),
            type_expr: TsTypeExpr::Reference("Reader".to_string()),
        }],
        return_type: TsTypeExpr::Reference(name.to_string()),
        body: vec![TsStatement::ReturnObject(
            fields
                .iter()
                .map(|field| TsObjectProperty {
                    name: field.name.clone(),
                    expr: decode_expr_for_op(&field.op),
                })
                .collect(),
        )],
    }
}

pub(super) fn operation_vars_declarations(
    operation_type: OperationType,
    field_name: &str,
    fields: &[FieldPlan],
) -> Vec<TsDeclaration> {
    let pascal = pascal_case(field_name);
    let vars_name = format!("{pascal}Vars");
    let scope = match operation_type {
        OperationType::Query => "query",
        OperationType::Mutation => "mutation",
        OperationType::Subscription => "subscription",
    };

    vec![
        TsDeclaration::Comment(format!("─── {scope} {field_name} ───")),
        TsDeclaration::Interface(TsInterface {
            name: vars_name.clone(),
            properties: fields.iter().map(property_from_field_plan).collect(),
        }),
        TsDeclaration::Function(encode_struct_function(&vars_name, fields)),
        TsDeclaration::Function(decode_struct_function(&vars_name, fields)),
        TsDeclaration::Function(encode_operation_vars_function(&vars_name, fields)),
        TsDeclaration::Function(decode_operation_vars_function(&vars_name, fields)),
    ]
}

fn encode_operation_vars_function(vars_name: &str, _fields: &[FieldPlan]) -> TsFunction {
    let mut body = vec![TsStatement::Const {
        name: "w".to_string(),
        expr: TsExpr::New {
            callee: "RuntimeWriter".to_string(),
            args: Vec::new(),
        },
    }];
    body.push(TsStatement::Expression(call_fn(
        &format!("_enc{vars_name}"),
        vec![ident("w"), ident("v")],
    )));
    body.push(TsStatement::Return(method_call(
        ident("w"),
        "finish",
        vec![],
    )));

    TsFunction {
        name: format!("encode{vars_name}"),
        params: vec![TsParam {
            name: "v".to_string(),
            type_expr: TsTypeExpr::Reference(vars_name.to_string()),
        }],
        return_type: TsTypeExpr::Uint8Array,
        body,
    }
}

fn decode_operation_vars_function(vars_name: &str, _fields: &[FieldPlan]) -> TsFunction {
    TsFunction {
        name: format!("decode{vars_name}"),
        params: vec![TsParam {
            name: "b".to_string(),
            type_expr: TsTypeExpr::Uint8Array,
        }],
        return_type: result_type(TsTypeExpr::Reference(vars_name.to_string())),
        body: vec![TsStatement::Return(call_fn(
            "decodeWithBoundary",
            vec![
                ident("b"),
                TsExpr::Arrow {
                    params: vec!["r".to_string()],
                    body: Box::new(call_fn(&format!("_dec{vars_name}"), vec![ident("r")])),
                },
            ],
        ))],
    }
}

fn encode_field_statement(parent: TsExpr, field: &FieldPlan) -> TsStatement {
    let access = TsExpr::PropertyAccess {
        target: Box::new(parent),
        property: field.name.clone(),
    };

    TsStatement::Expression(encode_expr_for_op(access, &field.op))
}

fn encode_expr_for_op(value: TsExpr, op: &CodecOp) -> TsExpr {
    match op {
        CodecOp::Option(inner) => {
            let inner_expr = encode_expr_for_op(ident("x"), inner);
            method_call(
                ident("w"),
                "writeOption",
                vec![
                    value,
                    TsExpr::Arrow {
                        params: vec!["w".to_string(), "x".to_string()],
                        body: Box::new(inner_expr),
                    },
                ],
            )
        }
        CodecOp::List(inner) => {
            let element_lambda = TsExpr::Arrow {
                params: vec!["w".to_string(), "x".to_string()],
                body: Box::new(encode_expr_for_op(ident("x"), inner)),
            };
            method_call(ident("w"), "writeList", vec![value, element_lambda])
        }
        CodecOp::Scalar(ScalarKind::Bool) => method_call(ident("w"), "writeBool", vec![value]),
        CodecOp::Scalar(ScalarKind::Int) => method_call(ident("w"), "writeI32Le", vec![value]),
        CodecOp::Scalar(ScalarKind::Float) => method_call(ident("w"), "writeF32Le", vec![value]),
        CodecOp::Scalar(ScalarKind::String) => method_call(ident("w"), "writeString", vec![value]),
        CodecOp::Named(name) => call_fn(
            &format!("_enc{}", pascal_case(name)),
            vec![ident("w"), value],
        ),
    }
}

fn decode_expr_for_op(op: &CodecOp) -> TsExpr {
    match op {
        CodecOp::Option(inner) => method_call(
            ident("r"),
            "readOption",
            vec![TsExpr::Arrow {
                params: vec!["r".to_string()],
                body: Box::new(decode_expr_for_op(inner)),
            }],
        ),
        CodecOp::List(inner) => {
            let element_lambda = TsExpr::Arrow {
                params: vec!["r".to_string()],
                body: Box::new(decode_expr_for_op(inner)),
            };
            method_call(ident("r"), "readList", vec![element_lambda])
        }
        CodecOp::Scalar(ScalarKind::Bool) => method_call(ident("r"), "readBool", vec![]),
        CodecOp::Scalar(ScalarKind::Int) => method_call(ident("r"), "readI32Le", vec![]),
        CodecOp::Scalar(ScalarKind::Float) => method_call(ident("r"), "readF32Le", vec![]),
        CodecOp::Scalar(ScalarKind::String) => method_call(ident("r"), "readString", vec![]),
        CodecOp::Named(name) => call_fn(&format!("_dec{}", pascal_case(name)), vec![ident("r")]),
    }
}

fn ts_type_for_op(op: &CodecOp) -> TsTypeExpr {
    match op {
        CodecOp::Option(inner) => TsTypeExpr::union(vec![ts_type_for_op(inner), TsTypeExpr::Null]),
        CodecOp::List(inner) => TsTypeExpr::Array(Box::new(ts_type_for_op(inner))),
        CodecOp::Scalar(ScalarKind::Bool) => TsTypeExpr::Boolean,
        CodecOp::Scalar(ScalarKind::Int | ScalarKind::Float) => TsTypeExpr::Number,
        CodecOp::Scalar(ScalarKind::String) => TsTypeExpr::String,
        CodecOp::Named(name) => TsTypeExpr::Reference(pascal_case(name)),
    }
}

fn ident(name: &str) -> TsExpr {
    TsExpr::Identifier(name.to_string())
}

fn call_fn(name: &str, args: Vec<TsExpr>) -> TsExpr {
    TsExpr::Call {
        callee: Box::new(ident(name)),
        args,
    }
}

fn method_call(target: TsExpr, method: &str, args: Vec<TsExpr>) -> TsExpr {
    TsExpr::Call {
        callee: Box::new(TsExpr::PropertyAccess {
            target: Box::new(target),
            property: method.to_string(),
        }),
        args,
    }
}

fn invalid_codec_error(message_prefix: &str, value: TsExpr) -> TsExpr {
    TsExpr::New {
        callee: "RuntimeCodecError".to_string(),
        args: vec![TsExpr::Add {
            left: Box::new(TsExpr::StringLiteral(message_prefix.to_string())),
            right: Box::new(call_fn("String", vec![value])),
        }],
    }
}

fn result_type(value: TsTypeExpr) -> TsTypeExpr {
    TsTypeExpr::Generic {
        name: "Result".to_string(),
        args: vec![value],
    }
}
