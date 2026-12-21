//! `wesley.target-request/v1` envelope construction and serialization.

use crate::target_protocol::TargetProtocolError;
use serde::Serialize;
use serde_json::{Map, Value};
use wesley_core::{SchemaOperation, WesleyIR};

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
    pub fn from_ir(_ir: &WesleyIR) -> Result<Self, TargetProtocolError> {
        Err(TargetProtocolError::InvalidField {
            field: "ir",
            reason: "not implemented",
        })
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
    pub fn from_operations(_operations: &[SchemaOperation]) -> Result<Self, TargetProtocolError> {
        Err(TargetProtocolError::InvalidField {
            field: "operations",
            reason: "not implemented",
        })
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
    pub fn new(_input: TargetRequestInput) -> Result<Self, TargetProtocolError> {
        Err(TargetProtocolError::InvalidField {
            field: "request",
            reason: "not implemented",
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
