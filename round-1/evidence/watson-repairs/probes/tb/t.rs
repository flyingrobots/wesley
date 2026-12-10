//! Directive definitions in the L1 IR, and the lowering checks that hold
//! directive usages to them.
//!
//! Oracle: the GraphQL specification (October 2021 and later), sections 3.13
//! "Directives" and 5.7 "Directives" / 5.6 "Values" of the validation rules,
//! for what a lawful usage is; the committed L1 fixtures for what a schema
//! without directive definitions lowers to.

use std::fs;
use std::path::PathBuf;

use indexmap::IndexMap;
use serde_json::json;
use wesley_core::{
    DirectiveDefinition, DirectiveLocation, FieldArgument, TypeReference, WesleyError, WesleyIR,
    compute_registry_hash, lower_schema_sdl, normalize_schema_sdl, to_canonical_json,
};

fn lower(sdl: &str) -> WesleyIR {
    match lower_schema_sdl(sdl) {
        Ok(ir) => ir,
        Err(error) => panic!("schema should lower, got {error:?}"),
    }
}

fn lowering_refusal(sdl: &str) -> String {
    match lower_schema_sdl(sdl) {
        Err(WesleyError::LoweringError { message, area }) => {
            assert_eq!(
                area, "directive",
                "refusal came from the wrong area: {message}"
            );
            message
        }
        other => panic!("expected a directive lowering error, got {other:?}"),
    }
}

fn scalar(base: &str, nullable: bool) -> TypeReference {
    TypeReference {
        base: base.to_string(),
        nullable,
        is_list: false,
        list_item_nullable: None,
        list_wrappers: Vec::new(),
        leaf_nullable: None,
    }
}

#[test]
fn lowering_rejects_an_undeclared_directive_outside_the_wesley_namespace() {
    let message = lowering_refusal("type A @cache(ttl: 60) { id: ID }");

    assert_eq!(
        message,
        "directive '@cache' at OBJECT 'A' is not defined; declare it with `directive @cache` or use a GraphQL built-in or a `wes_` directive"
    );
}

#[test]
fn lowering_accepts_undeclared_directives_from_the_wesley_directive_pack() {
    // Directive packs, such as wesley-postgres's, define `wes_*` directives
    // outside the schema document.
    let ir = lower(
        "type A @wes_table @wes_critical { id: ID! @wes_pk @wes_footprint(reads: [\"a\"]) }\n\
         type Query { a: A @wesley_op(name: \"a\") }",
    );

    assert!(ir.directive_definitions.is_empty());
}

#[test]
fn lowering_rejects_a_directive_used_at_a_location_its_definition_does_not_list() {
    let message = lowering_refusal(
        "directive @retry(max: Int!) on FIELD_DEFINITION\n\
         type A @retry(max: 1) { id: ID }",
    );

    assert_eq!(
        message,
        "directive '@retry' is not allowed at OBJECT 'A'; declared locations: FIELD_DEFINITION"
    );
}

#[test]
fn lowering_holds_directives_on_type_extensions_to_their_definitions() {
    let message = lowering_refusal(
        "directive @retry(max: Int!) on OBJECT\n\
         type A { id: ID }\n\
         extend type A { name: String @retry(max: 1) }",
    );

    assert_eq!(
        message,
        "directive '@retry' is not allowed at FIELD_DEFINITION 'A.name'; declared locations: OBJECT"
    );
}

#[test]
fn lowering_holds_built_in_directives_to_their_specified_locations() {
    let message = lowering_refusal("type A @specifiedBy(url: \"https://example.com\") { id: ID }");

    assert_eq!(
        message,
        "directive '@specifiedBy' is not allowed at OBJECT 'A'; declared locations: SCALAR"
    );
}

#[test]
fn lowering_rejects_an_argument_the_definition_does_not_declare() {
    let message = lowering_refusal(
        "directive @retry(max: Int!) on OBJECT\n\
         type A @retry(max: 1, backoff: 2) { id: ID }",
    );

    assert_eq!(
        message,
        "directive '@retry' at OBJECT 'A' has undeclared argument 'backoff'"
    );
}

