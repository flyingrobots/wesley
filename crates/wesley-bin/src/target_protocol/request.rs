//! `wesley.target-request/v1` envelope construction and serialization.

use crate::target_protocol::TargetProtocolError;
use crate::target_protocol::path_safety::{
    is_no_nul_non_empty, is_path_safe_name, is_valid_sha256_digest,
    normalize_workspace_relative_path,
};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use wesley_core::{SchemaOperation, WesleyIR, compute_registry_hash};

/// Wire `apiVersion` for `wesley.target-request/v1`.
pub const TARGET_REQUEST_API_VERSION: &str = "wesley.target-request/v1";

/// Wire `apiVersion` for embedded L1 IR payloads in `wesley.target-request/v1`.
pub const TARGET_IR_API_VERSION: &str = "wesley.l1-ir/v1";

/// Wire `apiVersion` for embedded schema operations in `wesley.target-request/v1`.
pub const TARGET_OPERATIONS_API_VERSION: &str = "wesley.schema-operations/v1";

/// Capability policy granted to an external target process in v1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CapabilityPolicy {
    /// Capability is denied by the host.
    Denied,
}

/// Unvalidated schema identity inputs for [`TargetRequestV1::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRequestSchemaInput {
    /// Path-safe schema identifier.
    pub id: String,
    /// Workspace-relative path to the schema file.
    pub path: String,
    /// `sha256:<64 lowercase hex>` digest of the lowered schema.
    pub hash: String,
}

impl TargetRequestSchemaInput {
    /// Builds schema identity inputs by computing the registry hash of `ir`.
    ///
    /// Performs no I/O. Allocates in proportion to the IR size while hashing.
    ///
    /// # Errors
    ///
    /// Returns [`TargetProtocolError::Json`] if registry hash serialization fails.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn from_ir(
        id: impl Into<String>,
        path: impl Into<String>,
        ir: &WesleyIR,
    ) -> Result<Self, TargetProtocolError> {
        let digest = compute_registry_hash(ir).map_err(|source| TargetProtocolError::Json {
            context: "schema registry hash",
            source,
        })?;
        Ok(Self {
            id: id.into(),
            path: path.into(),
            hash: format!("sha256:{digest}"),
        })
    }
}

/// Unvalidated target metadata inputs for [`TargetRequestV1::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetRequestTargetInput {
    /// Path-safe target name.
    pub name: String,
    /// Optional non-empty NUL-free module identifier.
    pub module: Option<String>,
    /// Workspace-relative output directory.
    pub output_dir: String,
}

/// Unvalidated capability context inputs for [`TargetRequestV1::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetCapabilityContextInput {
    /// Non-empty, unique list of workspace-relative output directories.
    pub allowed_output_dirs: Vec<String>,
    /// Non-empty NUL-free staging output root path.
    pub staging_output_root: String,
}

/// Unvalidated inputs for constructing a [`TargetRequestV1`] envelope.
#[derive(Debug, Clone)]
pub struct TargetRequestInput {
    /// Non-empty NUL-free correlation identifier.
    pub request_id: String,
    /// Non-empty NUL-free workspace root path.
    pub workspace_root: String,
    /// Schema identity and digest.
    pub schema: TargetRequestSchemaInput,
    /// Validated L1 IR payload.
    pub ir: TargetRequestIr,
    /// Validated schema operations payload.
    pub operations: TargetRequestOperations,
    /// Target metadata.
    pub target: TargetRequestTargetInput,
    /// Capability context enforced by the host.
    pub capability_context: TargetCapabilityContextInput,
}

/// Validated `schema` section of `wesley.target-request/v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetRequestSchema {
    id: String,
    path: String,
    hash: String,
}

impl TargetRequestSchema {
    /// Returns the validated schema identifier.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Returns the validated workspace-relative schema path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the validated `sha256:<hex>` schema hash.
    pub fn hash(&self) -> &str {
        &self.hash
    }
}

/// Validated `ir` section of `wesley.target-request/v1`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetRequestIr {
    api_version: String,
    json: Map<String, Value>,
}

impl TargetRequestIr {
    /// Serializes a lowered [`WesleyIR`] into a `wesley.l1-ir/v1` request payload.
    ///
    /// Allocates in proportion to the IR size. Performs no I/O.
    ///
    /// # Errors
    ///
    /// Returns [`TargetProtocolError::Json`] if serialization fails or
    /// [`TargetProtocolError::ExpectedJsonObject`] if the serialized IR is not a JSON object.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn from_ir(ir: &WesleyIR) -> Result<Self, TargetProtocolError> {
        let value = serde_json::to_value(ir).map_err(|source| TargetProtocolError::Json {
            context: "WesleyIR",
            source,
        })?;
        match value {
            Value::Object(json) => Ok(Self::from_json_object(json)),
            _ => Err(TargetProtocolError::ExpectedJsonObject { field: "ir.json" }),
        }
    }

    /// Wraps a pre-serialized JSON object as a `wesley.l1-ir/v1` payload.
    pub fn from_json_object(json: Map<String, Value>) -> Self {
        Self {
            api_version: TARGET_IR_API_VERSION.to_owned(),
            json,
        }
    }

    /// Returns the IR envelope `apiVersion`.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the JSON object representation of the L1 IR.
    pub fn json(&self) -> &Map<String, Value> {
        &self.json
    }
}

