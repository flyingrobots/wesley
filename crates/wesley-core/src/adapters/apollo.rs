//! Apollo Parser implementation of the LoweringPort.

use crate::domain::error::WesleyError;
use crate::domain::ir::{
    TypeReference, WesleyIR, compute_content_hash, compute_content_hash_bytes,
    compute_registry_hash, to_canonical_json,
};
use crate::domain::normalized_schema_definition::SchemaDefinition;
use crate::domain::normalized_sdl::{DirectiveArgumentTypes, render_normalized_sdl};
use crate::domain::operation_artifact::{
    CompiledOperation, IdentityRequirement, OPERATION_REQUIREMENTS_ARTIFACT_CODEC,
    OperationArtifact, OperationRegistrationDescriptor, OperationRequirements,
    OperationRequirementsArtifact,
};
use crate::domain::schema_delta::{DiffProfile, SchemaDelta, diff_schema_ir_with_profile};
use crate::domain::schema_directive::SchemaDirectiveApplication;
#[cfg(feature = "resilience")]
use crate::ports::lowering::LoweringPort;
use apollo_parser::{Error as ApolloParserError, Parser, cst};
#[cfg(feature = "resilience")]
use async_trait::async_trait;

mod argument_bindings;
mod argument_validation;
mod codec_shapes;
mod directive_application;
mod directive_definitions;
mod directive_literal;
mod directive_records;
mod directive_usage;
mod enum_values;
mod executable_value;
mod operation_document;
pub(crate) mod profile_source;
mod schema_directive_spelling;
mod schema_directives;
mod schema_fields;
mod schema_index;
mod schema_roots;
mod schema_types;
mod selection_coordinates;
mod selection_validation;

pub use operation_document::{extract_operation_directive_args, resolve_operation_selections};
pub use schema_roots::list_schema_operations_sdl;
pub use selection_coordinates::{
    SelectionInput, SelectionResolutionError, resolve_operation_selections_with_schema,
    resolve_operation_selections_with_schema_input,
};

use argument_bindings::{
    root_argument_bindings, selection_argument_bindings, variable_definition_types,
};
use codec_shapes::{payload_codec_shape, variable_codec_shape};
use directive_records::directive_records_for_operation;
use operation_document::{
    operation_kind, parse_operation_document, schema_operation_for_selected_field,
    selected_root_field,
};
use schema_directive_spelling::schema_directive_spellings;
use schema_directives::directive_value_to_json;
use schema_fields::{argument_parts_from_input_value, type_reference_from_type};
use schema_index::SchemaIndex;
use schema_roots::{extract_root_types, schema_definition_form};
use schema_types::TypeBuildAccumulator;
use selection_validation::{
    reject_operation_artifact_unsupported_schema_features,
    reject_operation_artifact_variable_defaults, validate_operation_artifact_executable_selection,
};

/// Adapter that uses `apollo-parser` to lower SDL to IR.
pub struct ApolloLoweringAdapter {
    _max_retries: usize,
}

impl ApolloLoweringAdapter {
    /// Creates a new adapter.
    pub fn new(max_retries: usize) -> Self {
        Self {
            _max_retries: max_retries,
        }
    }
}

#[cfg(feature = "resilience")]
#[async_trait]
impl LoweringPort for ApolloLoweringAdapter {
    async fn lower_sdl(&self, sdl: &str) -> Result<WesleyIR, WesleyError> {
        self.parse_and_lower(sdl)
    }
}

/// Lowers GraphQL SDL into the Wesley L1 IR using the Apollo parser adapter.
///
/// # Errors
///
/// Returns a parse error for malformed SDL or a lowering error when a declaration cannot
/// be represented in the IR, for example when a non-repeatable directive is applied twice,
/// when a document contains more than one `schema` definition, or when a `schema`
/// definition lists no root operation type.
pub fn lower_schema_sdl(sdl: &str) -> Result<WesleyIR, WesleyError> {
    ApolloLoweringAdapter::new(0).parse_and_lower(sdl)
}

pub(crate) fn lower_schema_and_directives(
    sdl: &str,
) -> Result<(WesleyIR, Vec<SchemaDirectiveApplication>), WesleyError> {
    let document = parse_document(sdl)?;
    let shape = ApolloLoweringAdapter::new(0).lower_document(&document)?;
    let directives = schema_directives::schema_directive_applications(&document)?;
    Ok((shape, directives))
}

