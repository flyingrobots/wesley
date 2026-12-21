//! Small public compiler tests. Oracle: RFC 0004 §1 and the v1 profile limits.
//! Expected wire names and shapes are hand-written independently of the lowerer.

#![allow(
    clippy::expect_used,
    reason = "failed compilation should show the full diagnostic"
)]

use serde_json::{Value, json};
use wesley_bin::{Problem, Site, TomlError, lower_toml_schema_sdl};
use wesley_core::lower_schema_sdl;

const VENDOR: &str = include_str!("toml_profile/vendor.graphql");

fn envelope(sdl: &str, root: &str) -> Value {
    let contract = lower_toml_schema_sdl(sdl, root).expect("valid TOML profile");
    serde_json::to_value(contract).expect("serializable semantic envelope")
}

fn site(coordinate: &str, line: u32, column: u32) -> Site {
    Site {
        coordinate: coordinate.to_owned(),
        line,
        column,
    }
}

#[test]
fn vendor_fields_and_enum_members_have_exact_wire_spellings() {
    let actual = envelope(VENDOR, "VendorManifest");
    let expected = json!({
        "root": "VendorManifest",
        "tables": {
            "VendorManifest": {
                "tree_digest": {"field":"treeDigest","required":true,"value":"sha256"},
                "http_server": {"field":"HTTPServer","required":false,"value":"string"},
                "vendor-id": {"field":"id","required":true,"value":"id"},
                "packages": {"field":"packages","required":true,"value":{"array":{"table":"Package"}}},
                "license": {"field":"license","required":true,"value":{"enum":"License"}}
            },
            "Package": {
                "published_on": {"field":"publishedOn","required":false,"value":"isoDate"},
                "path": {"field":"path","required":true,"value":"relativePosixPath"},
                "enabled": {"field":"enabled","required":false,"value":"boolean"},
                "counts": {"field":"counts","required":false,"value":{"array":"int32"}}
            }
        },
        "enums": {"License":{"Apache-2.0":"APACHE_2","PUBLIC_DOMAIN":"publicDomain"}}
    });
    assert_eq!(actual.get("model"), Some(&expected));
}

#[test]
fn source_positions_do_not_enter_the_semantic_envelope() {
    let shape = lower_schema_sdl(VENDOR).expect("ordinary schema");
    let shape = serde_json::to_value(shape).expect("serializable shape");
    let actual = envelope(VENDOR, "VendorManifest");
    assert_eq!(actual.get("profile"), Some(&json!("wesley.toml/v1")));
    assert_eq!(actual.get("shapeIr"), Some(&shape));
    assert_eq!(
        envelope(&format!("# shifted\n\n{VENDOR}"), "VendorManifest"),
        actual
    );
}

#[test]
fn object_extensions_and_shared_children_form_closed_tables() {
    let sdl = r#"
        type Root { x2FAKey: Child! other: Child }
        extend type Root { a__B: String }
        type Child { id: String @wes_toml(key: "Exact-Key") }
        type Unrelated { ignored: Float }
    "#;
    let expected = json!({
        "root":"Root",
        "tables":{
            "Root":{
                "x2_fa_key":{"field":"x2FAKey","required":true,"value":{"table":"Child"}},
                "other":{"field":"other","required":false,"value":{"table":"Child"}},
                "a__b":{"field":"a__B","required":false,"value":"string"}
            },
            "Child":{"Exact-Key":{"field":"id","required":false,"value":"string"}}
        },
        "enums":{}
    });
    assert_eq!(envelope(sdl, "Root").get("model"), Some(&expected));
}

#[test]
fn root_selection_is_case_sensitive() {
    let error = lower_toml_schema_sdl("type Root { id: ID }", "root").expect_err("missing root");
    assert_eq!(error, TomlError::MissingRoot("root".to_owned()));
}

#[test]
fn identical_overrides_identify_both_declarations() {
    let sdl = r#"type Root {
  one: String @wes_toml(key: "wire")
  two: String @wes_toml(key: "wire")
}"#;
    let error = lower_toml_schema_sdl(sdl, "Root").expect_err("duplicate wire key");
    assert_eq!(
        error,
        TomlError::Collision {
            wire: "wire".to_owned(),
            first: site("Root.one", 2, 3),
            second: site("Root.two", 3, 3),
        }
    );
}

