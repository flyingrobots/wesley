//! Moriarty round-2 observation probes. Prints one line per case; makes no assertions.
#![allow(missing_docs, clippy::all, reason = "probe")]
use wesley_core::{WesleyError, compute_registry_hash, lower_schema_sdl, to_canonical_json};

fn show(label: &str, sdl: &str) {
    match lower_schema_sdl(sdl) {
        Ok(ir) => {
            let j = to_canonical_json(&ir).unwrap();
            // Extract every defaultValue occurrence for readability.
            let mut defaults = Vec::new();
            let mut rest = j.as_str();
            while let Some(i) = rest.find("\"defaultValue\":") {
                let s = rest.get(i + 15..).unwrap_or("");
                let end = s.find(",\"").unwrap_or(s.len().min(80));
                defaults.push(s.get(..end).unwrap_or(s).to_string());
                rest = s.get(end..).unwrap_or("");
            }
            let h = compute_registry_hash(&ir).unwrap();
            println!(
                "PROBE|{label}|OK|{}|{}",
                defaults.join(" ; "),
                h.get(..16).unwrap_or(h.as_str())
            );
        }
        Err(WesleyError::LoweringError { message, area }) => {
            println!("PROBE|{label}|ERR lowering area={area}|{message}|");
        }
        Err(e) => println!("PROBE|{label}|ERR other|{e:?}|"),
    }
}

fn d(lit: &str) -> String {
    format!("directive @f(x: Float = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}")
}
fn fa(ty: &str, lit: &str) -> String {
    format!("type Query {{ f(x: {ty} = {lit}): Boolean }}")
}
fn inp(ty: &str, lit: &str) -> String {
    format!("input I {{ x: {ty} = {lit} }} type Query {{ f(i: I): Boolean }}")
}

