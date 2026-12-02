use indexmap::IndexMap;
use wesley_core::{
    OperationDirectiveArgs, OperationType, WesleyError, extract_operation_directive_args,
    list_schema_operations_sdl, resolve_operation_selections,
    resolve_operation_selections_with_schema,
};

#[test]
fn resolves_nested_response_path_selections() {
    let selections = resolve_operation_selections(
        r#"
        mutation AdmitChange {
          admitChange(input: { id: "change-1" }) {
            receipt {
              id
              status
            }
          }
          viewer {
            id
          }
        }
        "#,
    )
    .expect("operation selections should resolve");

    assert_eq!(
        selections,
        vec![
            "admitChange".to_string(),
            "admitChange.receipt".to_string(),
            "admitChange.receipt.id".to_string(),
            "admitChange.receipt.status".to_string(),
            "viewer".to_string(),
            "viewer.id".to_string(),
        ]
    );
}

#[test]
fn expands_fragments_and_inline_fragments() {
    let selections = resolve_operation_selections(
        r#"
        query NodeView {
          node(id: "n1") {
            ...NodeFields
            ... on Issue {
              title
            }
          }
        }

        fragment NodeFields on Node {
          id
        }
        "#,
    )
    .expect("operation selections should resolve");

    assert_eq!(
        selections,
        vec![
            "node".to_string(),
            "node.id".to_string(),
            "node.title".to_string(),
        ]
    );
}

#[test]
fn records_schema_field_names_instead_of_aliases() {
    let selections = resolve_operation_selections(
        r#"
        query AliasedView {
          renamedViewer: viewer {
            profileId: id
          }
        }
        "#,
    )
    .expect("operation selections should resolve");

    assert_eq!(
        selections,
        vec!["viewer".to_string(), "viewer.id".to_string()]
    );
}

#[test]
fn resolves_schema_coordinate_selections() {
    let schema = r#"
        type Query {
          viewer: Viewer!
        }

        type Viewer {
          id: ID!
          receipt: Receipt!
        }

        type Receipt {
          status: String!
        }
    "#;
    let operation = r#"
        query SchemaAware {
          viewer {
            id
            receipt {
              status
            }
          }
        }
    "#;

    let selections = resolve_operation_selections_with_schema(schema, operation)
        .expect("schema-aware operation selections should resolve");

    assert_eq!(
        selections,
        vec![
            "Query.viewer".to_string(),
            "Viewer.id".to_string(),
            "Viewer.receipt".to_string(),
            "Receipt.status".to_string(),
        ]
    );
}

#[test]
fn uses_schema_declared_root_operation_types() {
    let schema = r#"
        schema {
          query: RootQuery
        }

        type RootQuery {
          viewer: Viewer!
        }

        type Viewer {
          id: ID!
        }
    "#;
    let operation = r#"
        query Rooted {
          viewer {
            id
          }
        }
    "#;

    let selections = resolve_operation_selections_with_schema(schema, operation)
        .expect("schema-aware operation selections should resolve");

    assert_eq!(
        selections,
        vec!["RootQuery.viewer".to_string(), "Viewer.id".to_string()]
    );
}

