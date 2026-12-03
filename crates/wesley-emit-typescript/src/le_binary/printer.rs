//! Renders the TypeScript codec syntax tree.

use super::{
    HEADER, TsDeclaration, TsExpr, TsFunction, TsImport, TsInterface, TsProgram, TsStatement,
    TsSwitchCase, TsTypeAlias, TsTypeExpr,
};

pub(super) fn print_program(program: &TsProgram) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');

    for import in &program.imports {
        print_import(&mut out, import);
    }

    for declaration in &program.declarations {
        out.push('\n');
        print_declaration(&mut out, declaration);
    }

    out
}

fn print_import(out: &mut String, import: &TsImport) {
    out.push_str("import { ");
    out.push_str(&import.named.join(", "));
    out.push_str(" } from ");
    print_string_literal(out, &import.from);
    out.push_str(";\n");
}

fn print_declaration(out: &mut String, declaration: &TsDeclaration) {
    match declaration {
        TsDeclaration::Raw(raw) => {
            out.push_str(raw);
            if !raw.ends_with('\n') {
                out.push('\n');
            }
        }
        TsDeclaration::Comment(comment) => {
            out.push_str("// ");
            out.push_str(comment);
            out.push('\n');
        }
        TsDeclaration::TypeAlias(alias) => print_type_alias(out, alias),
        TsDeclaration::Interface(interface) => print_interface(out, interface),
        TsDeclaration::Function(function) => print_function(out, function),
    }
}

fn print_type_alias(out: &mut String, alias: &TsTypeAlias) {
    if let TsTypeExpr::StringLiteralUnion(values) = &alias.type_expr {
        out.push_str("export type ");
        out.push_str(&alias.name);
        out.push_str(" =\n");
        for (index, value) in values.iter().enumerate() {
            out.push_str("    | ");
            print_string_literal(out, value);
            if index + 1 == values.len() {
                out.push_str(";\n");
            } else {
                out.push('\n');
            }
        }
        return;
    }

    out.push_str("export type ");
    out.push_str(&alias.name);
    out.push_str(" = ");
    print_type_expr(out, &alias.type_expr, false);
    out.push_str(";\n");
}

fn print_interface(out: &mut String, interface: &TsInterface) {
    out.push_str("export interface ");
    out.push_str(&interface.name);
    out.push_str(" {\n");
    for property in &interface.properties {
        out.push_str("    ");
        out.push_str(&property_key(&property.name));
        out.push_str(": ");
        print_type_expr(out, &property.type_expr, false);
        out.push_str(";\n");
    }
    out.push_str("}\n");
}

fn print_function(out: &mut String, function: &TsFunction) {
    out.push_str("export function ");
    out.push_str(&function.name);
    out.push('(');
    for (index, param) in function.params.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        out.push_str(&param.name);
        out.push_str(": ");
        print_type_expr(out, &param.type_expr, false);
    }
    out.push_str("): ");
    print_type_expr(out, &function.return_type, false);
    out.push_str(" {\n");
    for statement in &function.body {
        print_statement(out, statement, 1);
    }
    out.push_str("}\n");
}

fn print_statement(out: &mut String, statement: &TsStatement, indent_level: usize) {
    match statement {
        TsStatement::Const { name, expr } => {
            write_indent(out, indent_level);
            out.push_str("const ");
            out.push_str(name);
            out.push_str(" = ");
            print_expr(out, expr);
            out.push_str(";\n");
        }
        TsStatement::Return(expr) => {
            write_indent(out, indent_level);
            out.push_str("return ");
            print_expr(out, expr);
            out.push_str(";\n");
        }
        TsStatement::ReturnVoid => {
            write_indent(out, indent_level);
            out.push_str("return;\n");
        }
        TsStatement::ReturnObject(properties) => {
            write_indent(out, indent_level);
            out.push_str("return {\n");
            for property in properties {
                write_indent(out, indent_level + 1);
                out.push_str(&property_key(&property.name));
                out.push_str(": ");
                print_expr(out, &property.expr);
                out.push_str(",\n");
            }
            write_indent(out, indent_level);
            out.push_str("};\n");
        }
        TsStatement::Expression(expr) => {
            write_indent(out, indent_level);
            print_expr(out, expr);
            out.push_str(";\n");
        }
        TsStatement::Switch {
            expr,
            cases,
            default,
        } => print_switch(out, expr, cases, default, indent_level),
        TsStatement::Throw(expr) => {
            write_indent(out, indent_level);
            out.push_str("throw ");
            print_expr(out, expr);
            out.push_str(";\n");
        }
        TsStatement::Comment(comment) => {
            write_indent(out, indent_level);
            out.push_str("// ");
            out.push_str(comment);
            out.push('\n');
        }
    }
}

fn print_switch(
    out: &mut String,
    expr: &TsExpr,
    cases: &[TsSwitchCase],
    default: &[TsStatement],
    indent_level: usize,
) {
    write_indent(out, indent_level);
    out.push_str("switch (");
    print_expr(out, expr);
    out.push_str(") {\n");

    for case in cases {
        let label = format!("case {}:", render_expr(&case.match_expr));
        print_switch_arm(out, &label, &case.body, indent_level + 1);
    }

    match default {
        [] => {}
        [comment @ TsStatement::Comment(_)] if cases.is_empty() => {
            print_statement(out, comment, indent_level + 1);
        }
        statements => print_switch_arm(out, "default:", statements, indent_level + 1),
    }

    write_indent(out, indent_level);
    out.push_str("}\n");
}