#[test]
fn explicit_keys_can_collide_with_derived_keys_across_extensions() {
    let sdl = r#"type Root { treeDigest: String }
extend type Root {
  other: String @wes_toml(key: "tree_digest")
}"#;
    let error = lower_toml_schema_sdl(sdl, "Root").expect_err("derived wire key");
    assert_eq!(
        error,
        TomlError::Collision {
            wire: "tree_digest".to_owned(),
            first: site("Root.treeDigest", 1, 13),
            second: site("Root.other", 3, 3),
        }
    );
}

#[test]
fn enum_values_are_unique_after_overrides() {
    let sdl = r#"type Root { license: License }
enum License {
  MIT
  OTHER @wes_toml(value: "MIT")
}"#;
    let error = lower_toml_schema_sdl(sdl, "Root").expect_err("duplicate enum spelling");
    assert_eq!(
        error,
        TomlError::Collision {
            wire: "MIT".to_owned(),
            first: site("License.MIT", 3, 3),
            second: site("License.OTHER", 4, 3),
        }
    );
}

// Each fixture runs independently so an early refusal cannot hide a later case.
macro_rules! rejects {
    ($name:ident, $sdl:expr, $coordinate:literal, $line:literal, $column:literal, $problem:ident) => {
        #[test]
        fn $name() {
            let error = lower_toml_schema_sdl($sdl, "Root").expect_err($sdl);
            assert_eq!(
                error,
                TomlError::Rejected {
                    site: site($coordinate, $line, $column),
                    problem: Problem::$problem,
                },
                "{}",
                $sdl
            );
        }
    };
}

rejects!(
    self_reference_is_recursive,
    "type Root { x: Root }",
    "Root.x",
    1,
    13,
    Cycle
);
rejects!(
    a_list_can_close_a_cycle,
    "type Root { x: Child }\ntype Child { back: [Root!]! }",
    "Child.back",
    2,
    14,
    Cycle
);
rejects!(
    a_duplicate_root_is_ambiguous,
    "type Root { a: Int }\ntype Root { b: Int }",
    "Root",
    2,
    6,
    AmbiguousRoot
);
rejects!(
    an_enum_is_not_a_table_root,
    "enum Root { MIT }",
    "Root",
    1,
    6,
    RootKind
);
rejects!(
    fields_cannot_have_arguments,
    "type Root { x(i: Int): String }",
    "Root.x",
    1,
    13,
    Arguments
);
rejects!(
    even_null_defaults_are_unsupported,
    "input Root { x: String = null }",
    "Root.x",
    1,
    14,
    Default
);
rejects!(
    nullable_elements_are_rejected,
    "type Root { x: [String]! }",
    "Root.x",
    1,
    13,
    NullableElement
);
rejects!(
    nested_lists_are_rejected,
    "type Root { x: [[Int!]!]! }",
    "Root.x",
    1,
    13,
    NestedList
);
rejects!(
    floats_are_unsupported,
    "type Root { x: Float }",
    "Root.x",
    1,
    13,
    UnsupportedType
);
rejects!(
    custom_scalars_need_a_mapping,
    "type Root { x: Secret } scalar Secret",
    "Root.x",
    1,
    13,
    UnsupportedType
);
rejects!(
    unions_are_unsupported,
    "type Root { x: U } union U = T type T { id: ID }",
    "Root.x",
    1,
    13,
    UnsupportedType
);
rejects!(
    interfaces_are_unsupported,
    "type Root { x: I } interface I { id: ID }",
    "Root.x",
    1,
    13,
    UnsupportedType
);

macro_rules! invalid_key {
    ($name:ident, $usage:literal) => {
        rejects!(
            $name,
            concat!("type Root { x: String ", $usage, " }"),
            "Root.x",
            1,
            13,
            InvalidOverride
        );
    };
}

