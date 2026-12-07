//! Small specified-behavior tests through the public semantic profile API.

use serde_json::{Value, json};
use thiserror::Error;
use wesley_core::{
    SchemaDirectiveApplication, SemanticLoweringError, SemanticProfile, WesleyIR,
    compute_registry_hash, lower_schema_sdl, lower_schema_sdl_with_profile,
};
use wesley_ir::SemanticProfileId;

const DECLARATIONS: &str = "
    directive @mark(rank: Int!, label: String!) repeatable on SCHEMA
    directive @flag on SCHEMA
    type Query { value: String }
";

#[derive(Debug, Error)]
#[error("unsupported schema annotation @{0}")]
struct UnsupportedAnnotation(String);

enum Policy {
    Record,
    Reject,
}

struct Profile {
    identity: SemanticProfileId,
    policy: Policy,
}

impl Profile {
    fn new(policy: Policy) -> Self {
        Self {
            identity: SemanticProfileId::try_from("sample.schema/v1".to_owned())
                .expect("valid fixture profile ID"),
            policy,
        }
    }
}

type Applications = Vec<(String, Vec<(String, String)>)>;

impl SemanticProfile for Profile {
    type Model = Applications;
    type Error = UnsupportedAnnotation;

    fn identity(&self) -> &SemanticProfileId {
        &self.identity
    }

    fn normalize(&self, _: &WesleyIR) -> Result<Self::Model, Self::Error> {
        Ok(Vec::new())
    }

    fn normalize_schema(
        &self,
        _: &WesleyIR,
        schema_directives: &[SchemaDirectiveApplication],
    ) -> Result<Self::Model, Self::Error> {
        match (&self.policy, schema_directives.first()) {
            (Policy::Reject, Some(application)) => {
                Err(UnsupportedAnnotation(application.name().to_owned()))
            }
            _ => Ok(schema_directives
                .iter()
                .map(|application| {
                    let arguments = application
                        .arguments()
                        .iter()
                        .map(|argument| {
                            (
                                argument.name().to_owned(),
                                argument.literal_sdl().to_owned(),
                            )
                        })
                        .collect();
                    (application.name().to_owned(), arguments)
                })
                .collect()),
        }
    }
}

#[test]
fn records_schema_applications_and_arguments_in_source_order() {
    let source = format!(
        r#"{DECLARATIONS}
        extend schema @mark(rank: 1, label: "first")
        schema @mark(label: "second", rank: 2) @flag @mark(rank: 3, label: "third") {{ query: Query }}
        extend schema @mark(rank: 4, label: "fourth")
        "#,
    );
    let profile = Profile::new(Policy::Record);
    let envelope = lower_schema_sdl_with_profile(&source, &profile)
        .expect("schema directives lower with the profile");
    let model = envelope
        .model_for(profile.identity())
        .expect("known profile");
    assert_eq!(
        serde_json::to_value(model).expect("model is serializable"),
        json!([
            ["mark", [["rank", "1"], ["label", "\"first\""]]],
            ["mark", [["label", "\"second\""], ["rank", "2"]]],
            ["flag", []],
            ["mark", [["rank", "3"], ["label", "\"third\""]]],
            ["mark", [["rank", "4"], ["label", "\"fourth\""]]],
        ]),
        "the profile receives each application at its position in the SDL"
    );
}

fn expect_profile_refusal(source: &str, name: &str) {
    let _plain = lower_schema_sdl(source).expect("plain lowering accepts the application");
    let profile = Profile::new(Policy::Reject);
    let result = lower_schema_sdl_with_profile(source, &profile);
    assert!(
        matches!(
            result,
            Err(SemanticLoweringError::Profile { ref profile, source: UnsupportedAnnotation(ref observed) })
            if observed == name && profile.as_str() == "sample.schema/v1"
        ),
        "expected the profile's @{name} refusal and no semantic envelope, got {result:?}"
    );
}

#[test]
fn a_profile_can_refuse_a_declared_directive_on_the_schema_definition() {
    expect_profile_refusal(
        &format!("{DECLARATIONS} schema @flag {{ query: Query }}"),
        "flag",
    );
}