#[test]
fn lowering_rejects_a_usage_that_omits_a_required_argument() {
    let message = lowering_refusal(
        "directive @retry(max: Int!) on OBJECT\n\
         type B @retry { id: ID }",
    );

    assert_eq!(
        message,
        "directive '@retry' at OBJECT 'B' is missing required argument 'max' of type 'Int!'"
    );
}

#[test]
fn lowering_rejects_directive_argument_literals_that_do_not_fit_the_declared_type() {
    let prelude = "enum Level { LOW HIGH }\n\
         input Window { from: Int!, to: Int }\n\
         directive @retry(max: Int!) on OBJECT\n\
         directive @ratio(value: Float) on OBJECT\n\
         directive @flag(on: Boolean) on OBJECT\n\
         directive @named(id: ID, label: String) on OBJECT\n\
         directive @audit(level: Level!) on OBJECT\n\
         directive @tags(names: [String!]!) on OBJECT\n\
         directive @window(range: Window) on OBJECT\n";
    let cases = [
        (
            "@retry(max: \"five\")",
            "directive '@retry' at OBJECT 'A' argument 'max' expects 'Int!' but received a String value",
        ),
        (
            "@retry(max: 2.5)",
            "directive '@retry' at OBJECT 'A' argument 'max' expects 'Int!' but received a Float value",
        ),
        (
            "@retry(max: 3000000000)",
            "directive '@retry' at OBJECT 'A' argument 'max' expects 'Int!' but received an integer outside the 32-bit range",
        ),
        (
            "@retry(max: null)",
            "directive '@retry' at OBJECT 'A' argument 'max' expects 'Int!' but received null",
        ),
        (
            "@ratio(value: \"1.5\")",
            "directive '@ratio' at OBJECT 'A' argument 'value' expects 'Float' but received a String value",
        ),
        (
            "@flag(on: 1)",
            "directive '@flag' at OBJECT 'A' argument 'on' expects 'Boolean' but received an Int value",
        ),
        (
            "@named(id: true)",
            "directive '@named' at OBJECT 'A' argument 'id' expects 'ID' but received a Boolean value",
        ),
        (
            "@named(label: LOW)",
            "directive '@named' at OBJECT 'A' argument 'label' expects 'String' but received an enum value",
        ),
        (
            "@audit(level: MEDIUM)",
            "directive '@audit' at OBJECT 'A' argument 'level' received unknown enum value 'MEDIUM' for 'Level'",
        ),
        (
            "@audit(level: \"LOW\")",
            "directive '@audit' at OBJECT 'A' argument 'level' expects 'Level!' but received a String value",
        ),
        (
            "@tags(names: [\"a\", 1])",
            "directive '@tags' at OBJECT 'A' argument 'names' expects 'String!' but received an Int value",
        ),
        (
            "@tags(names: [\"a\", null])",
            "directive '@tags' at OBJECT 'A' argument 'names' expects 'String!' but received null",
        ),
        (
            "@window(range: [1])",
            "directive '@window' at OBJECT 'A' argument 'range' expects 'Window' but received a list value",
        ),
        (
            "@window(range: { to: 2 })",
            "directive '@window' at OBJECT 'A' argument 'range' is missing required input field 'from' of type 'Int!'",
        ),
        (
            "@window(range: { from: 1, until: 2 })",
            "directive '@window' at OBJECT 'A' argument 'range' has undeclared input field 'until'",
        ),
    ];

    for (usage, expected) in cases {
        let sdl = format!("{prelude}type A {usage} {{ id: ID }}");
        assert_eq!(lowering_refusal(&sdl), expected, "usage {usage}");
    }
}

#[test]
fn lowering_accepts_directive_argument_literals_the_specification_coerces() {
    let sdl = "directive @ratio(value: Float!) on OBJECT\n\
         directive @named(id: ID!) on OBJECT\n\
         directive @tags(names: [String!]!) on OBJECT\n\
         type A @ratio(value: 2) @named(id: 7) @tags(names: \"solo\") { id: ID }";

    let ir = lower(sdl);
    let directives = &ir.types[0].directives;

    assert_eq!(directives["ratio"], json!({ "value": 2 }));
    assert_eq!(directives["named"], json!({ "id": 7 }));
    assert_eq!(directives["tags"], json!({ "names": "solo" }));
}

