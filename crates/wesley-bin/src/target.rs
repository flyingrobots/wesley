//! Verify external target descriptors and report their diagnostics.

use crate::error::CliError;
use crate::help::print_target_help;
use crate::parley::Output;
use crate::{EXIT_FAILURE, EXIT_OK, command_and_args, read_file, wants_help};
use std::path::{Path, PathBuf};

const TARGET_DESCRIPTOR_API_VERSION: &str = "wesley.target-descriptor/v1";
const TARGET_PROCESS_PROTOCOL_VERSION: &str = "wesley.target-process/v1";
const REQUIRED_TARGET_INPUT_IR: &str = "wesley.l1-ir/v1";
const REQUIRED_TARGET_OUTPUT_MANIFEST: &str = "wesley.target-artifact-manifest/v1";
const TARGET_VERIFY_MAX_TIMEOUT_MS: u64 = 300_000;

pub(super) fn run_target_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_target_help());
            Ok(EXIT_OK)
        }
        Some("verify") if wants_help(args) => {
            output.text(print_target_help());
            Ok(EXIT_OK)
        }
        Some("verify") => run_target_verify_command(args, output),
        Some(command) => Err(CliError::usage(format!(
            "unknown target command '{command}'"
        ))),
    }
}

pub(crate) fn load_and_validate_target_descriptor(
    output: &mut Output,
    descriptor_path: &Path,
) -> Result<(ExternalTargetDescriptor, Vec<TargetVerifyDiagnostic>), CliError> {
    let descriptor_source = read_file(output, descriptor_path, "target descriptor")?;
    let descriptor =
        serde_json::from_str::<ExternalTargetDescriptor>(&descriptor_source).map_err(|source| {
            CliError::JsonInput {
                label: "target descriptor".to_string(),
                path: descriptor_path.to_path_buf(),
                source: source.to_string(),
            }
        })?;
    let diagnostics = validate_external_target_descriptor(&descriptor);
    Ok((descriptor, diagnostics))
}

fn run_target_verify_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (descriptor_path, json) = parse_target_verify_args(args)?;
    let (descriptor, diagnostics) = load_and_validate_target_descriptor(output, &descriptor_path)?;
    let valid = diagnostics.is_empty();
    let report = TargetVerifyReport {
        valid,
        descriptor_path: descriptor_path.display().to_string(),
        descriptor: TargetDescriptorIdentity {
            api_version: descriptor.api_version.clone(),
            name: descriptor.name.clone(),
            protocol: descriptor.protocol.version.clone(),
        },
        diagnostics,
    };

    if json || output.machine {
        output.json(&report)?;
    } else if valid {
        output.text(format!(
            "Target descriptor valid: {}",
            report.descriptor.name
        ));
    }
    for diagnostic in &report.diagnostics {
        let message = match &diagnostic.subject {
            Some(subject) => format!("{}: {} ({subject})", diagnostic.code, diagnostic.message),
            None => format!("{}: {}", diagnostic.code, diagnostic.message),
        };
        output.diagnostic(&diagnostic.code, message);
    }

    if valid { Ok(EXIT_OK) } else { Ok(EXIT_FAILURE) }
}

fn parse_target_verify_args(args: &[String]) -> Result<(PathBuf, bool), CliError> {
    let mut descriptor_path = None;
    let mut json = false;

    for argument in args {
        match argument.as_str() {
            "--json" => json = true,
            value if value.starts_with('-') => {
                return Err(CliError::usage(format!(
                    "unknown option '{value}' for `target verify`"
                )));
            }
            value => {
                if descriptor_path.replace(PathBuf::from(value)).is_some() {
                    return Err(CliError::usage(
                        "pass exactly one descriptor path to `target verify`",
                    ));
                }
            }
        }
    }

    let Some(descriptor_path) = descriptor_path else {
        return Err(CliError::usage(
            "missing descriptor path for `target verify`",
        ));
    };

    Ok((descriptor_path, json))
}

fn validate_external_target_descriptor(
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

fn push_target_diagnostic(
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

fn is_path_safe_name(value: &str) -> bool {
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

fn is_safe_relative_path(value: &str, require_nested: bool) -> bool {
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
    api_version: String,
    pub(crate) name: String,
    protocol: ExternalTargetProtocol,
    command: ExternalTargetCommand,
    execution: ExternalTargetExecution,
    capabilities: ExternalTargetCapabilities,
    outputs: ExternalTargetOutputs,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalTargetProtocol {
    kind: String,
    version: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalTargetCommand {
    program: String,
    #[serde(default)]
    args: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalTargetExecution {
    timeout_ms: u64,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalTargetCapabilities {
    #[serde(default)]
    inputs: Vec<String>,
    #[serde(default)]
    outputs: Vec<String>,
    #[serde(default)]
    requires_network: bool,
    #[serde(default)]
    requires_ambient_filesystem: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExternalTargetOutputs {
    default_out_dir: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TargetVerifyReport {
    valid: bool,
    descriptor_path: String,
    descriptor: TargetDescriptorIdentity,
    diagnostics: Vec<TargetVerifyDiagnostic>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TargetDescriptorIdentity {
    api_version: String,
    name: String,
    protocol: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TargetVerifyDiagnostic {
    pub(crate) severity: String,
    pub(crate) code: String,
    pub(crate) message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) subject: Option<String>,
}
