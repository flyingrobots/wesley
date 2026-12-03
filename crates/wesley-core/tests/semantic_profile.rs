//! Consumer-owned sample through the public semantic lowering and wire APIs.

use std::cell::Cell;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;
use wesley_core::{
    DirectiveDefinition, Field, SemanticLoweringError, SemanticProfile, WesleyError, WesleyIR,
    compute_registry_hash, lower_schema_sdl, lower_schema_sdl_with_profile,
};
use wesley_ir::{SemanticIrV1, SemanticProfileId, SemanticShapeError};

const SAMPLE_SDL: &str = r#"
directive @sample_contract(required: Boolean!, pattern: String) on FIELD_DEFINITION
directive @unrecognized on FIELD_DEFINITION

type Sample {
  requiredNullable: String @sample_contract(required: true, pattern: "^[A-Z]\\.[0-9]{2}$")
  optionalNonNull: String! @sample_contract(required: false)
}
"#;

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Presence {
    Required,
    Optional,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchPattern {
    source: String,
    matching: String,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct FieldRule {
    presence: Presence,
    nullable: bool,
    pattern: Option<SearchPattern>,
}

type SampleModel = BTreeMap<String, FieldRule>;

#[derive(Debug, Error)]
enum SampleError {
    #[error("{field} uses unsupported annotation @{annotation}")]
    Unsupported { field: String, annotation: String },
    #[error("{field} uses unsupported argument '{argument}'")]
    UnsupportedArgument { field: String, argument: String },
    #[error("{field} argument 'pattern' expects a string")]
    PatternType { field: String },
    #[error("{field} has invalid pattern: {problem}")]
    Pattern { field: String, problem: String },
    #[error("{field} is missing its required presence rule")]
    MissingPresence { field: String },
}

struct SampleProfile {
    identity: SemanticProfileId,
    calls: Cell<u8>,
}

impl SampleProfile {
    fn new() -> Self {
        Self {
            identity: SemanticProfileId::try_from("sample.contract/v1".to_owned())
                .expect("fixture profile has a valid identity"),
            calls: Cell::new(0),
        }
    }
}

impl SemanticProfile for SampleProfile {
    type Model = SampleModel;
    type Error = SampleError;

    fn identity(&self) -> &SemanticProfileId {
        &self.identity
    }

    fn normalize(&self, ir: &WesleyIR) -> Result<Self::Model, Self::Error> {
        self.calls.set(self.calls.get().saturating_add(1));
        let declaration = ir
            .directive_definitions
            .iter()
            .find(|directive| directive.name == "sample_contract");
        ir.types
            .iter()
            .flat_map(|owner| owner.fields.iter().map(|field| (&owner.name, field)))
            .map(|(owner, field)| {
                let coordinate = format!("{owner}.{}", field.name);
                sample_rule(&coordinate, field, declaration).map(|rule| (coordinate, rule))
            })
            .collect()
    }
}

fn sample_rule(
    coordinate: &str,
    field: &Field,
    declaration: Option<&DirectiveDefinition>,
) -> Result<FieldRule, SampleError> {
    if let Some(annotation) = field
        .directives
        .keys()
        .find(|name| *name != "sample_contract")
    {
        return Err(SampleError::Unsupported {
            field: coordinate.to_owned(),
            annotation: annotation.clone(),
        });
    }
    let rule = field
        .directives
        .get("sample_contract")
        .and_then(Value::as_object)
        .ok_or_else(|| SampleError::MissingPresence {
            field: coordinate.to_owned(),
        })?;
    if let Some(argument) = rule
        .keys()
        .find(|name| !matches!(name.as_str(), "required" | "pattern"))
    {
        return Err(SampleError::UnsupportedArgument {
            field: coordinate.to_owned(),
            argument: argument.clone(),
        });
    }
    let presence = match rule.get("required").and_then(Value::as_bool) {
        Some(true) => Presence::Required,
        Some(false) => Presence::Optional,
        None => {
            return Err(SampleError::MissingPresence {
                field: coordinate.to_owned(),
            });
        }
    };
    let pattern = sample_pattern_argument(coordinate, rule, declaration)?;
    Ok(FieldRule {
        presence,
        nullable: field.r#type.nullable,
        pattern,
    })
}

fn sample_pattern_argument(
    coordinate: &str,
    rule: &serde_json::Map<String, Value>,
    declaration: Option<&DirectiveDefinition>,
) -> Result<Option<SearchPattern>, SampleError> {
    let parameter = declaration.and_then(|definition| {
        definition
            .arguments
            .iter()
            .find(|argument| argument.name == "pattern")
    });
    if parameter.is_some_and(|argument| argument.r#type.base != "String" || argument.r#type.is_list)
    {
        return Err(SampleError::PatternType {
            field: coordinate.to_owned(),
        });
    }
    rule.get("pattern")
        .or_else(|| parameter.and_then(|argument| argument.default_value.as_ref()))
        .map(|value| {
            let source = value.as_str().ok_or_else(|| SampleError::PatternType {
                field: coordinate.to_owned(),
            })?;
            sample_pattern(coordinate, source)
        })
        .transpose()
}

fn sample_pattern(coordinate: &str, source: &str) -> Result<SearchPattern, SampleError> {
    jsonschema::draft202012::new(&json!({ "type": "string", "pattern": source })).map_err(
        |error| SampleError::Pattern {
            field: coordinate.to_owned(),
            problem: error.to_string(),
        },
    )?;
    Ok(SearchPattern {
        source: source.to_owned(),
        matching: "json-schema-2020-12-pattern".to_owned(),
    })
}

#[test]
fn resolves_presence_independently_of_nullability_once() {
    let profile = SampleProfile::new();
    let envelope = lower_schema_sdl_with_profile(SAMPLE_SDL, &profile)
        .expect("well-formed annotated SDL yields a model");
    assert_eq!(
        profile.calls.get(),
        1,
        "one normalization per successful lowering"
    );
    let model = envelope
        .model_for(profile.identity())
        .expect("known profile");
    assert_eq!(
        serde_json::to_value(model).expect("sample model serializes"),
        json!({
            "Sample.optionalNonNull": { "presence": "optional", "nullable": false, "pattern": null },
            "Sample.requiredNullable": {
                "presence": "required",
                "nullable": true,
                "pattern": {
                    "source": r"^[A-Z]\.[0-9]{2}$",
                    "matching": "json-schema-2020-12-pattern"
                }
            }
        }),
        "specified wire presence and matching rule for both fields"
    );
}

#[test]
fn wraps_the_same_plain_shape_and_registry_hash() {
    let profile = SampleProfile::new();
    let envelope = lower_schema_sdl_with_profile(SAMPLE_SDL, &profile).expect("profile succeeds");
    let plain = lower_schema_sdl(SAMPLE_SDL).expect("ordinary GraphQL still lowers");
    assert_eq!(
        serde_json::to_vec(envelope.shape_ir()).expect("wrapped shape serializes"),
        serde_json::to_vec(&plain).expect("plain shape serializes")
    );
    assert_eq!(
        compute_registry_hash(envelope.shape_ir()).expect("wrapped shape hashes"),
        compute_registry_hash(&plain).expect("plain shape hashes")
    );
}

#[test]
fn publishes_one_versioned_model_consumable_from_json() {
    let profile = SampleProfile::new();
    let envelope = lower_schema_sdl_with_profile(SAMPLE_SDL, &profile).expect("profile succeeds");
    let bytes = serde_json::to_vec(&envelope).expect("envelope serializes");
    let document: Value =
        serde_json::from_slice(&bytes).expect("JSON target can read the envelope");
    let rust_target: SemanticIrV1<SampleModel> =
        serde_json::from_slice(&bytes).expect("Rust target can read the same envelope");
    assert_eq!(
        document.pointer("/apiVersion"),
        Some(&json!("wesley.semantic-ir/v1"))
    );
    assert_eq!(
        document.pointer("/profile"),
        Some(&json!("sample.contract/v1"))
    );
    assert_eq!(
        serde_json::to_value(
            rust_target
                .model_for(profile.identity())
                .expect("known profile")
        )
        .expect("typed model serializes"),
        document["model"],
        "both targets receive the same already resolved model"
    );
    let pattern = &document["model"]["Sample.requiredNullable"]["pattern"];
    let predicate = target_matcher(pattern);
    for (value, expected) in [("Q.23", true), ("Qx23", false), ("prefix Q.23", false)] {
        assert_eq!(
            predicate.is_valid(&json!(value)),
            expected,
            "matching {value:?}"
        );
    }
    let other_profile = SemanticProfileId::try_from("sample.contract/v2".to_owned())
        .expect("other model identity is also valid");
    assert_eq!(
        rust_target
            .model_for(&other_profile)
            .expect_err("incompatible profile refused")
            .found,
        *profile.identity()
    );
}

#[test]
fn names_the_field_of_an_unsupported_annotation() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace(
        "optionalNonNull: String!",
        "optionalNonNull: String! @unrecognized",
    );
    lower_schema_sdl(&source).expect("ordinary GraphQL accepts the declared opaque annotation");
    let error = lower_schema_sdl_with_profile(&source, &profile).expect_err("profile must refuse");
    assert!(matches!(
        error,
        SemanticLoweringError::Profile {
            source: SampleError::Unsupported { field, annotation },
            ..
        } if field == "Sample.optionalNonNull" && annotation == "unrecognized"
    ));
}

#[test]
fn names_the_field_of_an_invalid_pattern() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace(r"^[A-Z]\\.[0-9]{2}$", "[");
    lower_schema_sdl(&source).expect("ordinary GraphQL transports the pattern as opaque text");
    let error = lower_schema_sdl_with_profile(&source, &profile).expect_err("profile must refuse");
    assert!(matches!(
        error,
        SemanticLoweringError::Profile { source: SampleError::Pattern { field, .. }, .. }
        if field == "Sample.requiredNullable"
    ));
}

#[test]
fn invalid_graphql_never_reaches_the_profile() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace("required: true", r#"required: "yes""#);
    assert!(matches!(
        lower_schema_sdl_with_profile(&source, &profile),
        Err(SemanticLoweringError::Shape(_))
    ));
    assert_eq!(
        profile.calls.get(),
        0,
        "the profile sees only structurally valid SDL"
    );
}

fn envelope_schema_validator() -> jsonschema::Validator {
    let shape: Value = serde_json::from_str(include_str!("../../../schemas/ir.schema.json"))
        .expect("shape schema parses");
    let schema: Value = serde_json::from_str(include_str!(
        "../../../schemas/wesley-semantic-ir-v1.schema.json"
    ))
    .expect("semantic envelope schema parses");
    let registry = jsonschema::Registry::new()
        .add("https://wesley.dev/schemas/ir.schema.json", shape)
        .expect("known shape schema URI")
        .prepare()
        .expect("registered shape schema compiles");
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("the public envelope schema compiles with the published shape schema")
}

#[test]
fn refuses_unreadable_envelope_versions_and_profile_identities() {
    let profile = SampleProfile::new();
    let envelope = lower_schema_sdl_with_profile(SAMPLE_SDL, &profile).expect("profile succeeds");
    let document = serde_json::to_value(envelope).expect("envelope serializes");
    let validator = envelope_schema_validator();
    validator
        .validate(&document)
        .expect("successful lowering conforms to the public envelope");

    for (coordinate, value) in [
        ("/apiVersion", json!("wesley.semantic-ir/v2")),
        ("/shapeIr/version", json!("9.0.0")),
        ("/profile", json!("")),
        ("/profile", json!("sample contract/v1")),
        ("/profile", json!("sample.contract/v1\n")),
    ] {
        let mut invalid = document.clone();
        *invalid
            .pointer_mut(coordinate)
            .expect("fixture coordinate exists") = value;
        assert!(
            !validator.is_valid(&invalid),
            "schema rejects {coordinate}: {invalid}"
        );
        assert!(
            serde_json::from_value::<SemanticIrV1<SampleModel>>(invalid).is_err(),
            "Rust target rejects the same invalid {coordinate}"
        );
    }
}

#[test]
fn refuses_an_unsupported_shape_version_at_envelope_construction() {
    let profile = SampleProfile::new();
    let shape: WesleyIR = serde_json::from_value(json!({ "version": "9.0.0", "types": [] }))
        .expect("the plain reader leaves version checking to its caller");
    let error = SemanticIrV1::new(profile.identity.clone(), shape, json!({}))
        .expect_err("a profiled envelope must carry a supported shape version");
    assert!(matches!(
        error, SemanticShapeError::UnsupportedVersion { received } if received == "9.0.0"
    ));
}

#[test]
fn missing_model_is_refused_even_when_the_model_type_is_nullable() {
    let mut document = json!({
        "apiVersion": "wesley.semantic-ir/v1",
        "profile": "sample.contract/v1",
        "shapeIr": { "version": "1.0.0", "types": [] },
        "model": null
    });
    let validator = envelope_schema_validator();
    assert!(validator.is_valid(&document), "schema admits explicit null");
    let explicit: SemanticIrV1<Option<String>> =
        serde_json::from_value(document.clone()).expect("nullable model admits explicit null");
    assert_eq!(
        explicit
            .model_for(SampleProfile::new().identity())
            .expect("matching profile"),
        &None
    );
    document
        .as_object_mut()
        .expect("envelope object")
        .remove("model");
    assert!(!validator.is_valid(&document), "schema requires the member");
    assert!(
        serde_json::from_value::<SemanticIrV1<Option<String>>>(document).is_err(),
        "a missing model is distinct from an explicit null model"
    );
}

#[test]
fn embedded_enum_directives_require_shape_version_one_one() {
    let profile = SampleProfile::new();
    let shape = lower_schema_sdl("directive @tag on ENUM_VALUE\nenum Kind { VALUE @tag }")
        .expect("enum annotations lower to version 1.1.0");
    let mut document = serde_json::to_value(
        SemanticIrV1::new(profile.identity.clone(), shape.clone(), json!({}))
            .expect("shape version 1.1.0 can have enum annotations"),
    )
    .expect("envelope serializes");
    let validator = envelope_schema_validator();
    assert!(
        validator.is_valid(&document),
        "the schema admits version 1.1.0 directives"
    );
    serde_json::from_value::<SemanticIrV1<Value>>(document.clone()).expect("1.1.0 decodes");
    *document
        .pointer_mut("/shapeIr/version")
        .expect("shape version exists") = json!("1.0.0");
    assert!(
        !validator.is_valid(&document),
        "schema forbids directives under 1.0.0"
    );
    assert!(
        serde_json::from_value::<SemanticIrV1<Value>>(document.clone()).is_err(),
        "1.0.0 does not allow enum directives on the wire"
    );
    *document
        .pointer_mut("/shapeIr/enumValueDirectives")
        .expect("directives present") = json!({});
    assert!(
        !validator.is_valid(&document),
        "schema forbids an empty map too"
    );
    assert!(
        serde_json::from_value::<SemanticIrV1<Value>>(document).is_err(),
        "1.0.0 rejects even an explicitly empty enum directive map"
    );
    let mut wrong = shape;
    wrong.version = "1.0.0".to_owned();
    assert!(
        SemanticIrV1::new(profile.identity.clone(), wrong, json!({})).is_err(),
        "construction rejects the same version-dependent mismatch"
    );
}

#[test]
fn unresolved_field_type_never_reaches_the_profile() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace("optionalNonNull: String!", "optionalNonNull: Unresolved!");
    lower_schema_sdl(&source).expect("the plain lowerer keeps the original reference behavior");
    let error =
        lower_schema_sdl_with_profile(&source, &profile).expect_err("unresolved shape is refused");
    assert!(matches!(
        error,
        SemanticLoweringError::Shape(WesleyError::LoweringError { message, .. })
        if message.contains("Sample.optionalNonNull") && message.contains("Unresolved")
    ));
    assert_eq!(profile.calls.get(), 0);
}