/// Renders GraphQL SDL as a deterministic Rust-core semantic view.
///
/// The schema's own definition is part of that view. Its description, its
/// schema-level directives and its operation root bindings are kept, whether
/// they were written on `schema` or on `extend schema`. Root bindings that
/// equal the implicit defaults (`Query`, `Mutation` and `Subscription`, for the
/// object types of those names the document declares) are not written when the
/// schema has no description, so a schema that binds its roots explicitly to
/// the defaults and one that leaves them implicit normalize to the same text.
/// Any other set of roots, or a description, is written as one `schema`
/// definition that lists every root the schema has. Schema-level directives go
/// on that definition, or on one `extend schema` line when the roots are implicit
/// and there is no description. The description is spelled
/// so that it reads back with the same value. The arguments of schema-level
/// directives are written from the source literals, so an enum name, a string
/// and an integer keep their kind; float literals take their binary64 value.
///
/// # Errors
///
/// Propagates the parse and lowering errors from [`lower_schema_sdl`], including a
/// lowering error in the `schema` area for a document with more than one `schema`
/// definition or with a `schema` definition that lists no root operation type. Rendering
/// begins only after the schema has lowered successfully. Also returns a lowering error
/// in the `directive` area when a schema-level directive repeats an argument name, when
/// an object literal in one of its arguments repeats a field name, or when such an
/// argument nests lists and objects more than 64 levels deep.
pub fn normalize_schema_sdl(sdl: &str) -> Result<String, WesleyError> {
    let document = parse_document(sdl)?;
    let ir = ApolloLoweringAdapter::new(0).lower_document(&document)?;
    let schema_definition = SchemaDefinition {
        form: schema_definition_form(&document)?,
        directives: schema_directive_spellings(&document)?,
    };
    let directive_argument_types = ir
        .directive_definitions
        .iter()
        .map(|definition| {
            let arguments = definition
                .arguments
                .iter()
                .map(|argument| (argument.name.clone(), argument.r#type.clone()))
                .collect();
            (definition.name.clone(), arguments)
        })
        .collect::<DirectiveArgumentTypes>();

    Ok(render_normalized_sdl(
        &ir,
        &directive_argument_types,
        &schema_definition,
    ))
}

/// Computes the structural L1 delta between two GraphQL SDL documents.
///
/// # Errors
///
/// Returns the parse or lowering error from the first invalid input. The old schema is
/// lowered before the new schema.
pub fn diff_schema_sdl(old_sdl: &str, new_sdl: &str) -> Result<SchemaDelta, WesleyError> {
    diff_schema_sdl_with_profile(old_sdl, new_sdl, DiffProfile::Graphql)
}

/// Computes the structural L1 delta between two GraphQL SDL documents under a compatibility profile.
///
/// # Errors
///
/// Returns the parse or lowering error from the first invalid input. The old schema is
/// lowered before the new schema.
pub fn diff_schema_sdl_with_profile(
    old_sdl: &str,
    new_sdl: &str,
    profile: DiffProfile,
) -> Result<SchemaDelta, WesleyError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let old_ir = adapter.parse_and_lower(old_sdl)?;
    let new_ir = adapter.parse_and_lower(new_sdl)?;

    Ok(diff_schema_ir_with_profile(&old_ir, &new_ir, profile))
}

/// Verifies each root (`OBJECT`) type's declared version directive against the
/// SemVer bump required by `profile`.
///
/// # Errors
///
/// Returns a parse/lowering error if either SDL is invalid, or a lowering error
/// wrapping [`crate::VersionCheckError`] when version extraction or validation fails.
pub fn check_schema_sdl_versions(
    old_sdl: &str,
    new_sdl: &str,
    profile: DiffProfile,
    directive_name: &str,
) -> Result<crate::SchemaVersionCheck, WesleyError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let old_ir = adapter.parse_and_lower(old_sdl)?;
    let new_ir = adapter.parse_and_lower(new_sdl)?;

    crate::check_schema_versions(&old_ir, &new_ir, profile, directive_name).map_err(|error| {
        WesleyError::LoweringError {
            message: error.to_string(),
            area: "version-check".to_string(),
        }
    })
}

fn description_from(description: Option<cst::Description>) -> Option<String> {
    description
        .and_then(|description| description.string_value())
        .map(String::from)
}

fn lowering_error_value(area: &str, message: String) -> WesleyError {
    WesleyError::LoweringError {
        message,
        area: area.to_string(),
    }
}

fn parse_document(source: &str) -> Result<cst::Document, WesleyError> {
    let tree = Parser::new(source).parse();
    if let Some(error) = tree.errors().next() {
        return Err(parse_error_from_apollo(source, error));
    }
    Ok(tree.document())
}

