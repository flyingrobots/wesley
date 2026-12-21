//! External target descriptor parsing, static validation, and program path resolution.

use crate::error::CliError;
use std::path::{Path, PathBuf};

const TARGET_DESCRIPTOR_API_VERSION: &str = "wesley.target-descriptor/v1";
const TARGET_PROCESS_PROTOCOL_VERSION: &str = "wesley.target-process/v1";
const REQUIRED_TARGET_INPUT_IR: &str = "wesley.l1-ir/v1";
const REQUIRED_TARGET_OUTPUT_MANIFEST: &str = "wesley.target-artifact-manifest/v1";
const TARGET_VERIFY_MAX_TIMEOUT_MS: u64 = 300_000;

pub(crate) fn parse_external_target_descriptor(
    source: &str,
    descriptor_path: &Path,
) -> Result<ExternalTargetDescriptor, CliError> {
    serde_json::from_str::<ExternalTargetDescriptor>(source).map_err(|err| CliError::JsonInput {
        label: "target descriptor".to_string(),
        path: descriptor_path.to_path_buf(),
        source: err.to_string(),
    })
}

pub(crate) fn validate_external_target_descriptor(
    descriptor: &ExternalTargetDescriptor,
) -> Vec<TargetVerifyDiagnostic> {
    let mut diagnostics = Vec::new();

    check_identity_and_protocol(descriptor, &mut diagnostics);
    check_command_and_execution(descriptor, &mut diagnostics);
    check_capabilities(descriptor, &mut diagnostics);

    if !is_safe_relative_path(&descriptor.outputs.default_out_dir, false) {
        push_target_diagnostic(
            &mut diagnostics,
            "target.output.default_dir_unsafe",
            "default output directory must be workspace-relative without traversal",
            Some(&descriptor.outputs.default_out_dir),
        );
    }

    diagnostics
}

/// Resolves `descriptor.command.program` strictly relative to the descriptor's
/// parent directory without shell execution or bare `PATH` lookup.
pub(crate) fn resolve_descriptor_program(
    descriptor_path: &Path,
    descriptor: &ExternalTargetDescriptor,
) -> Result<PathBuf, String> {
    if !is_safe_relative_path(&descriptor.command.program, true) {
        return Err(format!(
            "target command program `{}` is not a safe descriptor-relative path",
            descriptor.command.program
        ));
    }

    let parent = descriptor_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let canonical_parent = std::fs::canonicalize(parent).map_err(|source| {
        format!(
            "failed to resolve descriptor directory `{}`: {source}",
            parent.display()
        )
    })?;
    Ok(canonical_parent.join(&descriptor.command.program))
}

fn check_identity_and_protocol(
    descriptor: &ExternalTargetDescriptor,
    diagnostics: &mut Vec<TargetVerifyDiagnostic>,
) {
    if descriptor.api_version != TARGET_DESCRIPTOR_API_VERSION {
        push_target_diagnostic(
            diagnostics,
            "target.api_version.unsupported",
            "target descriptor apiVersion is unsupported",
            Some(&descriptor.api_version),
        );
    }

    if !is_path_safe_name(&descriptor.name) {
        push_target_diagnostic(
            diagnostics,
            "target.name.path_unsafe",
            "target descriptor name must be non-empty and path-safe",
            Some(&descriptor.name),
        );
    }

    if descriptor.protocol.kind != "external-process" {
        push_target_diagnostic(
            diagnostics,
            "target.protocol.kind_unsupported",
            "target protocol kind must be external-process",
            Some(&descriptor.protocol.kind),
        );
    }

    if descriptor.protocol.version != TARGET_PROCESS_PROTOCOL_VERSION {
        push_target_diagnostic(
            diagnostics,
            "target.protocol.version_unsupported",
            "target process protocol version is unsupported",
            Some(&descriptor.protocol.version),
        );
    }
}

fn check_command_and_execution(
    descriptor: &ExternalTargetDescriptor,
    diagnostics: &mut Vec<TargetVerifyDiagnostic>,
) {
    if !is_safe_relative_path(&descriptor.command.program, true) {
        let code = if is_bare_program_name(&descriptor.command.program) {
            "target.command.program_bare"
        } else {
            "target.command.program_unsafe"
        };
        push_target_diagnostic(
            diagnostics,
            code,
            "target command program must be a descriptor-relative path without traversal",
            Some(&descriptor.command.program),
        );
    }

    if descriptor
        .command
        .args
        .iter()
        .any(|argument| argument.contains('\0'))
    {
        push_target_diagnostic(
            diagnostics,
            "target.command.arg_nul",
            "target command args must not contain NUL bytes",
            None,
        );
    }

    if descriptor.execution.timeout_ms == 0
        || descriptor.execution.timeout_ms > TARGET_VERIFY_MAX_TIMEOUT_MS
    {
        push_target_diagnostic(
            diagnostics,
            "target.execution.timeout_out_of_range",
            "target execution timeout must be between 1 and the host maximum",
            Some(&descriptor.execution.timeout_ms.to_string()),
        );
    }
}