#[test]
fn declared_arguments_outside_the_profile_contract_are_not_ignored() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL
        .replace("pattern: String)", "pattern: String, future: Boolean)")
        .replace("required: false)", "required: false, future: true)");
    lower_schema_sdl(&source).expect("structural lowering follows the caller's declared arguments");
    let error = lower_schema_sdl_with_profile(&source, &profile)
        .expect_err("the profile must refuse its unknown argument");
    assert!(error.to_string().contains("Sample.optionalNonNull"));
    assert!(error.to_string().contains("future"));
}

#[test]
fn declared_pattern_with_the_wrong_profile_type_is_not_ignored() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL
        .replace("pattern: String", "pattern: Int")
        .replace(r#""^[A-Z]\\.[0-9]{2}$""#, "42");
    lower_schema_sdl(&source).expect("structural lowering accepts an Int declared in SDL");
    let error = lower_schema_sdl_with_profile(&source, &profile)
        .expect_err("the profile must require a pattern string");
    assert!(error.to_string().contains("Sample.requiredNullable"));
    assert!(error.to_string().contains("pattern"));
}

fn target_matcher(pattern: &Value) -> jsonschema::Validator {
    match pattern.get("matching").and_then(Value::as_str) {
        Some("json-schema-2020-12-pattern") => {
            jsonschema::draft202012::new(&json!({ "type": "string", "pattern": pattern["source"] }))
                .expect("decoded JSON Schema pattern compiles")
        }
        other => panic!("target does not implement pattern matching mode {other:?}"),
    }
}