/// Validated `operations` section of `wesley.target-request/v1`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetRequestOperations {
    api_version: String,
    items: Vec<Map<String, Value>>,
}

impl TargetRequestOperations {
    /// Serializes lowered [`SchemaOperation`] values into a `wesley.schema-operations/v1` payload.
    ///
    /// Allocates in proportion to the number and size of operations. Performs no I/O.
    ///
    /// # Errors
    ///
    /// Returns [`TargetProtocolError::Json`] if serialization fails or
    /// [`TargetProtocolError::ExpectedJsonObject`] if any operation does not serialize to an object.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn from_operations(operations: &[SchemaOperation]) -> Result<Self, TargetProtocolError> {
        let mut items = Vec::with_capacity(operations.len());
        for operation in operations {
            let value =
                serde_json::to_value(operation).map_err(|source| TargetProtocolError::Json {
                    context: "schema operation",
                    source,
                })?;
            match value {
                Value::Object(map) => items.push(map),
                _ => {
                    return Err(TargetProtocolError::ExpectedJsonObject {
                        field: "operations.items",
                    });
                }
            }
        }
        Ok(Self::from_json_objects(items))
    }

    /// Wraps pre-serialized operation JSON objects as a `wesley.schema-operations/v1` payload.
    pub fn from_json_objects(items: Vec<Map<String, Value>>) -> Self {
        Self {
            api_version: TARGET_OPERATIONS_API_VERSION.to_owned(),
            items,
        }
    }

    /// Returns the operations envelope `apiVersion`.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the serialized operation JSON objects.
    pub fn items(&self) -> &[Map<String, Value>] {
        &self.items
    }
}

/// Validated `target` section of `wesley.target-request/v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetRequestTarget {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    module: Option<String>,
    output_dir: String,
}

impl TargetRequestTarget {
    /// Returns the validated target name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the optional target module identifier.
    pub fn module(&self) -> Option<&str> {
        self.module.as_deref()
    }

    /// Returns the validated workspace-relative output directory.
    pub fn output_dir(&self) -> &str {
        &self.output_dir
    }
}

/// Validated `capabilityContext` section of `wesley.target-request/v1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetCapabilityContext {
    network: CapabilityPolicy,
    ambient_filesystem: CapabilityPolicy,
    allowed_output_dirs: Vec<String>,
    staging_output_root: String,
}

impl TargetCapabilityContext {
    /// Returns the network capability policy (`denied`).
    pub fn network(&self) -> CapabilityPolicy {
        self.network
    }

    /// Returns the ambient filesystem capability policy (`denied`).
    pub fn ambient_filesystem(&self) -> CapabilityPolicy {
        self.ambient_filesystem
    }

    /// Returns the allowed workspace-relative output directories.
    pub fn allowed_output_dirs(&self) -> &[String] {
        &self.allowed_output_dirs
    }

    /// Returns the staging output root path.
    pub fn staging_output_root(&self) -> &str {
        &self.staging_output_root
    }
}

/// Validated `wesley.target-request/v1` envelope ready for serialization.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetRequestV1 {
    api_version: String,
    request_id: String,
    workspace_root: String,
    schema: TargetRequestSchema,
    ir: TargetRequestIr,
    operations: TargetRequestOperations,
    target: TargetRequestTarget,
    capability_context: TargetCapabilityContext,
}

impl TargetRequestV1 {
    /// Validates all request invariants and admits a [`TargetRequestV1`] envelope.
    ///
    /// Performs no I/O. Allocates in proportion to the request inputs.
    ///
    /// # Errors
    ///
    /// Returns a [`TargetProtocolError`] if any required string is empty or contains NUL,
    /// any path or name violates workspace-relative path safety, `schema.hash` is malformed,
    /// or `allowedOutputDirs` is empty or contains duplicates.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn new(input: TargetRequestInput) -> Result<Self, TargetProtocolError> {
        validate_non_empty_string("requestId", &input.request_id)?;
        validate_non_empty_string("workspaceRoot", &input.workspace_root)?;

        let schema = validate_schema(input.schema)?;
        let target = validate_target(input.target)?;
        let capability_context = validate_capability_context(input.capability_context)?;