fn print_switch_arm(out: &mut String, label: &str, body: &[TsStatement], indent_level: usize) {
    let inline = body
        .iter()
        .map(inline_statement)
        .collect::<Option<Vec<_>>>();
    if let Some(inline) = inline {
        write_indent(out, indent_level);
        out.push_str(label);
        out.push(' ');
        out.push_str(&inline.join(" "));
        out.push('\n');
        return;
    }

    write_indent(out, indent_level);
    out.push_str(label);
    out.push('\n');
    for statement in body {
        print_statement(out, statement, indent_level + 1);
    }
}

fn inline_statement(statement: &TsStatement) -> Option<String> {
    match statement {
        TsStatement::Expression(expr) => Some(format!("{};", render_expr(expr))),
        TsStatement::Return(expr) => Some(format!("return {};", render_expr(expr))),
        TsStatement::ReturnVoid => Some("return;".to_string()),
        TsStatement::Throw(expr) => Some(format!("throw {};", render_expr(expr))),
        TsStatement::Const { .. }
        | TsStatement::ReturnObject(_)
        | TsStatement::Switch { .. }
        | TsStatement::Comment(_) => None,
    }
}

fn print_type_expr(out: &mut String, type_expr: &TsTypeExpr, parenthesize_union: bool) {
    match type_expr {
        TsTypeExpr::String => out.push_str("string"),
        TsTypeExpr::Number => out.push_str("number"),
        TsTypeExpr::Boolean => out.push_str("boolean"),
        TsTypeExpr::Void => out.push_str("void"),
        TsTypeExpr::Never => out.push_str("never"),
        TsTypeExpr::Uint8Array => out.push_str("Uint8Array"),
        TsTypeExpr::Reference(name) => out.push_str(name),
        TsTypeExpr::StringLiteralUnion(values) => {
            if parenthesize_union {
                out.push('(');
            }
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    out.push_str(" | ");
                }
                print_string_literal(out, value);
            }
            if parenthesize_union {
                out.push(')');
            }
        }
        TsTypeExpr::Null => out.push_str("null"),
        TsTypeExpr::Array(item) => {
            print_type_expr(out, item, true);
            out.push_str("[]");
        }
        TsTypeExpr::Union(types) => {
            if parenthesize_union {
                out.push('(');
            }
            for (index, nested) in types.iter().enumerate() {
                if index > 0 {
                    out.push_str(" | ");
                }
                print_type_expr(out, nested, false);
            }
            if parenthesize_union {
                out.push(')');
            }
        }
        TsTypeExpr::Generic { name, args } => {
            out.push_str(name);
            out.push('<');
            for (index, arg) in args.iter().enumerate() {
                if index > 0 {
                    out.push_str(", ");
                }
                print_type_expr(out, arg, false);
            }
            out.push('>');
        }
    }
}

fn render_expr(expr: &TsExpr) -> String {
    let mut out = String::new();
    print_expr(&mut out, expr);
    out
}

fn print_expr(out: &mut String, expr: &TsExpr) {
    match expr {
        TsExpr::Identifier(name) => out.push_str(name),
        TsExpr::NumberLiteral(value) => {
            out.push_str(itoa::Buffer::new().format(*value));
        }
        TsExpr::StringLiteral(value) => print_string_literal(out, value),
        TsExpr::New { callee, args } => {
            out.push_str("new ");
            out.push_str(callee);
            print_call_args(out, args);
        }
        TsExpr::Call { callee, args } => {
            print_expr(out, callee);
            print_call_args(out, args);
        }
        TsExpr::PropertyAccess { target, property } => {
            print_expr(out, target);
            if is_safe_identifier(property) {
                out.push('.');
                out.push_str(property);
            } else {
                out.push('[');
                print_string_literal(out, property);
                out.push(']');
            }
        }
        TsExpr::Arrow { params, body } => {
            out.push('(');
            out.push_str(&params.join(", "));
            out.push_str(") => ");
            print_expr(out, body);
        }
        TsExpr::Add { left, right } => {
            print_expr(out, left);
            out.push_str(" + ");
            print_expr(out, right);
        }
    }
}

fn print_call_args(out: &mut String, args: &[TsExpr]) {
    out.push('(');
    for (index, arg) in args.iter().enumerate() {
        if index > 0 {
            out.push_str(", ");
        }
        print_expr(out, arg);
    }
    out.push(')');
}

fn write_indent(out: &mut String, indent_level: usize) {
    for _ in 0..indent_level {
        out.push_str("    ");
    }
}

pub(super) fn property_key(name: &str) -> String {
    if is_safe_identifier(name) {
        name.to_string()
    } else {
        let mut quoted = String::from("'");
        for ch in name.chars() {
            match ch {
                '\\' => quoted.push_str("\\\\"),
                '\'' => quoted.push_str("\\'"),
                _ => quoted.push(ch),
            }
        }
        quoted.push('\'');
        quoted
    }
}

fn is_safe_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_' || first == '$') {
        return false;
    }
    for ch in chars {
        if !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '$') {
            return false;
        }
    }
    true
}

fn print_string_literal(out: &mut String, value: &str) {
    out.push('\'');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out.push('\'');
}