#[test]
fn preserves_unanchored_search_as_distinct_from_whole_string_matching() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace(r"^[A-Z]\\.[0-9]{2}$", r"[A-Z]\\.[0-9]{2}");
    let envelope =
        lower_schema_sdl_with_profile(&source, &profile).expect("profile accepts search pattern");
    let model = serde_json::to_value(envelope).expect("envelope serializes");
    let matcher = target_matcher(&model["model"]["Sample.requiredNullable"]["pattern"]);
    for (value, expected) in [("prefix Q.23 suffix", true), ("prefix Qx23 suffix", false)] {
        assert_eq!(
            matcher.is_valid(&json!(value)),
            expected,
            "search matching {value:?}"
        );
    }
}

#[test]
fn enum_pattern_literal_cannot_masquerade_as_a_profile_string() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL
        .replace(
            "directive @sample_contract",
            "enum PatternKind { PREFIX }\ndirective @sample_contract",
        )
        .replace("pattern: String", "pattern: PatternKind")
        .replace(r#""^[A-Z]\\.[0-9]{2}$""#, "PREFIX");
    lower_schema_sdl(&source).expect("plain lowering accepts the declared enum");
    let error = lower_schema_sdl_with_profile(&source, &profile)
        .expect_err("the compiled enum cannot count as a String pattern argument");
    assert!(matches!(
        error,
        SemanticLoweringError::Profile { source: SampleError::PatternType { field }, .. }
        if field == "Sample.requiredNullable"
    ));
}

#[test]
fn a_declared_string_pattern_default_is_not_silently_dropped() {
    let profile = SampleProfile::new();
    let source = SAMPLE_SDL.replace("pattern: String)", r#"pattern: String = "Q")"#);
    let envelope =
        lower_schema_sdl_with_profile(&source, &profile).expect("string default is valid");
    let model = serde_json::to_value(envelope).expect("envelope serializes");
    assert_eq!(
        model.pointer("/model/Sample.optionalNonNull/pattern/source"),
        Some(&json!("Q")),
        "an omitted pattern uses the declared pattern default"
    );
}