#[test]
fn a_repeatable_directive_may_be_used_twice_at_one_site() {
    let ir = lower(
        "directive @tag(name: String!) repeatable on FIELD_DEFINITION\n\
         type A { id: ID @tag(name: \"x\") @tag(name: \"y\") }",
    );

    assert_eq!(
        ir.types[0].fields[0].directives["tag"],
        json!([{ "name": "x" }, { "name": "y" }])
    );
}

#[test]
fn a_non_repeatable_directive_used_twice_on_an_enum_value_is_rejected() {
    let message = lowering_refusal(
        "directive @wire(value: String!) on ENUM_VALUE\n\
         enum Mode { WHAT_RAN @wire(value: \"a\") @wire(value: \"b\") }",
    );

    assert_eq!(
        message,
        "duplicate non-repeatable directive '@wire' at ENUM_VALUE 'Mode.WHAT_RAN'"
    );
}

#[test]
fn an_omitted_argument_with_a_default_is_accepted_and_the_default_lives_on_the_definition() {
    let ir = lower(
        "directive @retry(max: Int! = 3) on OBJECT\n\
         type A @retry { id: ID }",
    );

    assert_eq!(ir.types[0].directives["retry"], json!(true));
    assert_eq!(
        ir.directive_definitions,
        vec![DirectiveDefinition {
            name: "retry".to_string(),
            description: None,
            arguments: vec![FieldArgument {
                name: "max".to_string(),
                description: None,
                r#type: scalar("Int", false),
                default_value: Some(json!(3)),
                directives: IndexMap::new(),
            }],
            locations: vec![DirectiveLocation::Object],
            repeatable: false,
        }]
    );
}

