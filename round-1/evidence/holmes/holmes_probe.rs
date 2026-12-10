//! Holmes scratch probe for case wesley-pr1104-r1. Not part of the change.
//! Prints observations; it asserts nothing, so a pass is not a verdict.
#![allow(warnings)]

use wesley_core::{
    compute_content_hash, compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl,
    normalize_schema_sdl,
};

fn ops(sdl: &str) -> String {
    match list_schema_operations_sdl(sdl) {
        Ok(list) => {
            let mut lines = list
                .into_iter()
                .map(|o| format!("{:?} {}.{}", o.operation_type, o.root_type_name, o.field_name))
                .collect::<Vec<_>>();
            lines.sort();
            format!("{lines:?}")
        }
        Err(error) => format!("ERR {error:?}"),
    }
}

fn reg(sdl: &str) -> String {
    match lower_schema_sdl(sdl) {
        Ok(ir) => compute_registry_hash(&ir).unwrap_or_else(|e| format!("ERR {e:?}")),
        Err(error) => format!("ERR {error:?}"),
    }
}

fn report(label: &str, sdl: &str) -> Option<String> {
    println!("=== {label}");
    println!("--- input\n{sdl}");
    let first = match normalize_schema_sdl(sdl) {
        Ok(text) => text,
        Err(error) => {
            println!("--- normalize ERR {error:?}\n");
            return None;
        }
    };
    println!("--- normalized ({})\n{first}", compute_content_hash(&first));
    match normalize_schema_sdl(&first) {
        Ok(second) => {
            println!("--- idempotent: {}", second == first);
            if second != first {
                println!("--- second pass\n{second}");
                match normalize_schema_sdl(&second) {
                    Ok(third) => println!("--- third == second: {}", third == second),
                    Err(error) => println!("--- third pass ERR {error:?}"),
                }
            }
        }
        Err(error) => println!("--- second pass ERR {error:?}"),
    }
    println!("--- ops before {}", ops(sdl));
    println!("--- ops after  {}", ops(&first));
    let ir_equal = match (lower_schema_sdl(sdl), lower_schema_sdl(&first)) {
        (Ok(a), Ok(b)) => format!("{}", a == b),
        (a, b) => format!("ERR before={:?} after={:?}", a.err(), b.err()),
    };
    println!("--- IR equal before/after: {ir_equal}");
    println!("--- registry before {}", reg(sdl));
    println!("--- registry after  {}\n", reg(&first));
    Some(first)
}

fn same(label: &str, a: &str, b: &str) {
    let (na, nb) = (normalize_schema_sdl(a), normalize_schema_sdl(b));
    println!(
        "### {label}: normalized equal = {}; registry equal = {}",
        na == nb,
        reg(a) == reg(b)
    );
    println!("    a: {:?}\n    b: {:?}\n", na, nb);
}

const Q: &str = "type Query { a: Int }\n";