#[test]
fn lists_schema_operations_with_arguments_results_and_directives() {
    let operations = list_schema_operations_sdl(
        r#"
        schema {
          query: RootQuery
          mutation: RootMutation
        }

        type RootMutation {
          makeThing(
            input: MakeThingInput!
            dryRun: Boolean = false @argPolicy(scope: PUBLIC)
          ): MakeThingResult!
            @wes_op(name: "makeThing")
            @tag
        }

        type RootQuery {
          thing(id: ID!): Thing
        }

        input MakeThingInput {
          name: String!
        }

        type MakeThingResult {
          thing: Thing!
        }

        type Thing {
          id: ID!
        }
        "#,
    )
    .expect("schema operations should resolve");

    assert_eq!(operations.len(), 2);

    let make_thing = operations
        .iter()
        .find(|operation| operation.field_name == "makeThing")
        .expect("mutation operation should exist");
    assert_eq!(make_thing.operation_type, OperationType::Mutation);
    assert_eq!(make_thing.root_type_name, "RootMutation");
    assert_eq!(make_thing.result_type.base, "MakeThingResult");
    assert!(!make_thing.result_type.nullable);
    assert_eq!(make_thing.arguments.len(), 2);
    assert_eq!(make_thing.arguments[0].name, "input");
    assert_eq!(make_thing.arguments[0].r#type.base, "MakeThingInput");
    assert!(!make_thing.arguments[0].r#type.nullable);
    assert_eq!(make_thing.arguments[1].name, "dryRun");
    assert_eq!(
        make_thing.arguments[1].default_value,
        Some(serde_json::json!(false))
    );
    assert_eq!(
        make_thing.arguments[1].directives["argPolicy"]["scope"],
        serde_json::json!("PUBLIC")
    );
    assert_eq!(
        make_thing.directives["wes_op"]["name"],
        serde_json::json!("makeThing")
    );
    assert_eq!(make_thing.directives["tag"], serde_json::json!(true));

    let thing = operations
        .iter()
        .find(|operation| operation.field_name == "thing")
        .expect("query operation should exist");
    assert_eq!(thing.operation_type, OperationType::Query);
    assert_eq!(thing.root_type_name, "RootQuery");
    assert_eq!(thing.result_type.base, "Thing");
    assert!(thing.result_type.nullable);
    assert_eq!(thing.arguments[0].name, "id");
    assert_eq!(thing.arguments[0].r#type.base, "ID");
    assert!(!thing.arguments[0].r#type.nullable);
}

#[test]
fn lists_collection_fixture_schema_operations() {
    let operations = list_schema_operations_sdl(include_str!(
        "../../../test/fixtures/consumer-models/collections.graphql"
    ))
    .expect("collection fixture operations should resolve");

    assert_eq!(operations.len(), 5);

    let create_collection = operations
        .iter()
        .find(|operation| operation.field_name == "createCollection")
        .expect("createCollection mutation should exist");
    assert_eq!(create_collection.operation_type, OperationType::Mutation);
    assert_eq!(create_collection.root_type_name, "Mutation");
    assert_eq!(create_collection.arguments.len(), 1);
    assert_eq!(create_collection.arguments[0].name, "input");
    assert_eq!(
        create_collection.arguments[0].r#type.base,
        "CreateCollectionInput"
    );
    assert!(!create_collection.arguments[0].r#type.nullable);
    assert_eq!(create_collection.result_type.base, "CreateCollectionResult");
    assert!(!create_collection.result_type.nullable);
    assert_eq!(
        create_collection.directives["wes_op"]["name"],
        serde_json::json!("createCollection")
    );
    assert_eq!(
        create_collection.directives["wes_footprint"]["creates"][0],
        serde_json::json!("Collection")
    );

    let add_item = operations
        .iter()
        .find(|operation| operation.field_name == "addItem")
        .expect("addItem mutation should exist");
    assert_eq!(add_item.operation_type, OperationType::Mutation);
    assert_eq!(add_item.arguments[0].r#type.base, "AddItemInput");
    assert_eq!(add_item.result_type.base, "AddItemResult");
    assert_eq!(
        add_item.directives["wes_footprint"]["slots"][0]["bindFromArg"],
        serde_json::json!("input.collectionId")
    );

    let item_page = operations
        .iter()
        .find(|operation| operation.field_name == "itemPage")
        .expect("itemPage query should exist");
    assert_eq!(item_page.operation_type, OperationType::Query);
    assert_eq!(item_page.root_type_name, "Query");
    assert_eq!(item_page.arguments[0].r#type.base, "ItemPageInput");
    assert_eq!(item_page.result_type.base, "ItemPageResult");
    assert_eq!(
        item_page.directives["wes_op"]["name"],
        serde_json::json!("itemPage")
    );
}

#[test]
fn lists_catalog_service_fixture_artifact_shape() {
    let operations = list_schema_operations_sdl(include_str!(
        "../../../test/fixtures/consumer-models/catalog-service.graphql"
    ))
    .expect("catalog service fixture operations should resolve");
    let vectors: serde_json::Value = serde_json::from_str(include_str!(
        "../../../test/fixtures/consumer-models/catalog-service-vectors.json"
    ))
    .expect("catalog service fixture vectors should parse");

    assert_eq!(operations.len(), 3);
    assert_eq!(
        vectors["artifact"]["artifactId"],
        serde_json::json!("fixture-catalog-v0")
    );
    assert_eq!(
        vectors["artifact"]["schemaId"],
        serde_json::json!("example.catalog.v0")
    );
    assert_eq!(
        vectors["artifact"]["familyId"],
        serde_json::json!("example.catalog")
    );
    assert_eq!(vectors["artifact"]["version"], serde_json::json!("0"));
    assert_eq!(
        vectors["fixtureVarsEncoding"],
        serde_json::json!("utf8-semicolon-kv/v0")
    );
    assert_eq!(
        vectors["targetCodec"],
        serde_json::json!("wesley-binary/v0")
    );

    let create_item = operations
        .iter()
        .find(|operation| operation.field_name == "createItem")
        .expect("createItem mutation should exist");
    let create_item_vector = vector_for(&vectors, "createItem");
    assert_eq!(create_item.operation_type, OperationType::Mutation);
    assert_eq!(create_item.arguments[0].r#type.base, "CreateItemInput");
    assert_eq!(create_item.result_type.base, "MutationReceipt");
    assert_eq!(
        create_item.directives["wes_artifact"]["artifactId"],
        vectors["artifact"]["artifactId"]
    );
    assert_artifact_identity_matches_vector(create_item, &vectors);
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["opId"],
        create_item_vector["opIdHex"]
    );
    assert_target_op_id_forms_agree(create_item_vector);
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["helperKind"],
        serde_json::json!("Mutation")
    );
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["fixtureVarsEncoding"],
        vectors["fixtureVarsEncoding"]
    );
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["targetCodec"],
        vectors["targetCodec"]
    );
    assert_eq!(
        create_item_vector["helperShape"]["entrypoint"],
        serde_json::json!("apply")
    );
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["fixtureVarsBytes"],
        create_item_vector["fixtureVarsBytes"]
    );
    assert_eq!(
        create_item.directives["wes_footprint"]["creates"],
        create_item_vector["declaredFootprint"]["creates"]
    );
    assert_declared_footprint_matches_vector(create_item, create_item_vector);
    assert_helper_shape(
        create_item_vector,
        "Mutation",
        "apply",
        &[
            "contract_artifact_id",
            "operation_id",
            "fixture_vars_bytes",
            "declared_footprint",
        ],
    );
    assert_eq!(
        create_item.directives["wes_fixture_vector"]["fixtureVector"],
        serde_json::json!("catalog-service-vectors.json#createItem")
    );

    let rename_item = operations
        .iter()
        .find(|operation| operation.field_name == "renameItem")
        .expect("renameItem mutation should exist");
    let rename_item_vector = vector_for(&vectors, "renameItem");
    assert_eq!(rename_item.operation_type, OperationType::Mutation);
    assert_eq!(rename_item.arguments[0].r#type.base, "RenameItemInput");
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["opId"],
        rename_item_vector["opIdHex"]
    );
    assert_target_op_id_forms_agree(rename_item_vector);
    assert_artifact_identity_matches_vector(rename_item, &vectors);
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["fixtureVarsEncoding"],
        vectors["fixtureVarsEncoding"]
    );
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["targetCodec"],
        vectors["targetCodec"]
    );
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["fixtureVarsBytes"],
        rename_item_vector["fixtureVarsBytes"]
    );
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["fixtureVarsBytes"],
        serde_json::json!(
            "catalog-service/renameItem;itemId=sample;revision=0;name=hello;artifact=fixture-catalog-v0"
        )
    );
    assert_eq!(
        rename_item.directives["wes_footprint"]["reads"],
        rename_item_vector["declaredFootprint"]["reads"]
    );
    assert_eq!(
        rename_item.directives["wes_footprint"]["writes"],
        rename_item_vector["declaredFootprint"]["writes"]
    );
    assert_declared_footprint_matches_vector(rename_item, rename_item_vector);
    assert_helper_shape(
        rename_item_vector,
        "Mutation",
        "apply",
        &[
            "contract_artifact_id",
            "operation_id",
            "fixture_vars_bytes",
            "declared_footprint",
        ],
    );
    assert_eq!(
        rename_item.directives["wes_fixture_vector"]["fixtureVector"],
        serde_json::json!("catalog-service-vectors.json#renameItem")
    );

    let item_page = operations
        .iter()
        .find(|operation| operation.field_name == "itemPage")
        .expect("itemPage query should exist");
    let item_page_vector = vector_for(&vectors, "itemPage");
    assert_eq!(item_page.operation_type, OperationType::Query);
    assert_eq!(item_page.arguments[0].r#type.base, "ItemPageInput");
    assert_eq!(item_page.result_type.base, "ItemPageResult");
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["opId"],
        item_page_vector["opIdHex"]
    );
    assert_target_op_id_forms_agree(item_page_vector);
    assert_artifact_identity_matches_vector(item_page, &vectors);
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["helperKind"],
        serde_json::json!("Query")
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["fixtureVarsEncoding"],
        vectors["fixtureVarsEncoding"]
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["targetCodec"],
        vectors["targetCodec"]
    );
    assert_eq!(
        item_page_vector["helperShape"]["entrypoint"],
        serde_json::json!("observe")
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["fixtureVarsBytes"],
        serde_json::json!(
            "catalog-service/itemPage;itemId=sample;revision=1;unit=rows;start=0;length=5;artifact=fixture-catalog-v0"
        )
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["payloadCodec"],
        serde_json::json!("PageBytes")
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["envelope"],
        serde_json::json!("PageInfo")
    );
    assert_eq!(
        item_page.directives["wes_footprint"]["reads"],
        item_page_vector["declaredFootprint"]["reads"]
    );
    assert_declared_footprint_matches_vector(item_page, item_page_vector);
    assert_helper_shape(
        item_page_vector,
        "Query",
        "observe",
        &[
            "contract_artifact_id",
            "query_id",
            "fixture_vars_bytes",
            "page_info",
            "page_bytes",
        ],
    );
    assert_eq!(
        item_page.directives["wes_fixture_vector"]["fixtureVector"],
        serde_json::json!("catalog-service-vectors.json#itemPage")
    );
    assert_eq!(
        item_page_vector["expectedPageBytesHex"],
        serde_json::json!("68656c6c6f")
    );
}

