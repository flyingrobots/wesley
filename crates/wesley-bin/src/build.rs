//! Multi-schema build orchestration (`wesley build`).

mod plan;
mod resolve;

use crate::error::CliError;
use crate::help::print_build_help;
use crate::parley::Output;
use crate::target::TargetVerifyDiagnostic;
use crate::{EXIT_FAILURE, EXIT_OK, canonical_option, required_value, wants_help};
use plan::{BuildArtifactSummary, BuiltSchemaSummary, BuiltTargetSummary, stage_build};
use resolve::BuildFilter;
use std::path::PathBuf;

pub(super) fn run_build_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    if wants_help(args) {
        output.text(print_build_help());
        return Ok(EXIT_OK);
    }

    let parsed = parse_build_args(args)?;
    let filter = BuildFilter {
        schemas: parsed.schemas,
        targets: parsed.targets,
    };

    match stage_build(output, parsed.config, &filter)? {
        Ok(staged) => {
            staged.publish()?;
            let report = BuildReport {
                ok: true,
                manifest_path: staged.manifest_path,
                schemas: staged.schemas,
                targets: staged.targets,
                artifacts: staged
                    .artifacts
                    .into_iter()
                    .map(|artifact| artifact.summary)
                    .collect(),
                diagnostics: Vec::new(),
            };
            if parsed.json || output.machine {
                output.json(&report)?;
            } else {
                output.text(format!(
                    "Built {} schema(s) across {} target run(s) ({} artifact(s) written)",
                    report.schemas.len(),
                    report.targets.len(),
                    report.artifacts.len()
                ));
            }
            Ok(EXIT_OK)
        }
        Err(failure) => {
            let report = BuildReport {
                ok: false,
                manifest_path: failure.manifest_path,
                schemas: Vec::new(),
                targets: Vec::new(),
                artifacts: Vec::new(),
                diagnostics: failure.diagnostics,
            };
            if parsed.json || output.machine {
                output.json(&report)?;
            }
            for diagnostic in &report.diagnostics {
                let message = match &diagnostic.subject {
                    Some(subject) => {
                        format!("{}: {} ({subject})", diagnostic.code, diagnostic.message)
                    }
                    None => format!("{}: {}", diagnostic.code, diagnostic.message),
                };
                output.diagnostic(&diagnostic.code, message);
            }
            Ok(EXIT_FAILURE)
        }
    }
}

struct ParsedBuildArgs {
    config: Option<PathBuf>,
    schemas: Vec<String>,
    targets: Vec<String>,
    json: bool,
}

fn parse_build_args(args: &[String]) -> Result<ParsedBuildArgs, CliError> {
    let mut config = None;
    let mut schemas = Vec::new();
    let mut targets = Vec::new();
    let mut json = false;
    let mut index = 0;

    while let Some(argument) = args.get(index) {
        match canonical_option(argument) {
            "--config" => {
                index += 1;
                let value = required_value(args, index, "--config")?;
                if config.replace(PathBuf::from(value)).is_some() {
                    return Err(CliError::usage(
                        "pass at most one manifest path with --config",
                    ));
                }
            }
            "--schema" => {
                index += 1;
                let value = required_value(args, index, "--schema")?;
                if value == "-" {
                    return Err(CliError::usage(
                        "`build` requires a manifest schema id or path for --schema",
                    ));
                }
                schemas.push(value);
            }
            "--target" => {
                index += 1;
                targets.push(required_value(args, index, "--target")?);
            }
            "--json" => json = true,
            value if value.starts_with('-') => {
                return Err(CliError::usage(format!(
                    "unknown option '{value}' for `build`"
                )));
            }
            value => {
                return Err(CliError::usage(format!(
                    "unexpected argument '{value}' for `build`"
                )));
            }
        }
        index += 1;
    }

    Ok(ParsedBuildArgs {
        config,
        schemas,
        targets,
        json,
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BuildReport {
    ok: bool,
    manifest_path: String,
    schemas: Vec<BuiltSchemaSummary>,
    targets: Vec<BuiltTargetSummary>,
    artifacts: Vec<BuildArtifactSummary>,
    diagnostics: Vec<TargetVerifyDiagnostic>,
}