fn parse_error_from_apollo(sdl: &str, error: &ApolloParserError) -> WesleyError {
    let (line, column) = source_location_for_byte_index(sdl, error.index());
    WesleyError::ParseError {
        message: error.message().to_string(),
        line: Some(line),
        column: Some(column),
    }
}

fn source_location_for_byte_index(source: &str, index: usize) -> (u32, u32) {
    let mut line = 1;
    let mut column = 1;

    for (byte_index, character) in source.char_indices() {
        if byte_index >= index {
            break;
        }
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }

    (line, column)
}

/// Compiles runtime-provided SDL plus one GraphQL operation into an operation artifact.
///
/// This is a compiler-only entry point. It validates and inspects the declared
/// operation shape, but it does not execute the operation or grant authority.
///
/// # Errors
///
/// Returns an error if the schema cannot be lowered, the requested operation cannot be
/// selected, or its root field, selections, arguments or variable bindings cannot be
/// compiled against the schema. Unsupported schema or operation features and failures
/// encoding the artifact identities also return errors.
pub fn compile_operation_artifact(
    sdl: &str,
    operation_source: &str,
    selected_operation: Option<&str>,
) -> Result<OperationArtifact, WesleyError> {
    let adapter = ApolloLoweringAdapter::new(0);
    let ir = adapter.parse_and_lower(sdl)?;
    let schema_id = compute_registry_hash(&ir).map_err(|err| {
        lowering_error_value(
            "operation artifact",
            format!("Failed to compute schema identity: {err}"),
        )
    })?;
    let schema = SchemaIndex::new(&ir);
    reject_operation_artifact_unsupported_schema_features(&ir)?;
    let root_types = extract_root_types(sdl)?;
    let schema_operations = list_schema_operations_sdl(sdl)?;

    let parsed = parse_operation_document(operation_source)?;
    let op = parsed.selected_operation(selected_operation)?;
    let kind = operation_kind(op)?;
    let root_type = root_types.root_for_operation(op)?;
    let root_field = selected_root_field(op)?;
    let root_field_name = required_name(root_field.name(), "Root field selection missing name")?;
    let schema_operation =
        schema_operation_for_selected_field(&schema_operations, kind, &root_field_name)?;
    reject_operation_artifact_variable_defaults(op)?;
    let variable_types = variable_definition_types(op)?;
    validate_operation_artifact_executable_selection(
        &root_field,
        root_type,
        &schema,
        &parsed.fragments,
    )?;
    let root_arguments =
        root_argument_bindings(&root_field, schema_operation, &variable_types, &schema)?;
    let selection_arguments = selection_argument_bindings(
        &root_field,
        &schema_operation.result_type,
        &schema,
        &parsed.fragments,
        &variable_types,
    )?;

    let operation_name = op.name().map(|name| name.text().to_string());
    let directives =
        directive_records_for_operation(op, root_type, &root_field, &schema, &parsed.fragments)?;
    let variable_shape = variable_codec_shape(op, schema_operation)?;
    let payload_shape = payload_codec_shape(
        &root_field,
        &schema_operation.result_type,
        &schema,
        &parsed.fragments,
    )?;

    let identity_seed = serde_json::json!({
        "kind": kind,
        "name": operation_name,
        "rootArguments": root_arguments,
        "rootField": root_field_name,
        "schemaId": schema_id,
        "selectionArguments": selection_arguments,
        "variableShape": variable_shape,
        "payloadShape": payload_shape,
        "directives": directives,
    });
    let operation_id = stable_json_hash(&identity_seed, "operation identity")?;
    let requirements = operation_requirements();
    let requirements_artifact = canonical_requirements_artifact(&serde_json::json!({
        "requirements": &requirements,
    }))?;
    let requirements_digest = requirements_artifact.digest.clone();
    let artifact_hash = stable_json_hash(
        &serde_json::json!({
            "directives": &directives,
            "operationId": &operation_id,
            "payloadShape": &payload_shape,
            "requirementsArtifact": {
                "codec": &requirements_artifact.codec,
                "digest": &requirements_artifact.digest,
            },
            "schemaId": &schema_id,
            "variableShape": &variable_shape,
        }),
        "operation artifact hash",
    )?;
    let artifact_id = artifact_hash.clone();
    let registration = OperationRegistrationDescriptor {
        artifact_id: artifact_id.clone(),
        artifact_hash: artifact_hash.clone(),
        schema_id: schema_id.clone(),
        operation_id: operation_id.clone(),
        requirements_digest: requirements_digest.clone(),
    };

    Ok(OperationArtifact {
        artifact_id,
        artifact_hash,
        schema_id,
        requirements_digest,
        requirements_artifact,
        operation: CompiledOperation {
            operation_id,
            name: operation_name,
            kind,
            root_field: root_field_name,
            root_arguments,
            selection_arguments,
            variable_shape,
            payload_shape,
            directives,
        },
        requirements,
        registration,
    })
}