#[test]
fn moriarty_probes() {
    let p2_1023 = "89884656743115795386465259539451236680898848947115328636715040578866337902750481566354238661203768010560056939935696678829394884407208311246423715319737062188883946712432742638151109800623047059726541476042502884419075341171231440736956555270413618581675255342293149119973622969239858152417678164812112068608";
    let p2_1023p1 = "89884656743115795386465259539451236680898848947115328636715040578866337902750481566354238661203768010560056939935696678829394884407208311246423715319737062188883946712432742638151109800623047059726541476042502884419075341171231440736956555270413618581675255342293149119973622969239858152417678164812112068609";
    let p2_1024 = "179769313486231590772930519078902473361797697894230657273430081157732675805500963132708477322407536021120113879871393357658789768814416622492847430639474124377767893424865485276302219601246094119453082952085005768838150682342462881473913110540827237163350510684586298239947245938479716304835356329624224137216";
    let fmax = "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368";
    let fmax_p1 = "179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858369";
    let fmax_quarter = "179769313486231575804128197568503885939002350117941411767545627891801114536396644853619288305177042633935372685103635187590438437370702292699562517687521668833979406288629832876259672468103520237920172119362601898937975098263032931492834697134299320496935997324255116936540444370309403987146642102044149678080";
    let fmax_half = "179769313486231580793728971405303415079934132710037826936173778980444968292764750946649017977587207096330286416692887910946555547851940402630657488671505820681908902000708383676273854845817711531764475730270069855571366959622842914819860834936475292719074168444365510704342711559699508093042880177904174497792";
    let p2_1000 = "10715086071862673209484250490600018105614048117055336074437503883703510511249361224931983788156958581275946729175531468251871452856923140435984577574698574803934567774824230985421074605062371141877954182153046474983581941267398767559165543946077062914571196477686542167660429831652624386837205668069376";
    let neg_fmax_half = format!("-{fmax_half}");
    let neg_p2_1023 = format!("-{p2_1023}");

    let lits: Vec<(&str, String)> = vec![
        ("2^53", "9007199254740992".into()),
        ("2^53+1", "9007199254740993".into()),
        ("2^53+2", "9007199254740994".into()),
        ("2^63", "9223372036854775808".into()),
        ("2^64", "18446744073709551616".into()),
        ("2^64+1", "18446744073709551617".into()),
        ("2^1000", p2_1000.into()),
        ("2^1023", p2_1023.into()),
        ("-2^1023", neg_p2_1023.clone()),
        ("2^1023+1", p2_1023p1.into()),
        ("2^1024(overflow)", p2_1024.into()),
        ("f64MAX", fmax.into()),
        ("f64MAX+1", fmax_p1.into()),
        ("f64MAX+quarter-ulp", fmax_quarter.into()),
        ("f64MAX+half-ulp", fmax_half.into()),
        ("-(f64MAX+half-ulp)", neg_fmax_half.clone()),
        ("leading-zero 007", "007".into()),
        ("leading-zero -007", "-007".into()),
        ("00", "00".into()),
        ("-00", "-00".into()),
        ("0", "0".into()),
        ("-0", "-0".into()),
        ("0.0", "0.0".into()),
        ("-0.0", "-0.0".into()),
        ("0e0", "0e0".into()),
        ("-0e0", "-0e0".into()),
        ("-0e5", "-0e5".into()),
        ("float-form 2^53+1 .0", "9007199254740993.0".into()),
        ("exp-form 2^53+1 e0", "9007199254740993e0".into()),
        ("float-form 2^64+1 .0", "18446744073709551617.0".into()),
        ("1e308", "1e308".into()),
        ("1e309", "1e309".into()),
        ("1e-400 (underflow to 0)", "1e-400".into()),
        ("-1e-400 (underflow to -0)", "-1e-400".into()),
        ("5e-324", "5e-324".into()),
        ("1", "1".into()),
        ("1.0", "1.0".into()),
        ("1e0", "1e0".into()),
        ("1.5", "1.5".into()),
        ("null", "null".into()),
        ("string \"1\"", "\"1\"".into()),
        ("enum ONE", "ONE".into()),
        ("object {a: 1}", "{a: 1}".into()),
    ];
    for (label, lit) in &lits {
        show(&format!("directive Float = {label}"), &d(lit));
    }
    for (label, lit) in &lits {
        show(&format!("fieldarg Float = {label}"), &fa("Float", lit));
        show(&format!("input Float = {label}"), &inp("Float", lit));
    }
    // Wrappers and lists.
    for (ty, lit) in [
        ("Float!", "1"),
        ("Float!", "9007199254740993"),
        ("[Float]", "1"),
        ("[Float]", "9007199254740993"),
        ("[Float]", "[1, null, 2.5]"),
        ("[Float]", "[null]"),
        ("[Float!]!", "[1, -0]"),
        ("[[Float]]", "[[1, 2], [3.5], []]"),
        ("[[Float]]", "[[9007199254740993]]"),
        ("[[Float!]!]!", "[[1e0, 0]]"),
        ("[[Float]]", "1"),
        ("[Float]", "[1, [2]]"),
        ("[Float]", "[1, \"2\"]"),
    ] {
        show(&format!("fieldarg {ty} = {lit}"), &fa(ty, lit));
        show(&format!("input {ty} = {lit}"), &inp(ty, lit));
        show(
            &format!("directive {ty} = {lit}"),
            &format!(
                "directive @f(x: {ty} = {lit}) on FIELD_DEFINITION type Query {{ ok: Boolean }}"
            ),
        );
    }
    // Type-directed only: other declared types.
    for (ty, lit) in [
        ("Int", "1"),
        ("Int", "9007199254740993"),
        ("Int", "1.0"),
        ("Int", "1e999"),
        ("String", "\"1\""),
        ("String", "\"9007199254740993\""),
        ("ID", "1"),
        ("ID", "\"1.0\""),
        ("ID", "9007199254740993"),
        ("[Int]", "[1, 2]"),
        ("Boolean", "true"),
    ] {
        show(&format!("fieldarg {ty} = {lit}"), &fa(ty, lit));
        show(&format!("input {ty} = {lit}"), &inp(ty, lit));
    }
    // Custom scalars and names resembling Float.
    for (decl, ty, lit) in [
        ("scalar MyFloat", "MyFloat", "1"),
        ("scalar float", "float", "1"),
        ("scalar FLOAT", "FLOAT", "1"),
        ("scalar Floaty", "Floaty", "9007199254740993"),
        ("scalar Float", "Float", "1"),
        ("scalar Float", "Float", "9007199254740993"),
        ("enum Float { A B }", "Float", "A"),
        ("enum Float { A B }", "Float", "1"),
        ("input Float { a: Int }", "Float", "{a: 1}"),
        ("type Float { a: Int }", "Int", "1"),
    ] {
        show(
            &format!("decl[{decl}] fieldarg {ty} = {lit}"),
            &format!("{decl} type Query {{ f(x: {ty} = {lit}): Boolean }}"),
        );
    }
    // Directive application stays untyped (F-3 / #1119), and object literals.
    show(
        "application @f(x: 1) with x: Float",
        "directive @f(x: Float) on FIELD_DEFINITION type Query { ok: Boolean @f(x: 1) }",
    );
    show(
        "input-object default {x: 1} where x: Float",
        "input I { x: Float } type Query { f(i: I = {x: 1}): Boolean }",
    );
    // Interface field args and extension paths.
    show(
        "interface fieldarg Float = 1",
        "interface N { f(x: Float = 1): Boolean } type Query { ok: Boolean }",
    );
    show(
        "extend input Float = 1",
        "input I { a: Int } extend input I { x: Float = 1 } type Query { f(i: I): Boolean }",
    );
    show(
        "extend type fieldarg Float = 1",
        "type Query { ok: Boolean } extend type Query { f(x: Float = 1): Boolean }",
    );
    show(
        "extend type fieldarg Float = 2^53+1",
        "type Query { ok: Boolean } extend type Query { f(x: Float = 9007199254740993): Boolean }",
    );
}
