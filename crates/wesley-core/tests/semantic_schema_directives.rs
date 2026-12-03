//! Small specified-behavior tests through the public semantic profile API.

use serde_json::{Value, json};
use thiserror::Error;
use wesley_core::{
    DirectiveApplication, SemanticLoweringError, SemanticProfile, WesleyIR, compute_registry_hash,
    lower_schema_sdl, lower_schema_sdl_with_profile,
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

impl SemanticProfile for Profile {
    type Model = Vec<DirectiveApplication>;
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
        schema_directives: &[DirectiveApplication],
    ) -> Result<Self::Model, Self::Error> {
        match (&self.policy, schema_directives.first()) {
            (Policy::Reject, Some(application)) => {
                Err(UnsupportedAnnotation(application.name.clone()))
            }
            _ => Ok(schema_directives.to_vec()),
        }
    }
}

#[test]
fn records_schema_applications_and_arguments_in_source_order() {
    let source = format!(
        r#"{DECLARATIONS}
        extend schema @mark(rank: 1, label: "first")
        schema @mark(rank: 2, label: "second") @flag {{ query: Query }}
        extend schema @mark(rank: 3, label: "third")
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
            { "name": "mark", "arguments": { "rank": 1, "label": "first" } },
            { "name": "mark", "arguments": { "rank": 2, "label": "second" } },
            { "name": "flag", "arguments": {} },
            { "name": "mark", "arguments": { "rank": 3, "label": "third" } },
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
fn schema_annotations_do_not_change_the_existing_shape_or_registry_hash() {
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
    let oracle: Value = serde_json::to_value(&plain).expect("existing shape serializes");
    assert_eq!(
        serde_json::to_value(&decorated).expect("decorated shape serializes"),
        oracle
    );
    assert_eq!(
        serde_json::to_value(envelope.shape_ir()).expect("envelope shape serializes"),
        oracle
    );
    assert_eq!(
        compute_registry_hash(envelope.shape_ir()).expect("profile shape hashes"),
        compute_registry_hash(&plain).expect("existing shape hashes"),
    );
}
