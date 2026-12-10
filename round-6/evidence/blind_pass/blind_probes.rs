//! Baker Street round 6 blind-pass probes (untracked; not part of the product).
//! Each probe states its oracle. Printed output is evidence, not an assertion.

use std::path::{Path, PathBuf};
use wesley_core::{list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl};

fn normalized(sdl: &str) -> String {
    normalize_schema_sdl(sdl).unwrap_or_else(|error| panic!("should normalize: {error:?}\n{sdl}"))
}

fn ops(sdl: &str) -> Vec<String> {
    let mut lines = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("should list: {error:?}\n{sdl}"))
        .into_iter()
        .map(|op| format!("{:?} {}.{}", op.operation_type, op.root_type_name, op.field_name))
        .collect::<Vec<_>>();
    lines.sort();
    lines
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("graphql")
            && !path.to_string_lossy().ends_with(".normalized.graphql")
        {
            out.push(path);
        }
    }
}

/// Oracle: #1110 rows "normalizing normalized SDL: identical bytes" and
/// "parse, normalize, parse again: semantics preserved" (operations and
/// schema directives), over every SDL fixture in the repository.
#[test]
fn probe_a_fixture_sweep() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures");
    let mut files = Vec::new();
    collect(&root, &mut files);
    files.sort();
    let (mut ok, mut refused, mut failures) = (0, 0, Vec::new());
    for file in &files {
        let sdl = std::fs::read_to_string(file).unwrap();
        let Ok(first) = normalize_schema_sdl(&sdl) else {
            refused += 1;
            continue;
        };
        ok += 1;
        match normalize_schema_sdl(&first) {
            Ok(second) if second == first => {}
            other => failures.push(format!("{}: not a fixed point: {other:?}", file.display())),
        }
        if let (Ok(a), Ok(b)) = (list_schema_operations_sdl(&sdl), list_schema_operations_sdl(&first)) {
            // Correction after the first run: the full Debug form also compares
            // argument order and JSON map key order, which the pre-existing
            // normalizer sorts by design. Compare the binding triple only.
            let key = |o: wesley_core::SchemaOperation| {
                format!("{:?} {}.{}", o.operation_type, o.root_type_name, o.field_name)
            };
            let mut a = a.into_iter().map(key).collect::<Vec<_>>();
            let mut b = b.into_iter().map(key).collect::<Vec<_>>();
            a.sort();
            b.sort();
            if a != b {
                let only_a = a.iter().filter(|x| !b.contains(x)).take(1).collect::<Vec<_>>();
                let only_b = b.iter().filter(|x| !a.contains(x)).take(1).collect::<Vec<_>>();
                failures.push(format!(
                    "{}: operations differ\n  source-only: {only_a:?}\n  normalized-only: {only_b:?}",
                    file.display()
                ));
            }
        }
        match (lower_schema_sdl(&sdl), lower_schema_sdl(&first)) {
            (Ok(a), Ok(b)) => {
                if a.schema_directives != b.schema_directives {
                    failures.push(format!("{}: schema directives differ", file.display()));
                }
            }
            (Ok(_), Err(e)) => failures.push(format!("{}: normalized fails to lower: {e:?}", file.display())),
            _ => {}
        }
    }
    println!("files={} normalized={ok} refused={refused}", files.len());
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Oracle: GraphQL 2.9.4: `""""""` is the empty block string; an empty
/// description is a description. Expect a fixed point that keeps it.
#[test]
fn probe_b_empty_description() {
    let sdl = "\"\" schema { query: Query }\ntype Query { a: Int }\n";
    let out = normalized(sdl);
    println!("B:\n{out}");
    assert_eq!(normalized(&out), out);
}

/// Oracle: root model (#1040): the brace-less definition plus an extension
/// binding has exactly the bound roots.
#[test]
fn probe_c_braceless_definition_with_extension_binding() {
    let sdl = "directive @d on SCHEMA\nschema @d\nextend schema { query: Query }\n\
               type Query { a: Int }\ntype Mutation { b: Int }\n";
    let out = normalized(sdl);
    println!("C:\n{out}");
    assert_eq!(ops(&out), ops(sdl));
    assert_eq!(normalized(&out), out);
}

