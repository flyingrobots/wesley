//! Contract tests for the schema definition in normalized SDL: operation root
//! bindings, schema-level directives and the schema description.
//!
//! The contract is the decision recorded in flyingrobots/wesley#1110:
//! canonicalization must never erase a semantic distinction, and equivalent
//! meanings share one canonical form.

use wesley_core::{
    OperationType, WesleyError, compile_operation_artifact, compute_content_hash,
    compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl,
};

fn normalized(sdl: &str) -> String {
    normalize_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("SDL should normalize, got {error:?}\n{sdl}"))
}

/// The root operations of `sdl` as sorted `kind root.field` lines.
fn operations(sdl: &str) -> Vec<String> {
    let mut lines = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("SDL should list operations, got {error:?}\n{sdl}"))
        .into_iter()
        .map(|operation| {
            format!(
                "{:?} {}.{}",
                operation.operation_type, operation.root_type_name, operation.field_name
            )
        })
        .collect::<Vec<_>>();
    lines.sort();
    lines
}

#[test]
fn normalizing_custom_query_and_extended_mutation_roots_preserves_operations_and_is_idempotent() {
    // Oracle: GraphQL specification (Schema definition & Schema extension) and
    // Wesley's idempotency and operation-resolution contracts.
    let sdl = r"
        schema {
          query: CustomQuery
        }

        extend schema {
          mutation: CustomMutation
        }

        type CustomQuery {
          viewer(id: ID!): String
        }

        type CustomMutation {
          renameViewer(name: String!): Boolean!
        }
    ";

    let mut before_ops = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should list operations, got {error:?}"));
    assert_eq!(before_ops.len(), 2);
    assert_eq!(before_ops[0].operation_type, OperationType::Query);
    assert_eq!(before_ops[0].root_type_name, "CustomQuery");
    assert_eq!(before_ops[0].field_name, "viewer");
    assert_eq!(before_ops[1].operation_type, OperationType::Mutation);
    assert_eq!(before_ops[1].root_type_name, "CustomMutation");
    assert_eq!(before_ops[1].field_name, "renameViewer");

    let original_ir = lower_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should lower, got {error:?}"));
    let normalized = normalize_schema_sdl(sdl)
        .unwrap_or_else(|error| panic!("original SDL should normalize, got {error:?}"));

    let mut after_ops = list_schema_operations_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should list operations, got {error:?}\n{normalized}")
    });
    before_ops.sort_by(|left, right| {
        (&left.root_type_name, &left.field_name).cmp(&(&right.root_type_name, &right.field_name))
    });
    after_ops.sort_by(|left, right| {
        (&left.root_type_name, &left.field_name).cmp(&(&right.root_type_name, &right.field_name))
    });
    assert_eq!(
        after_ops, before_ops,
        "normalized SDL dropped or altered operation root bindings:\n{normalized}"
    );

    let re_lowered = lower_schema_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should re-lower, got {error:?}\n{normalized}")
    });
    assert_eq!(re_lowered, original_ir);

    let re_normalized = normalize_schema_sdl(&normalized).unwrap_or_else(|error| {
        panic!("normalized SDL should re-normalize, got {error:?}\n{normalized}")
    });
    assert_eq!(re_normalized, normalized);

    assert_eq!(
        compute_content_hash(&re_normalized),
        compute_content_hash(&normalized)
    );
    assert_eq!(
        compute_registry_hash(&re_lowered)
            .unwrap_or_else(|error| panic!("re-lowered IR should hash, got {error:?}")),
        compute_registry_hash(&original_ir)
            .unwrap_or_else(|error| panic!("original IR should hash, got {error:?}"))
    );
}

#[test]
fn implicit_root_schema_normalizes_without_a_schema_definition() {
    // Oracle: the rendering Wesley gave this schema before explicit roots were
    // kept (change detection). Implicit-root digests must not move.
    let rendered = normalized("type Query {\n  health: String!\n}\n");

    assert_eq!(rendered, "type Query {\n  health: String!\n}");
}

#[test]
fn explicit_bindings_equal_to_the_defaults_normalize_to_the_implicit_bytes() {
    // Oracle: GraphQL October 2021 section 3.3.1. A schema definition that binds
    // every default-named root type to its own kind means what omitting it means.
    let types = "type Query { health: String! }\ntype Mutation { reset: Boolean }\n";
    let implicit = normalized(types);

    let explicit = normalized(&format!(
        "schema {{ query: Query mutation: Mutation }}\n{types}"
    ));

    assert_eq!(explicit, implicit);
    assert_eq!(
        compute_content_hash(&explicit),
        compute_content_hash(&implicit)
    );
}

#[test]
fn explicit_query_binding_without_other_default_types_normalizes_to_the_implicit_bytes() {
    // Oracle: flyingrobots/wesley#1110, first invariant: `schema { query: Query }`
    // with no `Mutation` or `Subscription` type is the implicit form.
    let implicit = normalized("type Query { health: String! }\n");

    let explicit = normalized("schema { query: Query }\ntype Query { health: String! }\n");

    assert_eq!(explicit, implicit);
}