#[test]
fn extracts_wes_footprint_directive_args_as_generic_directive_data() {
    let directives = extract_operation_directive_args(
        r#"
        query Honest
          @wes_footprint(
            reads: ["viewer", "viewer.id"]
            writes: []
            strict: true
            level: 2
          ) {
          viewer {
            id
          }
        }
        "#,
        "wes_footprint",
    )
    .expect("operation directive arguments should extract");

    let mut expected_args = IndexMap::new();
    expected_args.insert(
        "reads".to_string(),
        serde_json::json!(["viewer", "viewer.id"]),
    );
    expected_args.insert("writes".to_string(), serde_json::json!([]));
    expected_args.insert("strict".to_string(), serde_json::json!(true));
    expected_args.insert("level".to_string(), serde_json::json!(2));

    assert_eq!(
        directives,
        vec![OperationDirectiveArgs {
            directive_name: "wes_footprint".to_string(),
            arguments: expected_args,
        }]
    );
}

#[test]
fn extracts_non_echo_directive_args() {
    let directives = extract_operation_directive_args(
        r#"
        query Cached @cacheControl(maxAge: 60, scope: PUBLIC, inheritMaxAge: false) {
          viewer {
            id
          }
        }
        "#,
        "cacheControl",
    )
    .expect("operation directive arguments should extract");

    assert_eq!(directives.len(), 1);
    assert_eq!(directives[0].directive_name, "cacheControl");
    assert_eq!(directives[0].arguments["maxAge"], serde_json::json!(60));
    assert_eq!(
        directives[0].arguments["scope"],
        serde_json::json!("PUBLIC")
    );
    assert_eq!(
        directives[0].arguments["inheritMaxAge"],
        serde_json::json!(false)
    );
}

