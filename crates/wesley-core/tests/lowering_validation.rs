//! Exercise SDL lowering and diagnostics against the checked-in parser fixtures.

use std::fs;
use std::path::{Path, PathBuf};
use wesley_core::{
    ApolloLoweringAdapter, LoweringPort, TypeDefinition, TypeKind, WesleyError,
    compute_registry_hash, lower_schema_sdl, normalize_schema_sdl,
};

fn get_parser_diagnostic_fixture_path(name: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("../../test/fixtures/parser-diagnostics");
    path.push(name);
    path
}

fn create_adapter() -> ApolloLoweringAdapter {
    ApolloLoweringAdapter::new(3)
}

async fn validate_schema(sdl_path: &Path) {
    let name = sdl_path.file_stem().unwrap().to_str().unwrap();
    let sdl = fs::read_to_string(sdl_path).expect("Failed to read SDL fixture");

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(&sdl)
        .await
        .expect("Failed to lower SDL to L1 IR");

    let actual_hash = compute_registry_hash(&ir).expect("Failed to compute IR hash");
    // Class 5 (change detection): the reviewed registry hash and IR describe this fixture.
    let hash_path = sdl_path.with_extension("l1.hash");
    let expected_hash = fs::read_to_string(&hash_path)
        .unwrap_or_else(|error| panic!("read reviewed hash {}: {error}", hash_path.display()));
    assert_eq!(actual_hash, expected_hash.trim(), "{name} registry hash");

    let json_path = sdl_path.with_extension("l1.json");
    let json = fs::read_to_string(&json_path)
        .unwrap_or_else(|error| panic!("read reviewed IR {}: {error}", json_path.display()));
    let expected_ir: serde_json::Value = serde_json::from_str(&json).expect("reviewed IR is JSON");
    let mut parity_ir = ir;
    parity_ir.metadata = None;
    let actual_ir = serde_json::to_value(parity_ir).expect("lowered IR serializes");
    assert_eq!(actual_ir, expected_ir, "{name} lowered IR");
}

#[tokio::test]
async fn every_parity_schema_matches_its_reviewed_hash_and_ir() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/ir-parity");
    let mut schemas = fs::read_dir(directory)
        .expect("read parity fixture directory")
        .map(|entry| entry.expect("read fixture entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "graphql")
        })
        .collect::<Vec<_>>();
    schemas.sort();
    assert!(!schemas.is_empty(), "no parity schemas were discovered");
    for path in &schemas {
        validate_schema(path).await;
    }
    eprintln!(
        "checked {} SDL, hash and JSON fixture triples",
        schemas.len()
    );
}

#[tokio::test]
async fn parse_errors_expose_stable_diagnostics_with_spans() {
    let sdl = fs::read_to_string(get_parser_diagnostic_fixture_path(
        "parser-syntax-error.graphql",
    ))
    .expect("Failed to read parser diagnostic fixture");

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(&sdl)
        .await
        .expect_err("invalid SDL syntax should fail lowering");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_PARSE_ERROR");
    assert_eq!(diagnostic.severity, "ERROR");
    assert!(diagnostic.message.contains("expected"));
    assert_eq!(diagnostic.line, Some(3));
    assert_eq!(diagnostic.column, Some(1));
}

#[tokio::test]
async fn diagnostic_fixture_rejects_mixed_type_kind_consolidation() {
    let sdl = fs::read_to_string(get_parser_diagnostic_fixture_path(
        "mixed-type-kind.graphql",
    ))
    .expect("Failed to read parser diagnostic fixture");

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(&sdl)
        .await
        .expect_err("mixed type kinds should fail lowering");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert!(diagnostic.message.contains("Thing"));
    assert!(diagnostic.message.contains("Object"));
    assert!(diagnostic.message.contains("Enum"));
}

#[test]
fn normalize_sdl_preserves_enum_literals_without_rewriting_strings() {
    let sdl = r#"
        directive @defaultMode(mode: Mode!, label: String!) on FIELD_DEFINITION

        enum Mode {
          ACTIVE
          DRAFT
        }

        input ContractFilter {
          label: String = "ACTIVE"
          mode: Mode = ACTIVE
          modes: [Mode!] = [ACTIVE, DRAFT]
        }

        type Query {
          contract(label: String = "DRAFT", mode: Mode = DRAFT): Contract
            @defaultMode(label: "ACTIVE", mode: ACTIVE)
        }

        type Contract {
          id: ID!
        }
    "#;

    let normalized = normalize_schema_sdl(sdl).expect("schema should normalize");

    assert!(normalized.contains("  label: String = \"ACTIVE\""));
    assert!(normalized.contains("  mode: Mode = ACTIVE"));
    assert!(normalized.contains("  modes: [Mode!] = [ACTIVE, DRAFT]"));
    assert!(
        normalized.contains(
            "  contract(label: String = \"DRAFT\", mode: Mode = DRAFT): Contract @defaultMode(label: \"ACTIVE\", mode: ACTIVE)"
        ),
        "{normalized}"
    );
}