#[test]
fn different_root_bindings_have_different_digests() {
    // Oracle: flyingrobots/wesley#1110, "different root bindings". The two
    // documents declare the same types and differ only in the query root.
    let types = "type Readers { viewer: String }\ntype Writers { viewer: String }\n";

    let readers = normalized(&format!("schema {{ query: Readers }}\n{types}"));
    let writers = normalized(&format!("schema {{ query: Writers }}\n{types}"));

    assert_ne!(
        compute_content_hash(&readers),
        compute_content_hash(&writers),
        "readers:\n{readers}\nwriters:\n{writers}"
    );
}

#[test]
fn root_omitted_beside_a_default_named_type_stays_omitted_after_normalizing() {
    // Oracle: GraphQL October 2021 section 3.3.1 and flyingrobots/wesley#1040. A
    // schema definition that leaves `mutation` out has no mutation root, even
    // when a type named `Mutation` exists.
    let types = "type Query { health: String! }\ntype Mutation { reset: Boolean }\n";
    let explicit_sdl = format!("schema {{ query: Query }}\n{types}");

    let explicit = normalized(&explicit_sdl);

    assert_eq!(operations(&explicit_sdl), ["Query Query.health"]);
    assert_eq!(operations(&explicit), ["Query Query.health"]);
    assert_ne!(
        compute_content_hash(&explicit),
        compute_content_hash(&normalized(types)),
        "the omitted mutation root must separate this schema from the implicit form:\n{explicit}"
    );
}

#[test]
fn reordered_root_declarations_have_one_normal_form() {
    // Oracle: GraphQL October 2021 section 3.3. Root operation type definitions
    // are a set keyed by operation kind; their order carries no meaning.
    let types = "type Q { a: Int }\ntype M { b: Int }\ntype S { c: Int }\n";
    let canonical = normalized(&format!(
        "schema {{ query: Q mutation: M subscription: S }}\n{types}"
    ));

    let reversed = normalized(&format!(
        "schema {{ subscription: S mutation: M query: Q }}\n{types}"
    ));
    let split = normalized(&format!(
        "{types}extend schema {{ subscription: S }}\nschema {{ mutation: M query: Q }}\n"
    ));

    assert_eq!(reversed, canonical);
    assert_eq!(split, canonical);
    assert_eq!(
        canonical,
        "schema {\n  query: Q\n  mutation: M\n  subscription: S\n}\n\n\
         type M {\n  b: Int\n}\n\ntype Q {\n  a: Int\n}\n\ntype S {\n  c: Int\n}"
    );
}

#[test]
fn schema_directives_on_an_implicit_root_schema_survive_as_a_schema_extension() {
    // Oracle: flyingrobots/wesley#1110, "no silent information loss". The
    // directives live in the IR's `schemaDirectives`; the normalized text must
    // lower to the same IR without inventing root bindings.
    let sdl = "directive @tag(name: String) repeatable on SCHEMA\n\
               schema @tag(name: \"a\") { query: Query }\n\
               extend schema @tag(name: \"b\")\n\
               type Query { health: String! }\n";
    let original_ir =
        lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("SDL should lower, got {error:?}"));

    let rendered = normalized(sdl);

    assert_eq!(
        rendered,
        "extend schema @tag(name: \"a\") @tag(name: \"b\")\n\n\
         directive @tag(name: String) repeatable on SCHEMA\n\n\
         type Query {\n  health: String!\n}"
    );
    let re_lowered = lower_schema_sdl(&rendered)
        .unwrap_or_else(|error| panic!("normalized SDL should lower, got {error:?}\n{rendered}"));
    assert_eq!(
        serde_json::to_value(&re_lowered.schema_directives).ok(),
        Some(serde_json::json!({ "tag": [{ "name": "a" }, { "name": "b" }] }))
    );
    assert_eq!(re_lowered, original_ir);
    assert_eq!(normalized(&rendered), rendered);
}

#[test]
fn schema_directives_separate_a_schema_from_its_undirected_twin() {
    // Oracle: flyingrobots/wesley#1110 principle: distinct semantics, distinct digests.
    let plain = "directive @frozen on SCHEMA\ntype Query { health: String! }\n";
    let directed = format!("{plain}extend schema @frozen\n");

    assert_ne!(
        compute_content_hash(&normalized(&directed)),
        compute_content_hash(&normalized(plain))
    );
}

#[test]
fn schema_directives_and_custom_roots_share_one_schema_definition() {
    // Oracle: GraphQL October 2021 section 3.3 grammar for SchemaDefinition.
    let sdl = "directive @frozen on SCHEMA\n\
               schema { query: Root }\n\
               extend schema @frozen\n\
               type Root { health: String! }\n";

    let rendered = normalized(sdl);

    assert_eq!(
        rendered,
        "schema @frozen {\n  query: Root\n}\n\n\
         directive @frozen on SCHEMA\n\n\
         type Root {\n  health: String!\n}"
    );
    assert_eq!(normalized(&rendered), rendered);
}