#[test]
fn a_profile_can_refuse_an_unsupported_annotation_on_a_schema_extension() {
    expect_profile_refusal(
        &format!("{DECLARATIONS} extend schema @wesley_ignored"),
        "wesley_ignored",
    );
}

const CUSTOM_SCALAR_SDL: &str = "
    scalar BigNumber
    directive @large(value: BigNumber!) on SCHEMA
    schema @large(value: 9223372036854775808) { query: Query }
    type Query { value: String }
";

struct LegacyProfile(SemanticProfileId);

impl SemanticProfile for LegacyProfile {
    type Model = ();
    type Error = UnsupportedAnnotation;

    fn identity(&self) -> &SemanticProfileId {
        &self.0
    }

    fn normalize(&self, _: &WesleyIR) -> Result<Self::Model, Self::Error> {
        Ok(())
    }
}

#[test]
fn a_legacy_profile_can_normalize_a_schema_with_a_large_custom_scalar_argument() {
    let profile = LegacyProfile(
        SemanticProfileId::try_from("sample.legacy/v1".to_owned()).expect("valid fixture ID"),
    );
    lower_schema_sdl_with_profile(CUSTOM_SCALAR_SDL, &profile)
        .expect("the application does not interrupt a legacy profile");
}

#[test]
fn a_profile_can_refuse_an_annotation_with_a_large_custom_scalar_argument() {
    expect_profile_refusal(CUSTOM_SCALAR_SDL, "large");
}

#[test]
fn a_profile_receives_the_exact_custom_scalar_literal() {
    let profile = Profile::new(Policy::Record);
    let envelope = lower_schema_sdl_with_profile(CUSTOM_SCALAR_SDL, &profile)
        .expect("custom scalar arguments lower without narrowing");
    let model = envelope
        .model_for(profile.identity())
        .expect("known profile");
    assert_eq!(
        serde_json::to_value(model).expect("model is serializable"),
        json!([["large", [["value", "9223372036854775808"]]]]),
        "the profile receives the complete SDL integer literal",
    );
}

#[test]
fn a_profile_receives_no_applications_for_an_unannotated_schema() {
    let profile = Profile::new(Policy::Record);
    let envelope =
        lower_schema_sdl_with_profile(DECLARATIONS, &profile).expect("unannotated schema lowers");
    let model = envelope
        .model_for(profile.identity())
        .expect("known profile");
    assert!(
        model.is_empty(),
        "no SDL application supplies an annotation"
    );
}

#[test]
fn schema_annotations_preserve_existing_types_and_match_profile_shape() {
    let plain_source = format!("{DECLARATIONS} schema {{ query: Query }}");
    let source = format!(
        r#"{DECLARATIONS} schema @flag {{ query: Query }}
        extend schema @mark(rank: 1, label: "one")"#,
    );
    let plain = lower_schema_sdl(&plain_source).expect("unannotated schema lowers");
    let decorated = lower_schema_sdl(&source).expect("annotated schema lowers");
    let profile = Profile::new(Policy::Record);
    let envelope = lower_schema_sdl_with_profile(&source, &profile)
        .expect("annotated schema lowers with profile");
    let decorated_json: Value =
        serde_json::to_value(&decorated).expect("decorated shape serializes");
    assert_eq!(
        serde_json::to_value(envelope.shape_ir()).expect("envelope shape serializes"),
        decorated_json
    );
    assert_eq!(
        compute_registry_hash(envelope.shape_ir()).expect("profile shape hashes"),
        compute_registry_hash(&decorated).expect("decorated shape hashes"),
    );
    assert!(plain.schema_directives.is_empty());
    assert_eq!(decorated.version, plain.version);
    assert_eq!(decorated.types, plain.types);
    assert_eq!(decorated.directive_definitions, plain.directive_definitions);
    assert_eq!(decorated.enum_value_directives, plain.enum_value_directives);
    assert_eq!(
        decorated_json["schemaDirectives"],
        json!({ "flag": true, "mark": { "rank": 1, "label": "one" } })
    );
}
