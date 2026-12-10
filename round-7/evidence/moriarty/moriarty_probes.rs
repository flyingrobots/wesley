//! Moriarty round-7 probes (Baker Street case wesley-pr1104-r7). Each probe
//! prints the normalizer's result for one input, and its re-normalization, so
//! the report can quote the observed bytes. Panics are caught and printed.

use wesley_core::{list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl};

fn show(label: &str, sdl: &str) -> Option<String> {
    let result = std::panic::catch_unwind(|| normalize_schema_sdl(sdl));
    println!("==== {label}\n--- input\n{sdl}");
    match result {
        Err(_) => {
            println!("--- PANIC");
            None
        }
        Ok(Err(error)) => {
            println!("--- error: {error:?}");
            None
        }
        Ok(Ok(text)) => {
            println!("--- normalized\n{text}");
            let again = normalize_schema_sdl(&text);
            match &again {
                Ok(second) if second == &text => println!("--- fixed point: yes"),
                Ok(second) => println!("--- fixed point: NO\n{second}"),
                Err(error) => println!("--- renormalize error: {error:?}"),
            }
            Some(text)
        }
    }
}

fn ops(label: &str, sdl: &str) {
    match list_schema_operations_sdl(sdl) {
        Ok(list) => {
            let names: Vec<String> = list
                .iter()
                .map(|op| format!("{:?} {}.{}", op.operation_type, op.root_type_name, op.field_name))
                .collect();
            println!("--- operations of {label}: {names:?}");
        }
        Err(error) => println!("--- operations of {label}: error {error:?}"),
    }
}

#[test]
fn moriarty_probes() {
    // P1 lone trailing surrogate escape in the schema description.
    show(
        "P1 lone low surrogate in schema description",
        "\"\\uDC00\"\nschema { query: Q }\ntype Q { a: Int }\n",
    );
    show(
        "P1b lone low surrogate in schema directive string",
        "directive @d(x: String) on SCHEMA\nschema @d(x: \"\\uDC00\") { query: Q }\ntype Q { a: Int }\n",
    );

    // P2 repeats of one repeatable directive split between definition and
    // extension, in two document orders that mean the same schema.
    let a = show(
        "P2a definition first",
        "directive @r(v: Int) repeatable on SCHEMA\nschema @r(v: 1) { query: Q }\nextend schema @r(v: 2)\ntype Q { a: Int }\n",
    );
    let b = show(
        "P2b extension first",
        "directive @r(v: Int) repeatable on SCHEMA\nextend schema @r(v: 2)\nschema @r(v: 1) { query: Q }\ntype Q { a: Int }\n",
    );
    println!("P2 same normal form: {}", a == b);

    // P3 orphan object extension named Mutation.
    let p3 = "type Query { a: Int }\nextend type Mutation { m: Int }\n";
    if let Some(text) = show("P3 orphan extend type Mutation", p3) {
        ops("P3 source", p3);
        ops("P3 normalized", &text);
    }

    // P4 directive on a schema with no root at all.
    show(
        "P4 extend schema directive with no types",
        "directive @a on SCHEMA\nextend schema @a\nscalar S\n",
    );

    // P5 description on extend schema.
    show(
        "P5 description on extend schema",
        "\"d\"\nextend schema @a\ndirective @a on SCHEMA\ntype Query { a: Int }\n",
    );

    // P7 non-repeatable directive applied twice on the schema.
    show(
        "P7 non-repeatable twice on schema",
        "directive @a on SCHEMA\nschema @a { query: Q }\nextend schema @a\ntype Q { a: Int }\n",
    );
    show(
        "P7b non-repeatable twice on a type (control)",
        "directive @a on OBJECT\ntype Query @a @a { a: Int }\n",
    );

    // P8 declared argument type mismatch on a schema directive.
    show(
        "P8 string given to Int argument on schema",
        "directive @d(x: Int) on SCHEMA\nextend schema @d(x: \"s\")\ntype Query { a: Int }\n",
    );
    show(
        "P8b string given to Int argument on type (control)",
        "directive @d(x: Int) on OBJECT\ntype Query @d(x: \"s\") { a: Int }\n",
    );

    // P9 schema directive declared for another location.
    show(
        "P9 OBJECT-only directive on schema",
        "directive @d on OBJECT\nextend schema @d\ntype Query { a: Int }\n",
    );
    show(
        "P9b SCHEMA-only directive on type (control)",
        "directive @d on SCHEMA\ntype Query @d { a: Int }\n",
    );

    // P10 undeclared directive on the schema (non wes_).
    show(
        "P10 undeclared directive on schema",
        "extend schema @nowhere\ntype Query { a: Int }\n",
    );
    show(
        "P10b undeclared directive on type (control)",
        "type Query @nowhere { a: Int }\n",
    );

    // P11 required directive argument missing on the schema.
    show(
        "P11 required argument missing on schema",
        "directive @d(x: Int!) on SCHEMA\nextend schema @d\ntype Query { a: Int }\n",
    );
    show(
        "P11b required argument missing on type (control)",
        "directive @d(x: Int!) on OBJECT\ntype Query @d { a: Int }\n",
    );

    // P12 explicit root to an extension-only type.
    show(
        "P12 root bound to an extension-only type",
        "schema { query: Q }\nextend type Q { a: Int }\n",
    );

    // P13 description with a braced unicode escape and an astral character.
    show(
        "P13 braced unicode escape in description",
        "\"a\\u{1F600}b\"\nschema { query: Q }\ntype Q { a: Int }\n",
    );

    // P14 default root names bound crosswise.
    show(
        "P14 Query and Mutation swapped",
        "schema { query: Mutation, mutation: Query }\ntype Query { a: Int }\ntype Mutation { b: Int }\n",
    );

    // P16 a non-object type of a default root name: an explicit binding equal
    // to the implicit roots must share the implicit bytes (#1110 row 1).
    let explicit = show(
        "P16a explicit query beside input Mutation",
        "schema { query: Query }\ntype Query { a: Int }\ninput Mutation { b: Int }\n",
    );
    let implicit = show(
        "P16b implicit beside input Mutation",
        "type Query { a: Int }\ninput Mutation { b: Int }\n",
    );
    println!("P16 same normal form: {}", explicit == implicit);
    let explicit = show(
        "P16c explicit query beside interface Subscription",
        "schema { query: Query }\ntype Query { a: Int }\ninterface Subscription { b: Int }\n",
    );
    let implicit = show(
        "P16d implicit beside interface Subscription",
        "type Query { a: Int }\ninterface Subscription { b: Int }\n",
    );
    println!("P16 interface same normal form: {}", explicit == implicit);

    // P17 descriptions holding control characters other than tab and line feed.
    for (label, escaped) in [
        ("P17a U+0001", "a\\u0001b"),
        ("P17b U+0000", "a\\u0000b"),
        ("P17c U+007F", "a\\u007Fb"),
        ("P17d U+0085", "a\\u0085b"),
        ("P17e U+000C", "a\\fb"),
    ] {
        show(
            label,
            &format!("\"{escaped}\"\nschema {{ query: Q }}\ntype Q {{ a: Int }}\n"),
        );
    }

    // P15 lowering versus normalizing: lower accepts?
    for (label, sdl) in [
        ("P7 lower", "directive @a on SCHEMA\nschema @a { query: Q }\nextend schema @a\ntype Q { a: Int }\n"),
        ("P8 lower", "directive @d(x: Int) on SCHEMA\nextend schema @d(x: \"s\")\ntype Query { a: Int }\n"),
    ] {
        println!("{label}: {:?}", lower_schema_sdl(sdl).map(|_| "ok"));
    }
}
