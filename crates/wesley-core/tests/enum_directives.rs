//! Enum-value directive uses as seen by a target consuming lowered JSON.

use serde_json::{Value, json};
use wesley_core::{WesleyIR, compute_registry_hash, lower_schema_sdl, normalize_schema_sdl};

const SDL: &str = r#"
directive @table(text: String!) repeatable on ENUM_VALUE
directive @marker on ENUM_VALUE
enum Delivery { POST @table(text: "by-mail") PICKUP }
extend enum Delivery { BIKE @table(text: "bike") @marker @table(text: "cycle") }
"#;

#[test]
fn lower_preserves_each_members_opaque_applications() {
    let ir = lower_schema_sdl(SDL).expect("valid enum definition and extension");
    let document = serde_json::to_value(&ir).expect("IR serializes");
    assert_eq!(
        document.pointer("/enumValueDirectives/Delivery"),
        Some(&json!({
            "POST": [{"name":"table","arguments":{"text":"by-mail"}}],
            "BIKE": [
                {"name":"table","arguments":{"text":"bike"}},
                {"name":"marker","arguments":{}},
                {"name":"table","arguments":{"text":"cycle"}}
            ]
        })),
        "only annotated members carry directives, with repeated applications in SDL order"
    );
    assert_eq!(
        document.pointer("/types/0/enumValues"),
        Some(&json!(["POST", "PICKUP", "BIKE"]))
    );
    assert_eq!(document.get("version"), Some(&json!("1.2.0")));
    let schema: Value = serde_json::from_str(include_str!("../../../schemas/ir.schema.json"))
        .expect("IR schema parses");
    jsonschema::validate(&schema, &document)
        .expect("the emitted IR satisfies the published schema");
    let decoded: WesleyIR = serde_json::from_value(document).expect("Rust target reads the IR");
    decoded
        .ensure_supported_version()
        .expect("target admits the emitted version");
    assert_eq!(decoded, ir);
}

#[test]
fn a_changed_enum_value_argument_changes_the_registry_hash() {
    let hash = |sdl: &str| {
        compute_registry_hash(&lower_schema_sdl(sdl).expect("enum fixture lowers"))
            .expect("IR hashes")
    };
    assert_ne!(hash(SDL), hash(&SDL.replace("by-mail", "post")));
}

#[test]
fn an_unannotated_enum_hashes_as_before_once_its_operation_roots_are_set_aside() {
    let ir = lower_schema_sdl("enum Delivery { POST PICKUP }").expect("enum fixture lowers");
    ir.ensure_supported_version()
        .expect("target admits the lowered schema");
    // Output of wesley schema hash on this SDL before IR 1.2.0.
    let original = "eccea35db47378bd366eee0e4cf5ed019b27dd60a09a9f4b982e1f3bf51074f4";
    // IR 1.2.0 binds the (empty) operation roots into the whole-schema hash.
    assert_ne!(compute_registry_hash(&ir).expect("IR hashes"), original);
    // The enum itself still contributes nothing new: as a 1.0.0 document
    // without roots, the same lowering gives the original hash.
    let mut legacy = ir;
    legacy.version = "1.0.0".to_owned();
    legacy.operation_roots = None;
    assert_eq!(
        compute_registry_hash(&legacy).expect("legacy IR hashes"),
        original
    );
}

#[test]
fn normalization_renders_the_directives_of_the_correct_enum_value() {
    let normalized = normalize_schema_sdl(SDL).expect("enum fixture normalizes");
    assert_eq!(
        normalized,
        "directive @marker on ENUM_VALUE\n\ndirective @table(text: String!) repeatable on ENUM_VALUE\n\nenum Delivery {\n  BIKE @table(text: \"bike\") @marker @table(text: \"cycle\")\n  PICKUP\n  POST @table(text: \"by-mail\")\n}"
    );
}

#[test]
fn diff_reports_an_enum_member_whose_directive_changed() {
    let delta = wesley_core::diff_schema_sdl(SDL, &SDL.replace("by-mail", "post"))
        .expect("both inputs lower");
    let changed = delta
        .modified_types
        .iter()
        .flat_map(|ty| &ty.enum_value_changes)
        .map(|entry| entry.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(changed, ["POST"], "only the annotated enum member changed");
}

#[test]
fn legacy_type_extensions_remain_opaque_when_the_root_adds_a_new_field() {
    // Version 1.0 declared TypeDefinition open to unknown extension keys.
    let legacy = json!({
        "version": "1.0.0",
        "types": [{
            "name": "Mode", "kind":"ENUM", "directives":{}, "enumValues":["FOO"],
            "enumValueDirectives": "arbitrary legacy extension payload"
        }]
    });
    let schema: Value = serde_json::from_str(include_str!("../../../schemas/ir.schema.json"))
        .expect("IR schema parses");
    jsonschema::validate(&schema, &legacy).expect("the v1.0 reader schema was open");
    let ir: WesleyIR = serde_json::from_value(legacy).expect("old extensions are ignored");
    // Lowering writes IR 1.2.0 with operation roots; a 1.0.0 document keeps its
    // version and carries no roots, and every other member must agree.
    let mut expected = lower_schema_sdl("enum Mode { FOO }").expect("enum lowers");
    expected.version = "1.0.0".to_owned();
    expected.operation_roots = None;
    assert_eq!(ir, expected);
}

fn reordered_applications() -> String {
    SDL.replace(
        r#"@marker @table(text: "cycle")"#,
        r#"@table(text: "cycle") @marker"#,
    )
}

#[test]
fn moving_a_directive_across_a_repeat_changes_the_hash() {
    let before = lower_schema_sdl(SDL).expect("interleaved applications lower");
    let after = lower_schema_sdl(&reordered_applications()).expect("grouped applications lower");
    assert_ne!(
        compute_registry_hash(&before).expect("interleaved IR hashes"),
        compute_registry_hash(&after).expect("grouped IR hashes"),
        "the sequence of directive applications is part of the IR"
    );
}

#[test]
fn moving_a_directive_across_a_repeat_is_a_member_change() {
    let delta = wesley_core::diff_schema_sdl(SDL, &reordered_applications())
        .expect("both orders are valid GraphQL");
    let changed = delta
        .modified_types
        .iter()
        .flat_map(|ty| &ty.enum_value_changes)
        .map(|entry| entry.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(changed, ["BIKE"]);
}