#[test]
fn missing_directive_returns_empty_directive_args() {
    let directives = extract_operation_directive_args(
        r#"
        query Plain {
          viewer {
            id
          }
        }
        "#,
        "wes_footprint",
    )
    .expect("operation directive arguments should extract");

    assert!(directives.is_empty());
}

#[test]
fn rejects_multiple_operations() {
    let error = resolve_operation_selections(
        r#"
        query A { viewer { id } }
        query B { viewer { id } }
        "#,
    )
    .expect_err("multiple operations should fail");

    assert!(matches!(
        error,
        WesleyError::LoweringError { area, .. } if area == "operation"
    ));
}

#[test]
fn rejects_unknown_fragment_spreads() {
    let error = resolve_operation_selections(
        r#"
        query BadFragment {
          viewer {
            ...MissingFields
          }
        }
        "#,
    )
    .expect_err("unknown fragment should fail");

    assert!(matches!(
        error,
        WesleyError::LoweringError { area, .. } if area == "operation"
    ));
}

#[test]
fn rejects_cyclic_fragment_spreads() {
    let error = resolve_operation_selections(
        r#"
        query Cyclic {
          viewer {
            ...A
          }
        }

        fragment A on Viewer {
          ...B
        }

        fragment B on Viewer {
          ...A
        }
        "#,
    )
    .expect_err("cyclic fragment should fail");

    assert!(matches!(
        error,
        WesleyError::LoweringError { area, .. } if area == "operation"
    ));
}

