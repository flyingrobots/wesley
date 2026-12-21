//! Verify and execute external target descriptors (`wesley target verify|run`).

use crate::error::CliError;
use crate::help::print_target_help;
use crate::parley::Output;
pub(crate) use crate::target_descriptor::TargetVerifyDiagnostic;
use crate::target_descriptor::{
    ExternalTargetDescriptor, TargetDescriptorIdentity, is_path_safe_name, is_safe_relative_path,
    parse_external_target_descriptor, validate_external_target_descriptor,
};
use crate::target_executor::{ExternalTargetRunSpec, run_external_target};
use crate::{
    EXIT_FAILURE, EXIT_OK, canonical_option, command_and_args, read_file, required_value,
    wants_help,
};
use std::path::{Path, PathBuf};
use wesley_bin::target_protocol::TargetArtifactV1;

pub(super) fn run_target_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_target_help());
            Ok(EXIT_OK)
        }
        Some("verify" | "run") if wants_help(args) => {
            output.text(print_target_help());
            Ok(EXIT_OK)
        }
        Some("verify") => run_target_verify_command(args, output),
        Some("run") => run_target_run_command(args, output),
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
    let descriptor = parse_external_target_descriptor(&descriptor_source, descriptor_path)?;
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
            api_version: descriptor.api_version,
            name: descriptor.name,
            protocol: descriptor.protocol.version,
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
    emit_diagnostics(output, &report.diagnostics);

    if valid { Ok(EXIT_OK) } else { Ok(EXIT_FAILURE) }
}

fn run_target_run_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let parsed = parse_target_run_args(args)?;
    let descriptor_source = read_file(output, &parsed.descriptor_path, "target descriptor")?;
    let descriptor = parse_external_target_descriptor(&descriptor_source, &parsed.descriptor_path)?;

    let workspace_root = std::env::current_dir().map_err(|source| CliError::Io {
        label: "working directory".to_string(),
        path: PathBuf::from("."),
        source: source.to_string(),
    })?;
    let schema_rel_path = workspace_relative_schema_path(&workspace_root, &parsed.schema_path)?;
    let schema_sdl = read_file(output, &parsed.schema_path, "schema")?;
    let schema_id = derive_schema_id(&parsed.schema_path);

    let spec = ExternalTargetRunSpec {
        descriptor_path: parsed.descriptor_path,
        expected_target_name: None,
        workspace_root,
        schema_id,
        schema_path: schema_rel_path,
        schema_sdl,
        output_dir_override: parsed.out_dir,
        target_module: None,
    };

    match run_external_target(&descriptor, &spec) {
        Ok(staged) => {
            let artifacts = staged
                .response()
                .artifacts()
                .map(|manifest| manifest.items().to_vec())
                .unwrap_or_default();
            let report = TargetRunReport {
                ok: true,
                request_id: Some(staged.request_id().to_owned()),
                target: staged.target_name().to_owned(),
                schema_path: staged.schema_path().to_owned(),
                output_dir: staged.output_dir().to_owned(),
                artifacts,
                diagnostics: Vec::new(),
            };
            if parsed.json || output.machine {
                output.json(&report)?;
            } else {
                output.text(format!(
                    "Target '{}' wrote {} artifact(s) to {}",
                    report.target,
                    report.artifacts.len(),
                    report.output_dir
                ));
            }
            Ok(EXIT_OK)
        }
        Err(failure) => {
            let report = TargetRunReport {
                ok: false,
                request_id: failure.request_id,
                target: failure.target_name,
                schema_path: failure.schema_path,
                output_dir: failure.output_dir,
                artifacts: Vec::new(),
                diagnostics: failure.diagnostics,
            };
            if parsed.json || output.machine {
                output.json(&report)?;
            }
            emit_diagnostics(output, &report.diagnostics);
            Ok(EXIT_FAILURE)
        }
    }
}