#[test]
fn directive_definitions_are_recorded_in_canonical_order_whatever_the_source_order()
-> Result<(), serde_json::Error> {
    let first = "\"Retries the type\"\n\
         directive @retry(max: Int = 3) repeatable on OBJECT | FIELD_DEFINITION\n\
         directive @audit on FIELD_DEFINITION | INTERFACE | OBJECT\n\
         type A @retry @audit { id: ID @retry(max: 1) }";
    let second = "directive @audit on OBJECT | INTERFACE | FIELD_DEFINITION\n\
         \"Retries the type\"\n\
         directive @retry(max: Int = 3) repeatable on FIELD_DEFINITION | OBJECT\n\
         type A @retry @audit { id: ID @retry(max: 1) }";

    let first_ir = lower(first);
    let second_ir = lower(second);

    assert_eq!(first_ir, second_ir);
    assert_eq!(
        compute_registry_hash(&first_ir)?,
        compute_registry_hash(&second_ir)?
    );
    let summary = first_ir
        .directive_definitions
        .iter()
        .map(|definition| {
            (
                definition.name.as_str(),
                definition.description.as_deref(),
                definition.locations.clone(),
                definition.repeatable,
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        summary,
        vec![
            (
                "audit",
                None,
                vec![
                    DirectiveLocation::FieldDefinition,
                    DirectiveLocation::Interface,
                    DirectiveLocation::Object,
                ],
                false,
            ),
            (
                "retry",
                Some("Retries the type"),
                vec![
                    DirectiveLocation::FieldDefinition,
                    DirectiveLocation::Object
                ],
                true,
            ),
        ]
    );
    Ok(())
}

#[test]
fn a_directive_definition_and_its_usages_keep_the_name_as_written() {
    // Core folds no aliases: `@table` is not `@wes_table`. Database directives
    // and their spellings belong to wesley-postgres.
    let ir = lower(
        "directive @table(name: String) on OBJECT\n\
         type A @table(name: \"a\") @wesley_table { id: ID }",
    );

    let names = ir
        .directive_definitions
        .iter()
        .map(|definition| definition.name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, vec!["table"]);
    let usages = ir.types[0]
        .directives
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>();
    assert_eq!(usages, vec!["table", "wesley_table"]);
}

#[test]
fn lowering_rejects_an_undeclared_bare_database_alias_as_unknown() {
    let message = lowering_refusal("type A @table { id: ID! @pk }");

    assert_eq!(
        message,
        "directive '@table' at OBJECT 'A' is not defined; declare it with `directive @table` or use a GraphQL built-in or a `wes_` directive"
    );
}

#[test]
fn a_declared_wes_table_follows_its_definition_on_repetition() {
    let ir = lower(
        "directive @wes_table(name: String) repeatable on OBJECT\n\
         type A @wes_table(name: \"a\") @wes_table(name: \"b\") { id: ID }",
    );

    assert_eq!(ir.directive_definitions[0].name, "wes_table");
}

#[test]
fn directive_definitions_are_serialized_as_directive_definitions_and_hashed()
-> Result<(), serde_json::Error> {
    let three = lower("directive @retry(max: Int = 3) on OBJECT\ntype A @retry { id: ID }");
    let four = lower("directive @retry(max: Int = 4) on OBJECT\ntype A @retry { id: ID }");

    let serialized = match serde_json::to_value(&three) {
        Ok(value) => value,
        Err(error) => panic!("IR should serialize: {error}"),
    };
    assert_eq!(
        serialized["directiveDefinitions"],
        json!([{
            "name": "retry",
            "arguments": [{
                "name": "max",
                "type": { "base": "Int", "nullable": true, "isList": false },
                "defaultValue": 3,
                "directives": {}
            }],
            "locations": ["OBJECT"],
            "repeatable": false
        }])
    );
    assert_ne!(
        compute_registry_hash(&three)?,
        compute_registry_hash(&four)?
    );
    Ok(())
}

#[test]
fn schemas_without_directive_definitions_lower_to_the_committed_l1_fixtures()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture_dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/fixtures/ir-parity");
    let mut schemas = Vec::new();
    for entry in fs::read_dir(&fixture_dir)? {
        let path = entry?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "graphql")
        {
            schemas.push(path);
        }
    }
    schemas.sort();

    let mut checked = 0_usize;
    for schema in &schemas {
        let read = |path: PathBuf| match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("{} should be readable: {error}", path.display()),
        };
        let ir = lower(&read(schema.clone()));
        assert!(ir.directive_definitions.is_empty(), "{}", schema.display());

        let expected_json: serde_json::Value =
            match serde_json::from_str(&read(schema.with_extension("l1.json"))) {
                Ok(value) => value,
                Err(error) => panic!("{} fixture JSON should parse: {error}", schema.display()),
            };
        assert_eq!(
            to_canonical_json(&ir)
                .map_err(|error| format!("{}: serialize lowered IR: {error}", schema.display()))?,
            to_canonical_json(&expected_json).map_err(|error| format!(
                "{}: serialize expected fixture: {error}",
                schema.display()
            ))?,
            "{}",
            schema.display()
        );
        assert_eq!(
            compute_registry_hash(&ir)
                .map_err(|error| format!("{}: compute registry hash: {error}", schema.display()))?,
            read(schema.with_extension("l1.hash")).trim(),
            "{}",
            schema.display()
        );
        checked += 1;
    }

    assert_eq!(checked, schemas.len());
    assert!(checked >= 6, "checked {checked} fixtures");
    Ok(())
}

