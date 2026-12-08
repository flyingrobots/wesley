//! Run the compiler and emitter health checks.

use crate::error::CliError;
use crate::parley::Output;
use crate::{EXIT_FAILURE, EXIT_OK, RUST_NATIVE_EXECUTION_MODE, required_value};
use std::env;
use wesley_core::{
    WesleyError, WesleyIR, compute_content_hash, list_schema_operations_sdl, lower_schema_sdl,
    normalize_schema_sdl,
};
use wesley_emit_rust::{GENERATOR_VERSION as RUST_GENERATOR_VERSION, emit_rust_with_operations};
use wesley_emit_typescript::{
    GENERATOR_VERSION as TYPESCRIPT_GENERATOR_VERSION, emit_typescript_with_operations,
};

pub(super) fn run_doctor_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let output_format = parse_doctor_options(args)?;
    let report = build_doctor_report();

    match output_format {
        _ if output.machine => output.json(&report)?,
        DoctorOutputFormat::Text => print_doctor_text(output, &report),
        DoctorOutputFormat::Json => output.json(&report)?,
    }

    if report.ok {
        Ok(EXIT_OK)
    } else {
        Ok(EXIT_FAILURE)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DoctorOutputFormat {
    Text,
    Json,
}

fn parse_doctor_options(args: &[String]) -> Result<DoctorOutputFormat, CliError> {
    let mut json = false;
    let mut output_format = None;
    let mut index = 0;

    while let Some(option) = args.get(index) {
        match option.as_str() {
            "--json" => json = true,
            "--format" => {
                index += 1;
                let format = required_value(args, index, "--format")?;
                output_format = Some(match format.as_str() {
                    "text" => DoctorOutputFormat::Text,
                    "json" => DoctorOutputFormat::Json,
                    format => {
                        return Err(CliError::usage(format!(
                            "unknown output format '{format}'; expected text or json"
                        )));
                    }
                });
            }
            "--help" | "-h" => {
                return Err(CliError::usage(
                    "`doctor` help should be handled before option parsing",
                ));
            }
            value if value.starts_with('-') => {
                return Err(CliError::usage(format!(
                    "unknown option '{value}' for `doctor`"
                )));
            }
            value => {
                return Err(CliError::usage(format!(
                    "unexpected argument '{value}' for `doctor`"
                )));
            }
        }

        index += 1;
    }

    if json {
        Ok(DoctorOutputFormat::Json)
    } else {
        Ok(output_format.unwrap_or(DoctorOutputFormat::Text))
    }
}

const DOCTOR_MINIMAL_SDL: &str = "type Query { health: Boolean }\n";

fn build_doctor_report() -> DoctorReport {
    let checks = vec![
        DoctorCheck::pass(
            "native-cli",
            format!(
                "wesley-bin {} ({RUST_NATIVE_EXECUTION_MODE})",
                env!("CARGO_PKG_VERSION")
            ),
        ),
        doctor_lowering_check(),
        doctor_normalized_sdl_hash_check(),
        doctor_rust_emitter_check(),
        doctor_typescript_emitter_check(),
    ];
    let ok = checks
        .iter()
        .all(|check| check.status == DoctorStatus::Pass);

    DoctorReport {
        ok,
        execution_mode: RUST_NATIVE_EXECUTION_MODE,
        checks,
    }
}

fn doctor_lowering_check() -> DoctorCheck {
    match lower_schema_sdl(DOCTOR_MINIMAL_SDL) {
        Ok(ir) if !ir.types.is_empty() => DoctorCheck::pass(
            "rust-core-lowering",
            "wesley-core lowerer accepts minimal SDL",
        ),
        Ok(_) => DoctorCheck::fail(
            "rust-core-lowering",
            "wesley-core lowerer returned no types",
        ),
        Err(error) => DoctorCheck::fail(
            "rust-core-lowering",
            format!("wesley-core lowerer rejected minimal SDL: {error}"),
        ),
    }
}

fn doctor_normalized_sdl_hash_check() -> DoctorCheck {
    match normalize_schema_sdl(DOCTOR_MINIMAL_SDL) {
        Ok(normalized) => {
            let hash = compute_content_hash(&normalized);
            if hash.len() == 64 && hash.chars().all(|character| character.is_ascii_hexdigit()) {
                DoctorCheck::pass(
                    "normalized-sdl-hash",
                    "normalized SDL hash evidence is available",
                )
            } else {
                DoctorCheck::fail(
                    "normalized-sdl-hash",
                    format!("normalized SDL hash had unexpected shape: {hash}"),
                )
            }
        }
        Err(error) => DoctorCheck::fail(
            "normalized-sdl-hash",
            format!("normalized SDL hash evidence failed: {error}"),
        ),
    }
}

fn doctor_rust_emitter_check() -> DoctorCheck {
    match doctor_emitter_inputs() {
        Ok((ir, operations)) => {
            let output = emit_rust_with_operations(&ir, &operations);
            if output.trim().is_empty() {
                DoctorCheck::fail("rust-emitter", "wesley-emit-rust returned empty output")
            } else {
                DoctorCheck::pass(
                    "rust-emitter",
                    format!("wesley-emit-rust {RUST_GENERATOR_VERSION} available"),
                )
            }
        }
        Err(error) => DoctorCheck::fail(
            "rust-emitter",
            format!("wesley-emit-rust input preparation failed: {error}"),
        ),
    }
}

fn doctor_typescript_emitter_check() -> DoctorCheck {
    match doctor_emitter_inputs() {
        Ok((ir, operations)) => {
            let output = emit_typescript_with_operations(&ir, &operations);
            if output.trim().is_empty() {
                DoctorCheck::fail(
                    "typescript-emitter",
                    "wesley-emit-typescript returned empty output",
                )
            } else {
                DoctorCheck::pass(
                    "typescript-emitter",
                    format!("wesley-emit-typescript {TYPESCRIPT_GENERATOR_VERSION} available"),
                )
            }
        }
        Err(error) => DoctorCheck::fail(
            "typescript-emitter",
            format!("wesley-emit-typescript input preparation failed: {error}"),
        ),
    }
}

fn doctor_emitter_inputs() -> Result<(WesleyIR, Vec<wesley_core::SchemaOperation>), WesleyError> {
    let ir = lower_schema_sdl(DOCTOR_MINIMAL_SDL)?;
    let operations = list_schema_operations_sdl(DOCTOR_MINIMAL_SDL)?;

    Ok((ir, operations))
}

fn print_doctor_text(output: &mut Output, report: &DoctorReport) {
    for check in &report.checks {
        output.text(format!("[{}] {}", check.status, check.message));
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DoctorReport {
    ok: bool,
    execution_mode: &'static str,
    checks: Vec<DoctorCheck>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DoctorCheck {
    id: &'static str,
    status: DoctorStatus,
    message: String,
}

impl DoctorCheck {
    fn pass(id: &'static str, message: impl Into<String>) -> Self {
        Self {
            id,
            status: DoctorStatus::Pass,
            message: message.into(),
        }
    }

    fn fail(id: &'static str, message: impl Into<String>) -> Self {
        Self {
            id,
            status: DoctorStatus::Fail,
            message: message.into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum DoctorStatus {
    Pass,
    Fail,
}

impl std::fmt::Display for DoctorStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pass => write!(formatter, "pass"),
            Self::Fail => write!(formatter, "fail"),
        }
    }
}
