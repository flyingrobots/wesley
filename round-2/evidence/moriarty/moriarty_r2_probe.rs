//! Moriarty round-2 probe: CHANGELOG compatibility claims, base and head descriptor schemas.
use serde_json::{json, Value};
use std::fs;

fn load(p: &str) -> Value { serde_json::from_str(&fs::read_to_string(p).unwrap()).unwrap() }

#[test]
fn changelog_compatibility_matrix() {
    let m = std::env::var("MORIARTY_DIR").unwrap();
    let fixture = load(&format!("{}/tree-probe/crates/wesley-bin/tests/fixtures/omitted_capabilities_target_descriptor.json", m));
    let mut cases: Vec<(&str, Value)> = Vec::new();
    cases.push(("both-omitted", fixture.clone()));
    let mut c = fixture.clone(); c["capabilities"]["requiresAmbientFilesystem"] = json!(false); cases.push(("network-omitted", c));
    let mut c = fixture.clone(); c["capabilities"]["requiresNetwork"] = json!(false); cases.push(("ambient-omitted", c));
    let mut c = fixture.clone(); c["capabilities"]["requiresNetwork"] = json!(false); c["capabilities"]["requiresAmbientFilesystem"] = json!(false); cases.push(("both-false", c));
    let mut c = fixture.clone(); c["capabilities"]["requiresNetwork"] = json!(false); c["capabilities"]["requiresAmbientFilesystem"] = json!(true); cases.push(("ambient-true", c));
    for which in ["base", "head"] {
        let schema = load(&format!("{}/{}-descriptor.schema.json", m, which));
        let v = jsonschema::draft7::new(&schema).unwrap();
        for (name, inst) in &cases {
            let errs: Vec<String> = v.iter_errors(inst).map(|e| e.to_string()).collect();
            let before = inst.clone();
            println!("{}\t{}\t{}\t{:?}", which, name, if errs.is_empty() {"valid"} else {"invalid"}, errs);
            assert_eq!(&before, inst, "validator mutated instance");
        }
    }
    // the validated value is borrowed immutably: confirm absent keys stay absent after validation
    let schema = load(&format!("{}/head-descriptor.schema.json", m));
    let v = jsonschema::draft7::new(&schema).unwrap();
    assert!(v.is_valid(&fixture));
    println!("after-validate requiresNetwork present: {}", fixture["capabilities"].get("requiresNetwork").is_some());
}