#[test]
fn normalization_preserves_custom_and_repeatable_directive_declarations_and_is_idempotent() {
    // Oracle: GraphQL specification section 3.13 (DirectiveDefinition syntax) and
    // Wesley's idempotency contract for `normalize_schema_sdl`.
    let sdl = r#"
        enum AuditLevel {
          LOW
          HIGH
        }

        "Marks audited schema elements"
        directive @audit(level: AuditLevel = HIGH) on OBJECT | FIELD_DEFINITION

        directive @tag(priority: Int = 0, name: String!) repeatable on OBJECT | FIELD_DEFINITION

        directive @internal on FIELD_DEFINITION

        type Record @audit(level: LOW) @tag(name: "entity") {
          id: ID! @internal
          label: String @tag(name: "beta") @tag(name: "alpha", priority: 1)
        }
    "#;

    let original_ir = lower(sdl);
    let normalized = match normalize_schema_sdl(sdl) {
        Ok(rendered) => rendered,
        Err(error) => panic!("schema should normalize, got {error:?}"),
    };

    let expected_declarations = [
        "\"\"\"Marks audited schema elements\"\"\"\ndirective @audit(level: AuditLevel = HIGH) on FIELD_DEFINITION | OBJECT",
        "directive @internal on FIELD_DEFINITION",
        "directive @tag(name: String!, priority: Int = 0) repeatable on FIELD_DEFINITION | OBJECT",
    ];
    for declaration in expected_declarations {
        assert!(
            normalized.contains(declaration),
            "normalized SDL missing declaration `{declaration}`:\n{normalized}"
        );
    }

    assert!(
        normalized.contains("type Record @audit(level: LOW) @tag(name: \"entity\") {"),
        "normalized SDL missing type applications:\n{normalized}"
    );
    assert!(
        normalized.contains("  id: ID! @internal"),
        "normalized SDL missing argumentless directive application:\n{normalized}"
    );
    assert!(
        normalized
            .contains("  label: String @tag(name: \"beta\") @tag(name: \"alpha\", priority: 1)"),
        "normalized SDL missing repeated directive applications:\n{normalized}"
    );

    let mut expected_definitions = original_ir.directive_definitions;
    for definition in &mut expected_definitions {
        definition
            .arguments
            .sort_by(|left, right| left.name.cmp(&right.name));
    }
    let re_lowered = lower(&normalized);
    assert_eq!(re_lowered.directive_definitions, expected_definitions);

    let re_normalized = match normalize_schema_sdl(&normalized) {
        Ok(rendered) => rendered,
        Err(error) => panic!("normalized SDL should re-normalize, got {error:?}"),
    };
    assert_eq!(re_normalized, normalized);
    assert_eq!(lower(&re_normalized), re_lowered);
}

#[test]
fn float_directive_defaults_outside_i64_lower_consistently_for_integer_and_decimal_forms() {
    // Oracle: GraphQL specification section 3.13 / 2.9.2 (Float input coercion accepts
    // integer-form literals as Float values).
    let integer_form = r#"
        directive @bounds(
          aboveI64: Float = 9223372036854775808
          pow64: Float = 18446744073709551616
          negPow64: Float = -18446744073709551616
          listPow64: [Float!] = [18446744073709551616, -18446744073709551616]
        ) on FIELD_DEFINITION

        type Query {
          ok: Boolean
        }
    "#;
    let decimal_form = r#"
        directive @bounds(
          aboveI64: Float = 9223372036854775808.0
          pow64: Float = 18446744073709551616.0
          negPow64: Float = -18446744073709551616.0
          listPow64: [Float!] = [18446744073709551616.0, -18446744073709551616.0]
        ) on FIELD_DEFINITION

        type Query {
          ok: Boolean
        }
    "#;

    let integer_ir = lower(integer_form);
    let decimal_ir = lower(decimal_form);

    assert_eq!(
        integer_ir.directive_definitions,
        decimal_ir.directive_definitions
    );
    assert_eq!(
        to_canonical_json(&integer_ir).ok(),
        to_canonical_json(&decimal_ir).ok()
    );
    assert_eq!(
        compute_registry_hash(&integer_ir).ok(),
        compute_registry_hash(&decimal_ir).ok()
    );
    assert_eq!(
        integer_ir.directive_definitions[0].arguments[1].default_value,
        Some(json!(18446744073709551616.0_f64))
    );
}

#[test]
fn float_field_argument_and_input_field_defaults_outside_i64_lower_consistently() {
    // Oracle: GraphQL specification section 2.9.2 (Float input coercion applies to
    // field arguments and input object fields as well as directive arguments).
    let integer_form = r#"
        input RangeInput {
          max: Float = 18446744073709551616
        }

        type Query {
          within(limit: Float = 18446744073709551616, input: RangeInput): Boolean
        }
    "#;
    let decimal_form = r#"
        input RangeInput {
          max: Float = 18446744073709551616.0
        }

        type Query {
          within(limit: Float = 18446744073709551616.0, input: RangeInput): Boolean
        }
    "#;

    let integer_ir = lower(integer_form);
    let decimal_ir = lower(decimal_form);

    assert_eq!(integer_ir, decimal_ir);
}

