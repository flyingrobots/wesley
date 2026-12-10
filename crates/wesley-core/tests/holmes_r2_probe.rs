//! Holmes probe, case wesley-pr1101-r2. Compiles at base, prior and candidate.
//! Prints, for each decision-table row, the canonical bytes of every
//! defaultValue in the lowered IR and in list_schema_operations_sdl, the
//! registry hash, or the lowering error. With HOLMES_CORPUS set, also prints
//! the registry hash of every schema file in that directory.

use wesley_core::{
    WesleyError, compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl,
    to_canonical_json,
};

fn collect(path: &str, v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::Object(map) => {
            for (k, child) in map {
                if k == "defaultValue" && !child.is_null() {
                    out.push(format!("{path}={}", to_canonical_json(child).unwrap()));
                }
                let name = map.get("name").and_then(|n| n.as_str()).unwrap_or("");
                collect(&format!("{path}/{name}"), child, out);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect(path, item, out);
            }
        }
        _ => {}
    }
}

fn err(e: &WesleyError) -> String {
    match e {
        WesleyError::LoweringError { message, area } => format!("ERR area={area} msg={message}"),
        other => format!("ERR {other:?}"),
    }
}

fn row(label: &str, sdl: &str) {
    match lower_schema_sdl(sdl) {
        Ok(ir) => {
            let mut d = Vec::new();
            collect("", &serde_json::to_value(&ir).unwrap(), &mut d);
            d.sort();
            d.dedup();
            let ops = match list_schema_operations_sdl(sdl) {
                Ok(ops) => {
                    let mut o = Vec::new();
                    collect("", &serde_json::to_value(&ops).unwrap(), &mut o);
                    o.sort();
                    o.dedup();
                    format!("{o:?}")
                }
                Err(e) => err(&e),
            };
            println!(
                "ROW {label}: defaults={d:?} ops={ops} hash={}",
                compute_registry_hash(&ir).unwrap()
            );
        }
        Err(e) => println!("ROW {label}: {}", err(&e)),
    }
}

fn dir(lit: &str) -> String {
    format!("directive @f(x: Float = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}")
}

const MAX_F64_INT: &str = "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368";
const MAX_F64_INT_PLUS1: &str = "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858369";
// 2^1024: first power of two past f64::MAX.
const TWO_POW_1024: &str = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";