#[test]
fn rejects_schema_coordinate_for_unknown_selected_field() {
    let schema = r#"
        type Query {
          viewer: Viewer!
        }

        type Viewer {
          id: ID!
        }
    "#;
    let operation = r#"
        query BadField {
          viewer {
            missing
          }
        }
    "#;

    let error = resolve_operation_selections_with_schema(schema, operation)
        .expect_err("unknown selected field should fail");

    assert!(matches!(
        error,
        WesleyError::LoweringError { area, .. } if area == "operation"
    ));
}

#[test]
fn rejects_invalid_operation_syntax() {
    let error = resolve_operation_selections("mutation {").expect_err("invalid syntax should fail");

    assert!(matches!(error, WesleyError::ParseError { .. }));
}

fn vector_for<'a>(vectors: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    vectors["operations"]
        .as_array()
        .expect("fixture operations should be an array")
        .iter()
        .find(|operation| operation["name"].as_str() == Some(name))
        .expect("fixture operation vector should exist")
}

fn assert_target_op_id_forms_agree(vector: &serde_json::Value) {
    let hex = vector["opIdHex"]
        .as_str()
        .expect("target-owned opIdHex should be a string")
        .strip_prefix("0x")
        .expect("target-owned opIdHex should use 0x prefix");
    let parsed = u32::from_str_radix(hex, 16).expect("target-owned opIdHex should parse as u32");
    assert_eq!(vector["opIdDecimal"], serde_json::json!(parsed));
}

fn assert_artifact_identity_matches_vector(
    operation: &wesley_core::SchemaOperation,
    vectors: &serde_json::Value,
) {
    let artifact = &operation.directives["wes_artifact"];
    assert_eq!(artifact["familyId"], vectors["artifact"]["familyId"]);
    assert_eq!(artifact["schemaId"], vectors["artifact"]["schemaId"]);
    assert_eq!(artifact["artifactId"], vectors["artifact"]["artifactId"]);
    assert_eq!(artifact["version"], vectors["artifact"]["version"]);
}

fn assert_declared_footprint_matches_vector(
    operation: &wesley_core::SchemaOperation,
    vector: &serde_json::Value,
) {
    let footprint = &operation.directives["wes_footprint"];
    assert_eq!(footprint["reads"], vector["declaredFootprint"]["reads"]);
    assert_eq!(footprint["writes"], vector["declaredFootprint"]["writes"]);
    assert_eq!(footprint["creates"], vector["declaredFootprint"]["creates"]);
    assert_eq!(footprint["forbids"], vector["declaredFootprint"]["forbids"]);
}

fn assert_helper_shape(vector: &serde_json::Value, frame: &str, entrypoint: &str, fields: &[&str]) {
    assert_eq!(vector["helperShape"]["frame"], serde_json::json!(frame));
    assert_eq!(
        vector["helperShape"]["entrypoint"],
        serde_json::json!(entrypoint)
    );
    assert_eq!(
        vector["helperShape"]["fields"],
        serde_json::Value::Array(
            fields
                .iter()
                .map(|field| serde_json::json!(field))
                .collect()
        )
    );
}