#[test]
fn holmes_probe() {
    // Descriptions on the schema definition.
    report("desc-plain", &format!("\"plain\" schema {{ query: Query }}\n{Q}"));
    report("desc-empty", &format!("\"\" schema {{ query: Query }}\n{Q}"));
    report(
        "desc-ends-with-quote",
        &format!("\"say \\\"hi\\\"\" schema {{ query: Query }}\n{Q}"),
    );
    report(
        "desc-backslash",
        &format!("\"a\\\\b\" schema {{ query: Query }}\n{Q}"),
    );
    report(
        "desc-indented-second-line",
        &format!("\"first\\n  second\" schema {{ query: Query }}\n{Q}"),
    );
    report(
        "desc-leading-space",
        &format!("\"  lead\" schema {{ query: Query }}\n{Q}"),
    );
    report(
        "desc-leading-newline",
        &format!("\"\\nlead\" schema {{ query: Query }}\n{Q}"),
    );
    report(
        "desc-contains-triple-quote",
        &format!("\"a \\\"\\\"\\\" b\" schema {{ query: Query }}\n{Q}"),
    );
    // Same description shapes on a type: is the behavior older than this change?
    report("type-desc-ends-with-quote", "\"say \\\"hi\\\"\" type Query { a: Int }\n");
    report(
        "type-desc-indented-second-line",
        "\"first\\n  second\" type Query { a: Int }\n",
    );
    report("type-desc-leading-newline", "\"\\nlead\" type Query { a: Int }\n");

    // Description distinctions.
    same(
        "description vs none",
        &format!("\"d\" schema {{ query: Query }}\n{Q}"),
        &format!("schema {{ query: Query }}\n{Q}"),
    );
    same(
        "two descriptions",
        &format!("\"d\" schema {{ query: Query }}\n{Q}"),
        &format!("\"e\" schema {{ query: Query }}\n{Q}"),
    );
    same(
        "empty description vs none",
        &format!("\"\" schema {{ query: Query }}\n{Q}"),
        &format!("schema {{ query: Query }}\n{Q}"),
    );

    // Schema-level directive order.
    let dirs = "directive @a on SCHEMA\ndirective @b on SCHEMA\n";
    same(
        "schema directive order, different names",
        &format!("{dirs}schema @a @b {{ query: Query }}\n{Q}"),
        &format!("{dirs}schema @b @a {{ query: Query }}\n{Q}"),
    );
    let rep = "directive @t(n: Int) repeatable on SCHEMA\n";
    same(
        "schema directive order, repeats",
        &format!("{rep}schema @t(n: 1) @t(n: 2) {{ query: Query }}\n{Q}"),
        &format!("{rep}schema @t(n: 2) @t(n: 1) {{ query: Query }}\n{Q}"),
    );
    same(
        "directive on definition vs on extension",
        &format!("{dirs}schema @a {{ query: Query }}\n{Q}"),
        &format!("{dirs}extend schema @a\n{Q}"),
    );
    same(
        "type directive order, different names (older policy)",
        "directive @a on OBJECT\ndirective @b on OBJECT\ntype Query @a @b { a: Int }\n",
        "directive @a on OBJECT\ndirective @b on OBJECT\ntype Query @b @a { a: Int }\n",
    );

    // Root shapes outside the generated family.
    report(
        "one type for two kinds",
        &format!("schema {{ query: Query mutation: Query }}\n{Q}"),
    );
    report(
        "interface named Mutation",
        &format!("schema {{ query: Query }}\n{Q}interface Mutation {{ b: Int }}\n"),
    );
    report(
        "implicit, interface named Mutation",
        &format!("{Q}interface Mutation {{ b: Int }}\n"),
    );
    report(
        "default name swapped",
        "schema { query: Mutation mutation: Query }\ntype Query { a: Int }\ntype Mutation { b: Int }\n",
    );
    report(
        "extension replaces implicit query",
        &format!("{Q}type Other {{ o: Int }}\nextend schema {{ query: Other }}\n"),
    );
    report(
        "root only via extend type",
        "schema { query: Query }\ntype Query { a: Int }\nextend type Query { b: Int }\n",
    );
    report(
        "no schema, no root types, directive only",
        "directive @a on SCHEMA\nextend schema @a\ntype T { a: Int }\n",
    );
    report(
        "definition without braces plus extension binding",
        "directive @a on SCHEMA\nschema @a\nextend schema { query: T }\ntype T { a: Int }\n",
    );
    report("empty braces", &format!("schema {{ }}\n{Q}"));
    report(
        "description, braces-less, no roots",
        &format!("\"d\" schema\n{Q}"),
    );
    report(
        "description and directive on implicit-equal roots",
        &format!("directive @a on SCHEMA\n\"d\" schema @a {{ query: Query }}\n{Q}"),
    );
    report(
        "binding to undefined type",
        &format!("schema {{ query: Missing }}\n{Q}"),
    );
    report(
        "duplicate kind in one definition",
        "schema { query: A query: B }\ntype A { a: Int }\ntype B { b: Int }\n",
    );
    report(
        "subscription only",
        "schema { subscription: S }\ntype S { s: Int }\ntype Query { a: Int }\n",
    );

    // README Listing 3.
    report(
        "readme-listing-3",
        "schema { query: Storefront }\nextend schema { mutation: Checkout }\ntype Storefront { product(id: ID!): String }\ntype Checkout { pay(order: ID!): Boolean! }\ntype Mutation { legacy: Boolean }\n",
    );
}