invalid_key!(a_bare_name_is_not_a_string, "@wes_toml(key: wire)");
invalid_key!(
    duplicate_arguments_cannot_be_overwritten,
    r#"@wes_toml(key: "a", key: "b")"#
);
invalid_key!(a_key_is_required, "@wes_toml");
invalid_key!(null_is_not_a_key, "@wes_toml(key: null)");
invalid_key!(empty_keys_are_refused, r#"@wes_toml(key: "")"#);
invalid_key!(dotted_keys_are_refused, r#"@wes_toml(key: "a.b")"#);
invalid_key!(fields_cannot_set_enum_values, r#"@wes_toml(value: "x")"#);
invalid_key!(
    extra_arguments_are_refused,
    r#"@wes_toml(key: "x", other: "y")"#
);
invalid_key!(
    repeated_applications_are_refused,
    r#"@wes_toml(key: "x") @wes_toml(key: "y")"#
);

rejects!(
    a_bare_enum_override_is_not_a_string,
    "type Root { x: E }\nenum E { A @wes_toml(value: MIT) }",
    "E.A",
    2,
    10,
    InvalidOverride
);
rejects!(
    type_level_overrides_are_refused,
    r#"type Root @wes_toml(key: "x") { x: Int }"#,
    "Root",
    1,
    6,
    InvalidOverride
);
rejects!(
    the_directive_definition_must_match_the_profile,
    "directive @wes_toml(key: Int) on FIELD_DEFINITION\ntype Root { x: Int }",
    "@wes_toml",
    1,
    12,
    InvalidDefinition
);

#[test]
fn table_depth_is_bounded_even_without_a_cycle() {
    let mut sdl = String::from("type Root { child: T1 }\n");
    for level in 1..=31 {
        sdl.push_str(&format!("type T{level} {{ child: T{} }}\n", level + 1));
    }
    sdl.push_str("type T32 { id: ID }");
    let error = lower_toml_schema_sdl(&sdl, "Root").expect_err("33 tables on one path");
    assert_eq!(
        error,
        TomlError::Rejected {
            site: site("T31.child", 32, 12),
            problem: Problem::Depth,
        }
    );
}

#[test]
fn repeated_table_references_count_toward_the_expansion_limit() {
    let mut sdl = String::from("type Root { a: T1 b: T1 }\n");
    for level in 1..=12 {
        let next = level + 1;
        sdl.push_str(&format!("type T{level} {{ a: T{next} b: T{next} }}\n"));
    }
    sdl.push_str("type T13 { id: ID }");
    let error = lower_toml_schema_sdl(&sdl, "Root").expect_err("more than 4096 expanded fields");
    assert!(
        matches!(error, TomlError::Rejected { problem: Problem::Expansion, ref site }
        if !site.coordinate.is_empty() && site.line > 0 && site.column > 0),
        "{error:?}"
    );
}

rejects!(
    extensions_cannot_stand_in_for_missing_field_types,
    "type Root { x: Child } extend type Child { x: String }",
    "Root.x",
    1,
    13,
    UnsupportedType
);
rejects!(
    builtin_scalars_cannot_be_shadowed_by_tables,
    "type Root { x: Float } type Float { x: String }",
    "Root.x",
    1,
    13,
    UnsupportedType
);
rejects!(
    an_undefined_field_type_names_the_reference_site,
    "type Root { x: Unknown }",
    "Root.x",
    1,
    13,
    UnsupportedType
);

// The structural directive checker uses GraphQL argument coordinates. A
// same-named field is a distinct site even when both names occur on one line.
fn invalid_argument(sdl: &str, expected: Site) {
    let error = lower_toml_schema_sdl(sdl, "Root").expect_err(sdl);
    assert_eq!(
        error,
        TomlError::Rejected {
            site: expected,
            problem: Problem::InvalidOverride,
        },
        "{sdl}"
    );
}

#[test]
#[ignore = "WT01 (#1185) argument coordinates pending repair"]
fn an_argument_diagnostic_cannot_identify_a_sibling_field() {
    invalid_argument(
        r#"type Root { x: Int f(x: String @wes_toml(key: "bad")): String }"#,
        site("Root.f(x:)", 1, 22),
    );
}

#[test]
#[ignore = "WT01 (#1185) argument coordinates pending repair"]
fn a_directive_argument_identifies_its_directive() {
    invalid_argument(
        r#"directive @d(x: String @wes_toml(key: "bad")) on FIELD_DEFINITION
type Root { x: Int }"#,
        site("@d(x:)", 1, 14),
    );
}

#[test]
#[ignore = "WT01 (#1185) argument coordinates pending repair"]
fn an_interface_extension_argument_identifies_its_field() {
    invalid_argument(
        r#"type Root { x: Int }
interface I { x: Int }
extend interface I { search(from: Int, x: Int @wes_toml(value: "bad")): Int }"#,
        site("I.search(x:)", 3, 40),
    );
}