#[test]
fn int_directive_default_retains_32_bit_range_check() {
    // Oracle: GraphQL specification section 3.5.1 (Int is a signed 32-bit integer).
    let outside_i32 =
        "directive @limit(n: Int = 2147483648) on FIELD_DEFINITION type Query { ok: Boolean }";
    let outside_i64 = "directive @limit(n: Int = 9223372036854775808) on FIELD_DEFINITION type Query { ok: Boolean }";

    for sdl in [outside_i32, outside_i64] {
        let message = lowering_refusal(sdl);
        assert!(
            message.contains("32-bit"),
            "expected 32-bit Int range error, got: {message}"
        );
    }
}

#[test]
fn float_directive_default_rejects_non_finite_integer_literal() {
    // Oracle: GraphQL Float is IEEE 754 double-precision; non-finite values are invalid.
    let overflow = format!(
        "directive @limit(n: Float = 1{}) on FIELD_DEFINITION type Query {{ ok: Boolean }}",
        "0".repeat(400)
    );
    let result = lower_schema_sdl(&overflow);
    assert!(
        matches!(result, Err(WesleyError::LoweringError { .. })),
        "expected LoweringError for non-finite Float default, got: {result:?}"
    );
}

const IN_RANGE_INTEGER_FORM: &str = r#"
    directive @d(x: Float = 1, z: Float = 0, l: [Float] = [1, 2]) on FIELD_DEFINITION
    input I { f: Float = 1 }
    type Query { q(a: Float = 1, i: I): Boolean }
"#;

fn directive_default(ir: &WesleyIR, argument: &str) -> Option<serde_json::Value> {
    ir.directive_definitions[0]
        .arguments
        .iter()
        .find(|candidate| candidate.name == argument)
        .and_then(|candidate| candidate.default_value.clone())
}

fn query_argument_default(ir: &WesleyIR) -> Option<serde_json::Value> {
    ir.types
        .iter()
        .find(|ty| ty.name == "Query")
        .and_then(|ty| ty.fields.iter().find(|field| field.name == "q"))
        .and_then(|field| field.arguments.iter().find(|arg| arg.name == "a"))
        .and_then(|arg| arg.default_value.clone())
}

fn input_field_default(ir: &WesleyIR) -> Option<serde_json::Value> {
    ir.types
        .iter()
        .find(|ty| ty.name == "I")
        .and_then(|ty| ty.fields.iter().find(|field| field.name == "f"))
        .and_then(|field| field.default_value.clone())
}

#[test]
fn float_defaults_in_integer_form_inside_i64_lower_as_floats_like_their_decimal_form() {
    // Oracle: GraphQL specification section 3.5.2 (an integer literal supplied for
    // a Float is a Float value) and the decision recorded in #1031: a Float default
    // lowers to a floating-point JSON number whatever its spelling.
    let decimal_form = r#"
        directive @d(x: Float = 1.0, z: Float = 0.0, l: [Float] = [1.0, 2.0]) on FIELD_DEFINITION
        input I { f: Float = 1.0 }
        type Query { q(a: Float = 1.0, i: I): Boolean }
    "#;

    let integer_ir = lower(IN_RANGE_INTEGER_FORM);
    let decimal_ir = lower(decimal_form);

    assert_eq!(directive_default(&integer_ir, "x"), Some(json!(1.0_f64)));
    assert_eq!(directive_default(&integer_ir, "z"), Some(json!(0.0_f64)));
    assert_eq!(directive_default(&integer_ir, "l"), Some(json!([1.0_f64, 2.0_f64])));
    assert_eq!(query_argument_default(&integer_ir), Some(json!(1.0_f64)));
    assert_eq!(input_field_default(&integer_ir), Some(json!(1.0_f64)));
    assert_eq!(integer_ir, decimal_ir);
    assert_eq!(
        compute_registry_hash(&integer_ir).ok(),
        compute_registry_hash(&decimal_ir).ok()
    );
    assert_eq!(
        normalize_schema_sdl(IN_RANGE_INTEGER_FORM).ok(),
        normalize_schema_sdl(decimal_form).ok()
    );
}