#[tokio::test]
async fn preserves_repeated_custom_directives_as_ordered_values() {
    let sdl = r#"
        directive @tag(name: String!) repeatable on FIELD_DEFINITION

        type Thing {
          name: String @tag(name: "alpha") @tag(name: "beta")
        }
    "#;

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(sdl)
        .await
        .expect("repeatable custom directives should lower");
    let thing = find_type(&ir.types, "Thing");
    let name = thing
        .fields
        .iter()
        .find(|field| field.name == "name")
        .expect("missing name field");
    let tag_values = name.directives["tag"]
        .as_array()
        .expect("repeated custom directive should be preserved as an array");

    assert_eq!(tag_values.len(), 2);
    assert_eq!(
        tag_values[0]["name"],
        serde_json::Value::String("alpha".into())
    );
    assert_eq!(
        tag_values[1]["name"],
        serde_json::Value::String("beta".into())
    );
}

#[tokio::test]
async fn rejects_duplicate_non_repeatable_custom_directives_on_same_location() {
    let sdl = r#"
        directive @tag(name: String!) on FIELD_DEFINITION

        type Thing {
          name: String @tag(name: "alpha") @tag(name: "beta")
        }
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("non-repeatable custom directive duplicates should fail");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert_eq!(
        diagnostic.message,
        "Duplicate non-repeatable directive '@tag'"
    );
}

#[tokio::test]
async fn rejects_duplicate_non_repeatable_custom_directives_across_base_and_extension() {
    let sdl = r#"
        directive @tag(name: String!) on OBJECT

        type Thing @tag(name: "base") {
          id: ID!
        }

        extend type Thing @tag(name: "extension")
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("base and extension non-repeatable custom directives should collide");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert_eq!(
        diagnostic.message,
        "Duplicate non-repeatable directive '@tag'"
    );
}

#[tokio::test]
async fn rejects_duplicate_non_repeatable_custom_directives_across_extensions() {
    let sdl = r#"
        directive @tag(name: String!) on OBJECT

        type Thing {
          id: ID!
        }

        extend type Thing @tag(name: "first")
        extend type Thing @tag(name: "second")
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("extension non-repeatable custom directives should collide");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert_eq!(
        diagnostic.message,
        "Duplicate non-repeatable directive '@tag'"
    );
}

#[tokio::test]
async fn preserves_repeatable_custom_directives_across_extensions() {
    let sdl = r#"
        directive @tag(name: String!) repeatable on OBJECT

        type Thing @tag(name: "base") {
          id: ID!
        }

        extend type Thing @tag(name: "first")
        extend type Thing @tag(name: "second")
    "#;

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(sdl)
        .await
        .expect("repeatable custom directives should accumulate across extensions");
    let thing = find_type(&ir.types, "Thing");
    let tag_values = thing.directives["tag"]
        .as_array()
        .expect("repeatable type directives should be preserved as an array");

    assert_eq!(tag_values.len(), 3);
    assert_eq!(
        tag_values[0]["name"],
        serde_json::Value::String("base".into())
    );
    assert_eq!(
        tag_values[1]["name"],
        serde_json::Value::String("first".into())
    );
    assert_eq!(
        tag_values[2]["name"],
        serde_json::Value::String("second".into())
    );
}

#[tokio::test]
async fn rejects_duplicate_undefined_custom_directives() {
    let sdl = r#"
        type Thing {
          name: String @externalTag(name: "alpha") @externalTag(name: "beta")
        }
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("undefined custom directive duplicates should not become arrays");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert_eq!(
        diagnostic.message,
        "Duplicate non-repeatable directive '@externalTag'"
    );
}