#[test]
fn schema_description_survives_normalizing() {
    // Oracle: GraphQL October 2021 section 3.3: a schema definition may carry a
    // description. Only a definition can hold one, so the roots are written out.
    let sdl =
        "\"\"\"Storefront API\"\"\"\nschema { query: Query }\ntype Query { health: String! }\n";

    let rendered = normalized(sdl);

    assert_eq!(
        rendered,
        "\"\"\"Storefront API\"\"\"\nschema {\n  query: Query\n}\n\n\
         type Query {\n  health: String!\n}"
    );
    assert_eq!(normalized(&rendered), rendered);
    assert_eq!(operations(&rendered), operations(sdl));
}

#[test]
fn schema_definition_without_root_operations_is_refused() {
    // Oracle: GraphQL October 2021 section 3.3 grammar: a schema definition
    // lists at least one root operation type. The parser admits the brace-less
    // form, which binds no root and has no canonical spelling.
    let sdl = "directive @frozen on SCHEMA\nschema @frozen\ntype Query { health: String! }\n";

    let result = normalize_schema_sdl(sdl);

    assert_eq!(
        result,
        Err(WesleyError::LoweringError {
            message: "schema definition binds no root operation type".to_owned(),
            area: "schema".to_owned(),
        })
    );
}

#[test]
fn second_schema_definition_is_refused() {
    // Oracle: GraphQL October 2021 section 3.3: a document has at most one schema
    // definition. Two could each carry a description; one normal form cannot.
    let sdl = "\"first\" schema { query: Query }\n\
               \"second\" schema { mutation: Query }\n\
               type Query { health: String! }\n";

    let result = normalize_schema_sdl(sdl);

    assert_eq!(
        result,
        Err(WesleyError::LoweringError {
            message: "document has 2 schema definitions, expected at most one".to_owned(),
            area: "schema".to_owned(),
        })
    );
}

#[test]
fn enum_inside_an_input_object_argument_of_a_schema_directive_stays_an_enum() {
    // Oracle: GraphQL October 2021 section 2.9.6: an enum value is a bare name,
    // and a string is not accepted where an enum is expected. Baker Street
    // round 1 on pull request 1104, finding F-2: the nested enum was written
    // as a string, and Wesley refused its own normalized text.
    let sdl = "enum Tier { FREE PAID }\n\
               input Plan { tier: Tier, fallback: Plan, allowed: [Tier!] }\n\
               directive @plan(plan: Plan) on SCHEMA\n\
               extend schema @plan(plan: { tier: PAID, fallback: { tier: FREE }, allowed: [FREE, PAID] })\n\
               type Query { health: String! }\n";
    let original_ir =
        lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("SDL should lower, got {error:?}"));

    let rendered = normalized(sdl);

    assert!(
        rendered.starts_with(
            "extend schema @plan(plan: { allowed: [FREE, PAID], fallback: { tier: FREE }, tier: PAID })\n\n"
        ),
        "nested enum values must be written as enum names:\n{rendered}"
    );
    assert_eq!(lower_schema_sdl(&rendered), Ok(original_ir));
    assert_eq!(normalize_schema_sdl(&rendered), Ok(rendered));
}

#[test]
fn operations_compile_the_same_against_normalized_custom_roots() {
    // Oracle: flyingrobots/wesley#1110, "parse, normalize, parse again:
    // semantics preserved", at the operation entry point that pull request 1106
    // moved onto the root model. `Mutation` is a decoy: `Checkout` is the root.
    let sdl = "schema { query: Storefront }\n\
               extend schema { mutation: Checkout }\n\
               type Storefront { product(id: ID!): String }\n\
               type Checkout { pay(order: ID!): Boolean! }\n\
               type Mutation { legacy: Boolean }\n";
    let pay = "mutation Pay { pay(order: \"1\") }";
    let legacy = "mutation Legacy { legacy }";
    let rendered = normalized(sdl);

    let pay_on_source = compile_operation_artifact(sdl, pay, Some("Pay"));
    let pay_on_normalized = compile_operation_artifact(&rendered, pay, Some("Pay"));
    let legacy_on_source = compile_operation_artifact(sdl, legacy, Some("Legacy"));
    let legacy_on_normalized = compile_operation_artifact(&rendered, legacy, Some("Legacy"));

    assert!(
        pay_on_source.is_ok(),
        "the bound root must compile: {pay_on_source:?}"
    );
    assert_eq!(pay_on_normalized, pay_on_source);
    assert!(
        legacy_on_source.is_err(),
        "the decoy type is not a root: {legacy_on_source:?}"
    );
    assert_eq!(legacy_on_normalized, legacy_on_source);
}
