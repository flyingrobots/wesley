//! Blind-pass probes (Baker Street wesley-pr1104-r7). Investigative only:
//! each probe prints what the normalizer does with one input, and records
//! a fixed-point and operation-preservation check where meaningful.

use std::panic::{AssertUnwindSafe, catch_unwind};
use wesley_core::{list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl};

fn ops(sdl: &str) -> Result<Vec<String>, String> {
    list_schema_operations_sdl(sdl)
        .map(|operations| {
            let mut lines = operations
                .into_iter()
                .map(|op| {
                    format!(
                        "{:?} {}.{}",
                        op.operation_type, op.root_type_name, op.field_name
                    )
                })
                .collect::<Vec<_>>();
            lines.sort();
            lines
        })
        .map_err(|error| format!("{error:?}"))
}

fn probe(label: &str, sdl: &str) {
    let outcome = catch_unwind(AssertUnwindSafe(|| normalize_schema_sdl(sdl)));
    match outcome {
        Err(_) => eprintln!("=== {label}\nSOURCE:\n{sdl}\nPANIC in normalize_schema_sdl\n"),
        Ok(Err(error)) => {
            let lowered = catch_unwind(AssertUnwindSafe(|| lower_schema_sdl(sdl).is_ok()));
            eprintln!(
                "=== {label}\nSOURCE:\n{sdl}\nREFUSED: {error:?}\nlower_schema_sdl ok: {lowered:?}\n"
            );
        }
        Ok(Ok(normalized)) => {
            let again = catch_unwind(AssertUnwindSafe(|| normalize_schema_sdl(&normalized)));
            let fixed = match &again {
                Ok(Ok(text)) => format!("{}", text == &normalized),
                Ok(Err(error)) => format!("re-normalize refused: {error:?}"),
                Err(_) => "re-normalize PANIC".to_string(),
            };
            let ops_before = ops(sdl);
            let ops_after = ops(&normalized);
            let ir_same = match (lower_schema_sdl(sdl), lower_schema_sdl(&normalized)) {
                (Ok(a), Ok(b)) => format!("{}", a == b),
                (a, b) => format!("lower src ok={} norm ok={}", a.is_ok(), b.is_ok()),
            };
            eprintln!(
                "=== {label}\nSOURCE:\n{sdl}\nNORMALIZED:\n{normalized}\nfixed point: {fixed}\nops equal: {}\nops before: {ops_before:?}\nops after: {ops_after:?}\nIR equal: {ir_same}\n",
                ops_before == ops_after
            );
        }
    }
}

#[test]
fn blind_probes() {
    // P1: number spellings claimed in CHANGELOG (1e2 -> 100.0, -0 -> 0).
    probe(
        "P1 numbers",
        "extend schema @wes_n(a: 1e2, b: -0, c: 18446744073709551616, d: -9223372036854775809)\ntype Query { x: Int }\n",
    );
    // P2: brace-less schema definition rescued by an extension binding.
    probe(
        "P2 braceless plus extension binding",
        "directive @a on SCHEMA\nschema @a\nextend schema { mutation: M }\ntype Query { q: Int }\ntype M { m: Int }\n",
    );
    // P3: description written before `extend schema` (grammar-invalid).
    probe(
        "P3 description on extend schema",
        "\"lost?\" extend schema @wes_x\ntype Query { q: Int }\n",
    );
    // P4: default-named mutation root that exists only as a type extension.
    probe(
        "P4 extension-only Mutation, explicit query only",
        "schema { query: Query }\ntype Query { q: Int }\nextend type Mutation { m: Int }\n",
    );
    probe(
        "P4b extension-only Mutation, implicit",
        "type Query { q: Int }\nextend type Mutation { m: Int }\n",
    );
    // P5: non-repeatable directive on both schema and extend schema.
    probe(
        "P5 non-repeatable on schema and extension",
        "directive @a(x: Int) on SCHEMA\nschema @a(x: 1) { query: Query }\nextend schema @a(x: 2)\ntype Query { q: Int }\n",
    );
    // P6: unusual description characters.
    probe(
        "P6 DEL C1 BOM LS",
        "\"a\\u007fb\\u0085c\\ufeffd\\u2028e\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P6b astral via surrogate pair and braces",
        "\"x\\uD83D\\uDE00y\\u{1F600}z\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    // P7: lone surrogate escapes in a schema description and argument.
    probe(
        "P7 lone trailing surrogate in description",
        "\"\\uDC00\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P7b braced surrogate in description",
        "\"\\u{D800}\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P7c lone surrogate on a type description (pre-existing path)",
        "\"\\uDC00\" type Query { q: Int }\n",
    );
    // P8: root bound to a type named Query that is not an object.
    probe(
        "P8 interface named Query bound explicitly",
        "schema { query: Query }\ninterface Query { q: Int }\ntype Impl implements Query { q: Int }\n",
    );
    // P9: block-string argument and string escapes in arguments.
    probe(
        "P9 block string and NUL in argument",
        "extend schema @wes_s(a: \"\"\"\n   one\n     two\n\"\"\", b: \"\\u0000\\\"\\\\/\")\ntype Query { q: Int }\n",
    );
    // P10: description with escaped triple quote in a block string.
    probe(
        "P10 escaped triple quote",
        "\"\"\"say \\\"\"\" here\"\"\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    // P11: description first line indented, single line, and leading-space later line.
    probe(
        "P11 indented single line",
        "\"   lead\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P11b mixed indentation lines",
        "\"a\\n  b\\nc\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    // P12: repeated non-repeatable schema directive with same args, extension first.
    probe(
        "P12 extension before definition",
        "extend schema @wes_t(k: 2)\nschema @wes_t(k: 1) { query: R }\ntype R { q: Int }\n",
    );
    // P13: roots bound to the same type twice.
    probe(
        "P13 one type serves two kinds",
        "schema { query: R mutation: R }\ntype R { q: Int }\n",
    );
    // P14: empty object, empty list, nulls and booleans.
    probe(
        "P14 empty containers",
        "extend schema @wes_e(a: {}, b: [], c: null, d: true, e: false, f: [[]], g: { z: [{}] })\ntype Query { q: Int }\n",
    );
    // P15: no types at all, only a schema extension with a directive.
    probe("P15 nothing but extend schema", "extend schema @wes_only\n");
    // P16: Subscription only.
    probe(
        "P16 implicit subscription only",
        "type Subscription { s: Int }\n",
    );
    // P17: description that is only whitespace inside.
    probe(
        "P17 blank-ish descriptions",
        "\" \" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P17b newline only",
        "\"\\n\" schema { query: Query }\ntype Query { q: Int }\n",
    );
    probe(
        "P17c tab-led later line",
        "\"a\\n\\tb\" schema { query: Query }\ntype Query { q: Int }\n",
    );
}