        Ok(Self {
            api_version: TARGET_REQUEST_API_VERSION.to_owned(),
            request_id: input.request_id,
            workspace_root: input.workspace_root,
            schema,
            ir: input.ir,
            operations: input.operations,
            target,
            capability_context,
        })
    }

    /// Serializes this validated request to a JSON [`Value`].
    ///
    /// # Errors
    ///
    /// Returns [`TargetProtocolError::Json`] if serialization fails.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn to_json_value(&self) -> Result<Value, TargetProtocolError> {
        serde_json::to_value(self).map_err(|source| TargetProtocolError::Json {
            context: "target request",
            source,
        })
    }

    /// Serializes this validated request to a compact JSON string.
    ///
    /// # Errors
    ///
    /// Returns [`TargetProtocolError::Json`] if serialization fails.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn to_json_string(&self) -> Result<String, TargetProtocolError> {
        serde_json::to_string(self).map_err(|source| TargetProtocolError::Json {
            context: "target request",
            source,
        })
    }

    /// Returns the request `apiVersion`.
    pub fn api_version(&self) -> &str {
        &self.api_version
    }

    /// Returns the request correlation identifier.
    pub fn request_id(&self) -> &str {
        &self.request_id
    }

    /// Returns the workspace root path.
    pub fn workspace_root(&self) -> &str {
        &self.workspace_root
    }

    /// Returns the validated schema metadata.
    pub fn schema(&self) -> &TargetRequestSchema {
        &self.schema
    }

    /// Returns the embedded L1 IR payload.
    pub fn ir(&self) -> &TargetRequestIr {
        &self.ir
    }

    /// Returns the embedded schema operations payload.
    pub fn operations(&self) -> &TargetRequestOperations {
        &self.operations
    }

    /// Returns the validated target metadata.
    pub fn target(&self) -> &TargetRequestTarget {
        &self.target
    }

    /// Returns the validated capability context.
    pub fn capability_context(&self) -> &TargetCapabilityContext {
        &self.capability_context
    }
}

fn validate_non_empty_string(field: &'static str, value: &str) -> Result<(), TargetProtocolError> {
    if !is_no_nul_non_empty(value) {
        return Err(TargetProtocolError::InvalidField {
            field,
            reason: "must be non-empty and contain no NUL bytes",
        });
    }
    Ok(())
}

fn validate_schema(
    input: TargetRequestSchemaInput,
) -> Result<TargetRequestSchema, TargetProtocolError> {
    if !is_path_safe_name(&input.id) {
        return Err(TargetProtocolError::InvalidField {
            field: "schema.id",
            reason: "must be a non-empty path-safe name",
        });
    }
    if normalize_workspace_relative_path(&input.path).is_none() {
        return Err(TargetProtocolError::InvalidField {
            field: "schema.path",
            reason: "must be a safe workspace-relative path",
        });
    }
    if !is_valid_sha256_digest(&input.hash) {
        return Err(TargetProtocolError::InvalidDigestFormat {
            field: "schema.hash",
            observed: input.hash,
        });
    }
    Ok(TargetRequestSchema {
        id: input.id,
        path: input.path,
        hash: input.hash,
    })
}

fn validate_target(
    input: TargetRequestTargetInput,
) -> Result<TargetRequestTarget, TargetProtocolError> {
    if !is_path_safe_name(&input.name) {
        return Err(TargetProtocolError::InvalidField {
            field: "target.name",
            reason: "must be a non-empty path-safe name",
        });
    }
    if let Some(ref module) = input.module {
        validate_non_empty_string("target.module", module)?;
    }
    if normalize_workspace_relative_path(&input.output_dir).is_none() {
        return Err(TargetProtocolError::InvalidField {
            field: "target.outputDir",
            reason: "must be a safe workspace-relative path",
        });
    }
    Ok(TargetRequestTarget {
        name: input.name,
        module: input.module,
        output_dir: input.output_dir,
    })
}

fn validate_capability_context(
    input: TargetCapabilityContextInput,
) -> Result<TargetCapabilityContext, TargetProtocolError> {
    if input.allowed_output_dirs.is_empty() {
        return Err(TargetProtocolError::InvalidField {
            field: "capabilityContext.allowedOutputDirs",
            reason: "must contain at least one directory",
        });
    }
    let mut seen = BTreeSet::new();
    for dir in &input.allowed_output_dirs {
        let Some(segments) = normalize_workspace_relative_path(dir) else {
            return Err(TargetProtocolError::InvalidField {
                field: "capabilityContext.allowedOutputDirs",
                reason: "entries must be safe workspace-relative paths",
            });
        };
        let normalized = segments.join("/");
        if !seen.insert(normalized.clone()) {
            return Err(TargetProtocolError::DuplicateAllowedOutputDir { path: normalized });
        }
    }
    validate_non_empty_string(
        "capabilityContext.stagingOutputRoot",
        &input.staging_output_root,
    )?;

    Ok(TargetCapabilityContext {
        network: CapabilityPolicy::Denied,
        ambient_filesystem: CapabilityPolicy::Denied,
        allowed_output_dirs: input.allowed_output_dirs,
        staging_output_root: input.staging_output_root,
    })
}