#[test]
fn holmes_r2_probe() {
    // Row 1: 1, 1.0, 1e0 identical, in each position.
    for lit in ["1", "1.0", "1e0", "10e-1", "0.1e1"] {
        row(&format!("dir_{lit}"), &dir(lit));
        row(
            &format!("fieldarg_{lit}"),
            &format!("type Query {{ ok(x: Float = {lit}): Boolean }}"),
        );
        row(
            &format!("inputfield_{lit}"),
            &format!("input I {{ x: Float = {lit} }} type Query {{ ok(i: I): Boolean }}"),
        );
        row(
            &format!("nonnull_{lit}"),
            &format!("type Query {{ ok(x: Float! = {lit}): Boolean }}"),
        );
    }
    // Row 2: 1.0 vs 1.5.
    row("dir_1.5", &dir("1.5"));
    // Rows 3-5: exactness.
    for lit in [
        "9007199254740992",
        "9007199254740993",
        "-9007199254740993",
        "9007199254740994",
        "9223372036854775807",
        "9223372036854775808",
        "18446744073709551615",
        "18446744073709551616",
        "18446744073709551617",
        "-18446744073709551616",
        "1267650600228229401496703205376",
        MAX_F64_INT,
        MAX_F64_INT_PLUS1,
        TWO_POW_1024,
    ] {
        let short = if lit.len() > 40 {
            format!("{}..{}d", lit.get(..12).unwrap_or(lit), lit.len())
        } else {
            lit.to_string()
        };
        row(&format!("dir_{short}"), &dir(lit));
        row(
            &format!("fieldarg_{short}"),
            &format!("type Query {{ ok(x: Float = {lit}): Boolean }}"),
        );
        row(
            &format!("inputfield_{short}"),
            &format!("input I {{ x: Float = {lit} }} type Query {{ ok(i: I): Boolean }}"),
        );
        row(
            &format!("list_{short}"),
            &format!("type Query {{ ok(x: [Float] = [1, {lit}]): Boolean }}"),
        );
        row(
            &format!("single_as_list_{short}"),
            &format!("type Query {{ ok(x: [Float] = {lit}): Boolean }}"),
        );
    }
    // Decimal and exponent forms of 2^53+1: same semantic value as the rejected integer form.
    for lit in [
        "9007199254740993.0",
        "9.007199254740993e15",
        "9007199254740992.0",
    ] {
        row(&format!("dir_{lit}"), &dir(lit));
    }
    // Row 6: overflow / non-finite.
    for lit in ["1e309", "-1e309", "1e999"] {
        row(&format!("dir_{lit}"), &dir(lit));
    }
    row("dir_huge_int", &dir(&format!("1{}", "0".repeat(400))));
    row(
        "fieldarg_neg_huge_int",
        &format!(
            "type Query {{ ok(x: Float = -1{}): Boolean }}",
            "0".repeat(400)
        ),
    );
    row("dir_enum_Infinity", &dir("Infinity"));
    row("dir_enum_NaN", &dir("NaN"));
    row("dir_string_1", &dir("\"1\""));
    // Row 7: signed zero.
    for lit in ["0", "-0", "0.0", "-0.0", "0e0", "-0e0", "0e5", "-0.0e-3"] {
        row(&format!("dir_zero_{lit}"), &dir(lit));
        row(
            &format!("inputfield_zero_{lit}"),
            &format!("input I {{ x: Float = {lit} }} type Query {{ ok(i: I): Boolean }}"),
        );
    }
    row(
        "list_zeros",
        "type Query { ok(x: [Float] = [0, -0, 0.0, -0.0]): Boolean }",
    );
    row(
        "nested_list",
        "type Query { ok(x: [[Float]] = [[1, -0], [2.5]]): Boolean }",
    );
    // Row 8: Int unaffected.
    for lit in [
        "7",
        "-3",
        "0",
        "-0",
        "2147483647",
        "2147483648",
        "-2147483649",
        "9223372036854775808",
        "1.0",
    ] {
        row(
            &format!("int_dir_{lit}"),
            &format!(
                "directive @f(x: Int = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}"
            ),
        );
        row(
            &format!("int_fieldarg_{lit}"),
            &format!("type Query {{ ok(x: Int = {lit}): Boolean }}"),
        );
        row(
            &format!("int_inputfield_{lit}"),
            &format!("input I {{ x: Int = {lit} }} type Query {{ ok(i: I): Boolean }}"),
        );
    }
    row(
        "int_list",
        "type Query { ok(x: [Int] = [1, -0, 2147483648]): Boolean }",
    );
    // Row 9: custom scalars unaffected.
    for lit in [
        "1",
        "-0",
        "1.0",
        "1e0",
        "9007199254740993",
        "18446744073709551617",
        "99999999999999999999",
        "1e999",
    ] {
        row(
            &format!("big_dir_{lit}"),
            &format!(
                "scalar Big directive @f(x: Big = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}"
            ),
        );
        row(
            &format!("big_fieldarg_{lit}"),
            &format!("scalar Big type Query {{ ok(x: Big = {lit}): Boolean }}"),
        );
        row(
            &format!("big_inputfield_{lit}"),
            &format!("scalar Big input I {{ x: Big = {lit} }} type Query {{ ok(i: I): Boolean }}"),
        );
    }
    // A custom scalar named like Float in a list wrapper, and a Float-named enum? (type-directed only)
    row("ID_default_1", "type Query { ok(x: ID = 1): Boolean }");
    row(
        "String_default",
        "type Query { ok(x: String = \"1\"): Boolean }",
    );
    // F-3 (tracked #1119): nested and applied Float values.
    row(
        "f3_nested_obj_int",
        "input R { max: Float } type Query { ok(r: R = {max: 1}): Boolean }",
    );
    row(
        "f3_nested_obj_dec",
        "input R { max: Float } type Query { ok(r: R = {max: 1.0}): Boolean }",
    );
    row(
        "f3_usage_int",
        "directive @d(a: Float) on FIELD_DEFINITION type Query { ok: Boolean @d(a: 18446744073709551616) }",
    );
    row(
        "f3_usage_dec",
        "directive @d(a: Float) on FIELD_DEFINITION type Query { ok: Boolean @d(a: 18446744073709551616.0) }",
    );
    // F-2: Int range on field args/input fields.
    row(
        "f2_int_fieldarg_big",
        "type Query { ok(x: Int = 9223372036854775808): Boolean }",
    );
    row(
        "f2_int_inputfield_big",
        "input R { n: Int = 2147483648 } type Query { ok(r: R): Boolean }",
    );
    // F-4: error area for field arg / input field / operation-only position.
    row(
        "f4_fieldarg_inexact",
        "type Query { ok(x: Float = 9007199254740993): Boolean }",
    );
    row(
        "f4_inputfield_inexact",
        "input I { x: Float = 9007199254740993 } type Query { ok(i: I): Boolean }",
    );
    row(
        "f4_mutation_arg_inexact",
        "schema { query: Q mutation: M } type Q { ok: Boolean } type M { go(x: Float = 9007199254740993): Boolean }",
    );
    match list_schema_operations_sdl("type Query { ok(x: Float = 9007199254740993): Boolean }") {
        Ok(ops) => println!("ROW f4_ops_only: ok {}", ops.len()),
        Err(e) => println!("ROW f4_ops_only: {}", err(&e)),
    }

    if let Ok(dir) = std::env::var("HOLMES_CORPUS") {
        let mut paths: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        paths.sort();
        for p in paths {
            let sdl = std::fs::read_to_string(&p).unwrap();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            match lower_schema_sdl(&sdl) {
                Ok(ir) => println!("HASH {name} {}", compute_registry_hash(&ir).unwrap()),
                Err(e) => println!("HASH {name} {}", err(&e).replace('\n', " ")),
            }
        }
    }
}