/// Compiles runtime-provided SDL plus one GraphQL operation into a registration descriptor.
///
/// This returns a descriptor an external target can compare against the full
/// artifact before storing or importing compiler-produced evidence.
///
/// # Errors
///
/// Propagates the schema, operation selection, validation and encoding errors from
/// [`compile_operation_artifact`].
pub fn compile_operation_artifact_registration(
    sdl: &str,
    operation_source: &str,
    selected_operation: Option<&str>,
) -> Result<OperationRegistrationDescriptor, WesleyError> {
    Ok(compile_operation_artifact(sdl, operation_source, selected_operation)?.registration)
}

fn is_builtin_scalar(name: &str) -> bool {
    matches!(name, "ID" | "String" | "Int" | "Float" | "Boolean")
}

fn response_field_name(field: &cst::Field) -> Result<String, WesleyError> {
    field
        .alias()
        .and_then(|alias| alias.name())
        .or_else(|| field.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Field selection missing response name".into()))
}

/// What every compiled operation requires. Core derives no permissions or forbidden resources
/// from directives; a consumer that gives a directive such meaning reads the directive record.
fn operation_requirements() -> OperationRequirements {
    OperationRequirements {
        identity: IdentityRequirement {
            required: true,
            accepted_principal_kinds: Vec::new(),
        },
        required_permissions: Vec::new(),
        forbidden_resources: Vec::new(),
    }
}

fn is_list_type(type_ref: &TypeReference) -> bool {
    type_ref.is_list || !type_ref.list_wrappers.is_empty()
}

fn stable_json_hash<T: serde::Serialize>(value: &T, area: &str) -> Result<String, WesleyError> {
    let canonical = stable_json_string(value, area)?;
    Ok(compute_content_hash(&canonical))
}

fn canonical_requirements_artifact<T: serde::Serialize>(
    value: &T,
) -> Result<OperationRequirementsArtifact, WesleyError> {
    let canonical = stable_json_string(value, "operation artifact requirements artifact")?;
    let bytes = canonical.into_bytes();
    let digest = compute_content_hash_bytes(&bytes);

    Ok(OperationRequirementsArtifact {
        digest,
        codec: OPERATION_REQUIREMENTS_ARTIFACT_CODEC.to_string(),
        bytes,
    })
}

fn stable_json_string<T: serde::Serialize>(value: &T, area: &str) -> Result<String, WesleyError> {
    to_canonical_json(value)
        .map_err(|err| lowering_error_value(area, format!("Failed to serialize JSON: {err}")))
}

fn push_unique(values: &mut Vec<String>, value: String) {
    if !values.contains(&value) {
        values.push(value);
    }
}

fn fragment_name(fragment: &cst::FragmentDefinition) -> Result<String, WesleyError> {
    fragment
        .fragment_name()
        .and_then(|fragment_name| fragment_name.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value("Fragment definition missing name".to_string()))
}

fn fragment_type_condition(fragment: &cst::FragmentDefinition) -> Result<String, WesleyError> {
    let type_condition = fragment.type_condition().ok_or_else(|| {
        operation_error_value("Fragment definition missing type condition".to_string())
    })?;
    named_type_name(
        type_condition.named_type(),
        "Fragment definition missing type condition",
    )
}

fn validate_fragment_type_condition(
    parent_type: &str,
    condition_type: &str,
    schema: &SchemaIndex<'_>,
    context: &str,
) -> Result<(), WesleyError> {
    let parent_possible = schema.possible_runtime_types(parent_type)?;
    let condition_possible = schema.possible_runtime_types(condition_type)?;

    if parent_possible.is_disjoint(&condition_possible) {
        return operation_error(format!(
            "Fragment '{context}' type condition '{condition_type}' cannot apply to parent type '{parent_type}'"
        ));
    }

    Ok(())
}

fn named_type_name(name: Option<cst::NamedType>, message: &str) -> Result<String, WesleyError> {
    name.and_then(|named_type| named_type.name())
        .map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value(message.to_string()))
}

fn required_name(name: Option<cst::Name>, message: &str) -> Result<String, WesleyError> {
    name.map(|name| name.text().to_string())
        .ok_or_else(|| operation_error_value(message.to_string()))
}

fn operation_error<T>(message: String) -> Result<T, WesleyError> {
    Err(operation_error_value(message))
}

fn operation_error_value(message: String) -> WesleyError {
    WesleyError::LoweringError {
        message,
        area: "operation".to_string(),
    }
}