#[tokio::test]
async fn lowers_graphql_type_families_into_l1_ir() {
    let sdl = r#"
        scalar DateTime @specifiedBy(url: "https://example.com/datetime")

        interface Node {
          id: ID!
        }

        interface Timestamped implements Node {
          id: ID!
          updatedAt: DateTime
        }

        type Team implements Node {
          id: ID!
        }

        type Organization implements Node {
          id: ID!
        }

        type User implements Node & Timestamped {
          id: ID!
          updatedAt: DateTime
          name: String
        }

        union SearchResult = User | Team
        extend union SearchResult = Organization

        enum Role {
          ADMIN
          MEMBER
        }
        extend enum Role {
          VIEWER
        }

        input UserFilter {
          role: Role
          ids: [ID!]!
        }
        extend input UserFilter {
          active: Boolean @wes_default(value: "true")
        }
    "#;

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(sdl)
        .await
        .expect("Failed to lower SDL to L1 IR");

    let date_time = find_type(&ir.types, "DateTime");
    assert_eq!(date_time.kind, TypeKind::Scalar);
    assert_eq!(
        date_time.directives["specifiedBy"]["url"],
        serde_json::Value::String("https://example.com/datetime".to_string())
    );

    let timestamped = find_type(&ir.types, "Timestamped");
    assert_eq!(timestamped.kind, TypeKind::Interface);
    assert_eq!(timestamped.implements, vec!["Node"]);
    assert_eq!(
        timestamped
            .fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        vec!["id", "updatedAt"]
    );

    let user = find_type(&ir.types, "User");
    assert_eq!(user.kind, TypeKind::Object);
    assert_eq!(user.implements, vec!["Node", "Timestamped"]);

    let search_result = find_type(&ir.types, "SearchResult");
    assert_eq!(search_result.kind, TypeKind::Union);
    assert_eq!(
        search_result.union_members,
        vec!["User", "Team", "Organization"]
    );

    let role = find_type(&ir.types, "Role");
    assert_eq!(role.kind, TypeKind::Enum);
    assert_eq!(role.enum_values, vec!["ADMIN", "MEMBER", "VIEWER"]);

    let user_filter = find_type(&ir.types, "UserFilter");
    assert_eq!(user_filter.kind, TypeKind::InputObject);
    let ids_field = user_filter
        .fields
        .iter()
        .find(|field| field.name == "ids")
        .expect("missing ids input field");
    assert_eq!(ids_field.r#type.base, "ID");
    assert!(!ids_field.r#type.nullable);
    assert!(ids_field.r#type.is_list);
    assert_eq!(ids_field.r#type.list_item_nullable, Some(false));
}

#[tokio::test]
async fn preserves_nested_list_type_references() {
    let sdl = r#"
        type Matrix {
          values: [[Int!]!]!
          maybeValues: [[String]]
        }
    "#;

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(sdl)
        .await
        .expect("Failed to lower SDL to L1 IR");
    let matrix = find_type(&ir.types, "Matrix");
    let values = matrix
        .fields
        .iter()
        .find(|field| field.name == "values")
        .expect("missing values field");
    let maybe_values = matrix
        .fields
        .iter()
        .find(|field| field.name == "maybeValues")
        .expect("missing maybeValues field");

    assert_eq!(values.r#type.base, "Int");
    assert!(!values.r#type.nullable);
    assert!(values.r#type.is_list);
    assert_eq!(values.r#type.list_item_nullable, Some(false));
    assert_eq!(
        values
            .r#type
            .list_wrappers
            .iter()
            .map(|wrapper| wrapper.nullable)
            .collect::<Vec<_>>(),
        vec![false, false]
    );
    assert_eq!(values.r#type.leaf_nullable, Some(false));

    assert_eq!(maybe_values.r#type.base, "String");
    assert!(maybe_values.r#type.nullable);
    assert!(maybe_values.r#type.is_list);
    assert_eq!(maybe_values.r#type.list_item_nullable, Some(true));
    assert_eq!(
        maybe_values
            .r#type
            .list_wrappers
            .iter()
            .map(|wrapper| wrapper.nullable)
            .collect::<Vec<_>>(),
        vec![true, true]
    );
    assert_eq!(maybe_values.r#type.leaf_nullable, Some(true));
}

#[tokio::test]
async fn rejects_mixed_type_kind_consolidation() {
    let sdl = r#"
        type Thing {
          id: ID
        }

        extend input Thing {
          label: String
        }
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("mixed type kind should fail lowering");
    let message = err.to_string();

    assert!(
        message.contains("Thing") && message.contains("Object") && message.contains("InputObject"),
        "unexpected error: {message}"
    );
}

#[tokio::test]
async fn rejects_duplicate_plain_type_definitions() {
    let sdl = r#"
        directive @a on OBJECT
        directive @b on OBJECT

        type Jobs @a
        type Jobs @b
    "#;

    let adapter = create_adapter();
    let err = adapter
        .lower_sdl(sdl)
        .await
        .expect_err("duplicate plain type definitions should fail lowering");
    let diagnostic = err.diagnostic();

    assert_eq!(diagnostic.code, "WESLEY_LOWERING_ERROR");
    assert!(
        diagnostic.message.contains("Jobs"),
        "expected error naming 'Jobs', got: {}",
        diagnostic.message
    );
}

#[tokio::test]
async fn allows_extending_an_existing_type_definition() {
    let sdl = r#"
        directive @a on OBJECT
        directive @b on OBJECT

        type Jobs @a
        extend type Jobs @b
    "#;

    let adapter = create_adapter();
    let ir = adapter
        .lower_sdl(sdl)
        .await
        .expect("extend type should merge onto the existing type definition");
    let jobs = find_type(&ir.types, "Jobs");

    assert_eq!(jobs.directives.get("a"), Some(&serde_json::json!(true)));
    assert_eq!(jobs.directives.get("b"), Some(&serde_json::json!(true)));
}

fn assert_duplicate_field_error(sdl: &str, expected_type: &str, expected_field: &str) {
    let result = lower_schema_sdl(sdl);
    match result {
        Err(WesleyError::LoweringError { area, message }) => {
            assert_eq!(area, "field", "unexpected lowering error area: {message}");
            assert!(
                message.contains(expected_type),
                "expected error naming type '{expected_type}', got: {message}"
            );
            assert!(
                message.contains(expected_field),
                "expected error naming field '{expected_field}', got: {message}"
            );
        }
        other => panic!(
            "expected duplicate field LoweringError for {expected_type}.{expected_field}, got: {other:?}"
        ),
    }
}

#[test]
fn rejects_duplicate_field_across_object_definition_and_extension() {
    let sdl = r#"
        type User {
          id: ID!
        }

        extend type User {
          id: String!
        }
    "#;
    assert_duplicate_field_error(sdl, "User", "id");
}

#[test]
fn rejects_duplicate_field_within_object_definition() {
    let sdl = r#"
        type User {
          id: ID!
          id: String!
        }
    "#;
    assert_duplicate_field_error(sdl, "User", "id");
}

#[test]
fn rejects_duplicate_field_across_two_object_extensions() {
    let sdl = r#"
        extend type User {
          id: ID!
        }

        extend type User {
          id: String!
        }
    "#;
    assert_duplicate_field_error(sdl, "User", "id");
}

#[test]
fn rejects_duplicate_field_across_interface_definition_and_extension() {
    let sdl = r#"
        interface Node {
          id: ID!
        }

        extend interface Node {
          id: String!
        }
    "#;
    assert_duplicate_field_error(sdl, "Node", "id");
}

#[test]
fn rejects_duplicate_field_across_two_interface_extensions() {
    let sdl = r#"
        extend interface Node {
          id: ID!
        }

        extend interface Node {
          id: String!
        }
    "#;
    assert_duplicate_field_error(sdl, "Node", "id");
}

#[test]
fn rejects_duplicate_field_across_input_definition_and_extension() {
    let sdl = r#"
        input UserInput {
          email: String!
        }

        extend input UserInput {
          email: Int!
        }
    "#;
    assert_duplicate_field_error(sdl, "UserInput", "email");
}

#[test]
fn rejects_duplicate_field_across_two_input_extensions() {
    let sdl = r#"
        extend input UserInput {
          email: String!
        }

        extend input UserInput {
          email: Int!
        }
    "#;
    assert_duplicate_field_error(sdl, "UserInput", "email");
}

#[test]
fn valid_extension_with_distinct_fields_preserves_ir_and_hash() {
    let base_sdl = r#"
        type User {
          id: ID!
          name: String!
        }
    "#;
    let extended_sdl = r#"
        type User {
          id: ID!
        }

        extend type User {
          name: String!
        }
    "#;

    let base_ir = lower_schema_sdl(base_sdl).expect("base schema should lower");
    let extended_ir = lower_schema_sdl(extended_sdl).expect("extended schema should lower");

    assert_eq!(extended_ir, base_ir);
    assert_eq!(
        compute_registry_hash(&extended_ir).expect("extended hash"),
        compute_registry_hash(&base_ir).expect("base hash")
    );
}

fn find_type<'a>(types: &'a [TypeDefinition], name: &str) -> &'a TypeDefinition {
    types
        .iter()
        .find(|type_def| type_def.name == name)
        .unwrap_or_else(|| panic!("missing type {name}"))
}