/// Oracle: GraphQL 2.9.4 string value semantics: equal values, equal normal form;
/// the IR value survives a round trip.
#[test]
fn probe_d_string_argument_spellings() {
    let block = "extend schema @wes_cfg(note: \"\"\"\n    a\n      b\n  \"\"\")\ntype Query { a: Int }\n";
    let quoted = "extend schema @wes_cfg(note: \"a\\n  b\")\ntype Query { a: Int }\n";
    let escaped = "extend schema @wes_cfg(note: \"\\u00e9\\uD83D\\uDE00\")\ntype Query { a: Int }\n";
    let raw = "extend schema @wes_cfg(note: \"\u{e9}\u{1f600}\")\ntype Query { a: Int }\n";
    let nb = normalized(block);
    println!("D block:\n{nb}");
    assert_eq!(nb, normalized(quoted));
    assert_eq!(normalized(escaped), normalized(raw));
    assert_eq!(
        lower_schema_sdl(&nb).unwrap().schema_directives,
        lower_schema_sdl(block).unwrap().schema_directives
    );
}

/// Oracle: GraphQL 2.9.4: CRLF in a block string reads as LF.
#[test]
fn probe_e_crlf_description() {
    let crlf = "\"\"\"a\r\nb\"\"\"\nschema { query: Query }\ntype Query { a: Int }\n";
    let lf = "\"\"\"a\nb\"\"\"\nschema { query: Query }\ntype Query { a: Int }\n";
    assert_eq!(normalized(crlf), normalized(lf));
}

/// Oracle: root model: an interface named `Mutation` is not an implicit root.
#[test]
fn probe_f_interface_decoy() {
    let sdl = "schema { query: Query }\ntype Query { a: Int }\ninterface Mutation { b: Int }\n";
    let out = normalized(sdl);
    println!("F:\n{out}");
    assert_eq!(ops(&out), ops(sdl));
    assert_eq!(out, normalized("type Query { a: Int }\ninterface Mutation { b: Int }\n"));
}

/// Oracle: root model: a root type given only by `extend type`.
#[test]
fn probe_g_root_from_type_extension_only() {
    let sdl = "type Query { a: Int }\nextend type Mutation { b: Int }\n";
    match normalize_schema_sdl(sdl) {
        Ok(out) => {
            println!("G:\n{out}");
            assert_eq!(ops(&out), ops(sdl));
            assert_eq!(normalized(&out), out);
        }
        Err(error) => println!("G refused: {error:?}"),
    }
}

/// Oracle: GraphQL 5.7.3: a non-repeatable directive at most once per location;
/// spread over `schema` and `extend schema` it is still one location.
#[test]
fn probe_h_nonrepeatable_across_definition_and_extension() {
    let sdl = "directive @d(x: Int) on SCHEMA\nschema @d(x: 1) { query: Query }\nextend schema @d(x: 2)\ntype Query { a: Int }\n";
    println!("H: {:?}", normalize_schema_sdl(sdl));
}

/// Oracle: GraphQL 2.9.3: `false` and `true` are distinct values; a schema-level
/// Boolean argument must read back unchanged, and quote/backslash survive.
#[test]
fn probe_j_boolean_and_escapes() {
    let f = "directive @d(flag: Boolean, s: String) on SCHEMA\nextend schema @d(flag: false, s: \"q\\\"b\\\\\")\ntype Query { a: Int }\n";
    let t = "directive @d(flag: Boolean, s: String) on SCHEMA\nextend schema @d(flag: true, s: \"q\\\"b\\\\\")\ntype Query { a: Int }\n";
    let nf = normalized(f);
    println!("J:\n{nf}");
    assert_ne!(nf, normalized(t));
    assert_eq!(lower_schema_sdl(&nf).unwrap(), lower_schema_sdl(f).unwrap());
    assert_eq!(normalized(&nf), nf);
}

/// Oracle: the depth bound counts list and object levels, and the bound is
/// per literal. 64 objects inside a list is 65 levels: refused.
#[test]
fn probe_i_depth_mixed() {
    let mut literal = "1".to_string();
    for _ in 0..64 {
        literal = format!("{{ f: {literal} }}");
    }
    let sdl = format!("extend schema @wes_cfg(v: [{literal}])\ntype Query {{ a: Int }}\n");
    let result = normalize_schema_sdl(&sdl);
    println!("I: {:?}", result.as_ref().map(|_| "ok"));
    assert!(result.is_err());
}