fn emit_diagnostics(output: &mut Output, diagnostics: &[TargetVerifyDiagnostic]) {
    for diagnostic in diagnostics {
        let message = match &diagnostic.subject {
            Some(subject) => format!("{}: {} ({subject})", diagnostic.code, diagnostic.message),
            None => format!("{}: {}", diagnostic.code, diagnostic.message),
        };
        output.diagnostic(&diagnostic.code, message);
    }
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

struct ParsedTargetRunArgs {
    descriptor_path: PathBuf,
    schema_path: PathBuf,
    out_dir: Option<String>,
    json: bool,
}

fn parse_target_run_args(args: &[String]) -> Result<ParsedTargetRunArgs, CliError> {
    let mut descriptor_path = None;
    let mut schema_path = None;
    let mut out_dir = None;
    let mut json = false;
    let mut index = 0;

    while let Some(argument) = args.get(index) {
        match canonical_option(argument) {
            "--schema" => {
                index += 1;
                let value = required_value(args, index, "--schema")?;
                if value == "-" {
                    return Err(CliError::usage(
                        "`target run` requires a workspace-relative schema file path for --schema",
                    ));
                }
                if schema_path.replace(PathBuf::from(value)).is_some() {
                    return Err(CliError::usage("pass only one schema file with --schema"));
                }
            }
            "--out-dir" | "--out" => {
                index += 1;
                let value = required_value(args, index, argument)?;
                if !is_safe_relative_path(&value, false) {
                    return Err(CliError::usage(format!(
                        "output directory `{value}` must be workspace-relative without traversal"
                    )));
                }
                if out_dir.replace(value).is_some() {
                    return Err(CliError::usage(
                        "pass at most one output directory with --out-dir or --out",
                    ));
                }
            }
            "--json" => json = true,
            value if value.starts_with('-') => {
                return Err(CliError::usage(format!(
                    "unknown option '{value}' for `target run`"
                )));
            }
            value => {
                if descriptor_path.replace(PathBuf::from(value)).is_some() {
                    return Err(CliError::usage(
                        "pass exactly one descriptor path to `target run`",
                    ));
                }
            }
        }
        index += 1;
    }

    let Some(descriptor_path) = descriptor_path else {
        return Err(CliError::usage("missing descriptor path for `target run`"));
    };
    let Some(schema_path) = schema_path else {
        return Err(CliError::usage("missing --schema for `target run`"));
    };

    Ok(ParsedTargetRunArgs {
        descriptor_path,
        schema_path,
        out_dir,
        json,
    })
}

fn workspace_relative_schema_path(
    workspace_root: &Path,
    schema_path: &Path,
) -> Result<String, CliError> {
    let relative = if schema_path.is_absolute() {
        let canonical_root =
            std::fs::canonicalize(workspace_root).unwrap_or_else(|_| workspace_root.to_path_buf());
        let canonical_schema =
            std::fs::canonicalize(schema_path).map_err(|source| CliError::Io {
                label: "schema".to_string(),
                path: schema_path.to_path_buf(),
                source: source.to_string(),
            })?;
        canonical_schema
            .strip_prefix(&canonical_root)
            .map(Path::to_path_buf)
            .map_err(|_| {
                CliError::usage(format!(
                    "schema path `{}` must be inside the current workspace",
                    schema_path.display()
                ))
            })?
    } else {
        schema_path.to_path_buf()
    };

    let normalized = relative
        .to_str()
        .ok_or_else(|| CliError::usage("schema path must be valid UTF-8"))?
        .replace('\\', "/");
    if !is_safe_relative_path(&normalized, false) {
        return Err(CliError::usage(format!(
            "schema path `{normalized}` must be workspace-relative without traversal"
        )));
    }
    Ok(normalized)
}

fn derive_schema_id(schema_path: &Path) -> String {
    schema_path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| is_path_safe_name(stem))
        .unwrap_or("schema")
        .to_owned()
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
struct TargetRunReport {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<String>,
    target: String,
    schema_path: String,
    output_dir: String,
    artifacts: Vec<TargetArtifactV1>,
    diagnostics: Vec<TargetVerifyDiagnostic>,
}