fn check_capabilities(
    descriptor: &ExternalTargetDescriptor,
    diagnostics: &mut Vec<TargetVerifyDiagnostic>,
) {
    if !descriptor
        .capabilities
        .inputs
        .iter()
        .any(|input| input == REQUIRED_TARGET_INPUT_IR)
    {
        push_target_diagnostic(
            diagnostics,
            "target.capability.input_missing",
            "target descriptor must request the Wesley L1 IR input capability",
            Some(REQUIRED_TARGET_INPUT_IR),
        );
    }

    if !descriptor
        .capabilities
        .outputs
        .iter()
        .any(|output| output == REQUIRED_TARGET_OUTPUT_MANIFEST)
    {
        push_target_diagnostic(
            diagnostics,
            "target.capability.output_missing",
            "target descriptor must declare the artifact manifest output capability",
            Some(REQUIRED_TARGET_OUTPUT_MANIFEST),
        );
    }

    if descriptor.capabilities.requires_network {
        push_target_diagnostic(
            diagnostics,
            "target.capability.network_denied",
            "target verify does not grant network capability",
            None,
        );
    }

    if descriptor.capabilities.requires_ambient_filesystem {
        push_target_diagnostic(
            diagnostics,
            "target.capability.ambient_filesystem_denied",
            "target verify does not grant ambient filesystem capability",
            None,
        );
    }
}

pub(crate) fn push_target_diagnostic(
    diagnostics: &mut Vec<TargetVerifyDiagnostic>,
    code: &str,
    message: &str,
    subject: Option<&str>,
) {
    diagnostics.push(TargetVerifyDiagnostic {
        severity: "error".to_string(),
        code: code.to_string(),
        message: message.to_string(),
        subject: subject.map(ToOwned::to_owned),
    });
}

pub(crate) fn is_path_safe_name(value: &str) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty()
        && trimmed == value
        && trimmed != "."
        && trimmed != ".."
        && !trimmed.contains("..")
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
        && !trimmed.contains(':')
        && !trimmed.contains('\0')
}

fn is_bare_program_name(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('/')
        && !value.contains('\\')
        && !value.contains(':')
        && !value.contains('\0')
        && !Path::new(value).is_absolute()
}

pub(crate) fn is_safe_relative_path(value: &str, require_nested: bool) -> bool {
    if value.trim().is_empty()
        || value.contains('\\')
        || value.contains(':')
        || value.contains('\0')
    {
        return false;
    }

    let path = Path::new(value);
    if path.is_absolute() {
        return false;
    }

    let mut normal_components = 0;
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::Normal(_) => normal_components += 1,
            std::path::Component::ParentDir
            | std::path::Component::RootDir
            | std::path::Component::Prefix(_) => return false,
        }
    }

    normal_components > 0 && (!require_nested || value.contains('/'))
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetDescriptor {
    pub(crate) api_version: String,
    pub(crate) name: String,
    pub(crate) protocol: ExternalTargetProtocol,
    pub(crate) command: ExternalTargetCommand,
    pub(crate) execution: ExternalTargetExecution,
    pub(crate) capabilities: ExternalTargetCapabilities,
    pub(crate) outputs: ExternalTargetOutputs,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetProtocol {
    pub(crate) kind: String,
    pub(crate) version: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetCommand {
    pub(crate) program: String,
    #[serde(default)]
    pub(crate) args: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetExecution {
    pub(crate) timeout_ms: u64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetCapabilities {
    #[serde(default)]
    pub(crate) inputs: Vec<String>,
    #[serde(default)]
    pub(crate) outputs: Vec<String>,
    #[serde(default)]
    pub(crate) requires_network: bool,
    #[serde(default)]
    pub(crate) requires_ambient_filesystem: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExternalTargetOutputs {
    pub(crate) default_out_dir: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TargetDescriptorIdentity {
    pub(crate) api_version: String,
    pub(crate) name: String,
    pub(crate) protocol: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TargetVerifyDiagnostic {
    pub(crate) severity: String,
    pub(crate) code: String,
    pub(crate) message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) subject: Option<String>,
}
