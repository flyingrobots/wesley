//! Native Wesley CLI entry point.

mod artifact;
mod build;
mod config;
mod doctor;
mod emit;
mod error;
mod help;
mod operation;
mod parley;
mod schema;
mod schema_diff_format;
mod schema_sdl_input;
mod target;
mod target_descriptor;
mod target_executor;

use error::CliError;
use help::{print_doctor_help, print_help, print_normalize_sdl_help};
use parley::Output;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

const EXIT_OK: u8 = 0;
const EXIT_FAILURE: u8 = 1;
const RUST_NATIVE_EXECUTION_MODE: &str = "rust-native";

fn main() -> ExitCode {
    ExitCode::from(parley::execute(env::args_os().skip(1)))
}

fn run(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_help());
            Ok(EXIT_OK)
        }
        Some("normalize-sdl") if wants_help(args) => {
            output.text(print_normalize_sdl_help());
            Ok(EXIT_OK)
        }
        Some("normalize-sdl") => schema::run_normalize_sdl_command(args, output),
        Some("doctor") if wants_help(args) => {
            output.text(print_doctor_help());
            Ok(EXIT_OK)
        }
        Some("doctor") => doctor::run_doctor_command(args, output),
        Some("build") => build::run_build_command(args, output),
        Some("config") => config::run_config_command(args, output),
        Some("target") => target::run_target_command(args, output),
        Some("schema") => schema::run_schema_command(args, output),
        Some("emit") => emit::run_emit_command(args, output),
        Some("operation") => operation::run_operation_command(args, output),
        Some("version") | Some("--version") | Some("-V") => {
            output.text(env!("CARGO_PKG_VERSION"));
            Ok(EXIT_OK)
        }
        Some(command) => Err(CliError::usage(format!("unknown command '{command}'"))),
    }
}

#[derive(Default)]
struct ParsedOptions {
    schema: Option<PathBuf>,
    config: Option<PathBuf>,
    old_schema: Option<PathBuf>,
    new_schema: Option<PathBuf>,
    revision: Option<String>,
    operation: Option<PathBuf>,
    out: Option<PathBuf>,
    metadata_out: Option<PathBuf>,
    codec_import: Option<String>,
    directive: Option<String>,
    changed: Vec<String>,
    changed_file: Option<PathBuf>,
    format: Option<String>,
    profile: Option<String>,
    version_directive: Option<String>,
    check_version: bool,
    breaking_only: bool,
    exit_code: bool,
    json: bool,
    hash: bool,
}

impl ParsedOptions {
    fn required_schema(&self, command: &str) -> Result<PathBuf, CliError> {
        self.schema
            .clone()
            .ok_or_else(|| CliError::usage(format!("missing --schema for `{command}`")))
    }

    fn required_operation(&self, command: &str) -> Result<PathBuf, CliError> {
        self.operation
            .clone()
            .ok_or_else(|| CliError::usage(format!("missing --operation for `{command}`")))
    }

    fn required_out(&self, command: &str) -> Result<PathBuf, CliError> {
        self.out
            .clone()
            .ok_or_else(|| CliError::usage(format!("missing --out for `{command}`")))
    }

    fn required_directive(&self, command: &str) -> Result<String, CliError> {
        self.directive
            .clone()
            .ok_or_else(|| CliError::usage(format!("missing --directive for `{command}`")))
    }

    fn output_format(&self) -> Result<OutputFormat, CliError> {
        if self.json {
            return Ok(OutputFormat::Json);
        }

        match self.format.as_deref().unwrap_or("text") {
            "text" | "markdown" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            "summary" => Ok(OutputFormat::Summary),
            format => Err(CliError::usage(format!(
                "unknown output format '{format}'; expected text, markdown, json, or summary"
            ))),
        }
    }

    fn diff_profile(&self) -> Result<wesley_core::DiffProfile, CliError> {
        match self.profile.as_deref().unwrap_or("graphql") {
            "graphql" => Ok(wesley_core::DiffProfile::Graphql),
            "json-wire" => Ok(wesley_core::DiffProfile::JsonWire),
            profile => Err(CliError::usage(format!(
                "unknown diff profile '{profile}'; expected graphql or json-wire"
            ))),
        }
    }

    fn version_check_directive(&self) -> Result<Option<String>, CliError> {
        if self.check_version {
            self.version_directive
                .clone()
                .or_else(|| self.directive.clone())
                .ok_or_else(|| {
                    CliError::usage("missing --version-directive for `schema diff --check-version`")
                })
                .map(Some)
        } else if self.version_directive.is_some() {
            Err(CliError::usage(
                "--version-directive requires --check-version",
            ))
        } else {
            Ok(None)
        }
    }
}

/// Normalize value-taking aliases before either parsing a command or declaring its inputs.
fn canonical_option(option: &str) -> &str {
    match option {
        "-s" => "--schema",
        "-o" => "--operation",
        "-d" => "--directive",
        other => other,
    }
}

fn parse_options(args: &[String], command: &str) -> Result<ParsedOptions, CliError> {
    let mut options = ParsedOptions::default();
    let mut index = 0;

    while let Some(option) = args.get(index) {
        match canonical_option(option) {
            "--schema" => {
                index += 1;
                let schema = PathBuf::from(required_value(args, index, "--schema")?);
                if options.schema.replace(schema).is_some() {
                    return Err(CliError::usage("pass only one schema file with --schema"));
                }
            }
            "--config" if command.starts_with("config ") || command.starts_with("schema ") => {
                index += 1;
                options.config = Some(PathBuf::from(required_value(args, index, "--config")?));
            }
            "--config" => {
                return Err(CliError::usage(format!(
                    "unknown option '--config' for `{command}`"
                )));
            }
            "--changed" if command == "config changed-schemas" => {
                index += 1;
                options
                    .changed
                    .push(required_value(args, index, "--changed")?);
            }
            "--changed" => {
                return Err(CliError::usage(format!(
                    "unknown option '--changed' for `{command}`"
                )));
            }
            "--changed-file" if command == "config changed-schemas" => {
                index += 1;
                options.changed_file = Some(PathBuf::from(required_value(
                    args,
                    index,
                    "--changed-file",
                )?));
            }
            "--changed-file" => {
                return Err(CliError::usage(format!(
                    "unknown option '--changed-file' for `{command}`"
                )));
            }
            "--old" => {
                index += 1;
                options.old_schema = Some(PathBuf::from(required_value(args, index, "--old")?));
            }
            "--new" => {
                index += 1;
                options.new_schema = Some(PathBuf::from(required_value(args, index, "--new")?));
            }
            "--against" | "--base" => {
                index += 1;
                let revision = required_value(args, index, option)?;
                if options.revision.replace(revision).is_some() {
                    return Err(CliError::usage(
                        "pass only one Git revision with --against or --base",
                    ));
                }
            }
            "--operation" => {
                index += 1;
                options.operation =
                    Some(PathBuf::from(required_value(args, index, "--operation")?));
            }
            "--out" => {
                index += 1;
                options.out = Some(PathBuf::from(required_value(args, index, "--out")?));
            }
            "--metadata-out" if command.starts_with("emit ") => {
                index += 1;
                options.metadata_out = Some(PathBuf::from(required_value(
                    args,
                    index,
                    "--metadata-out",
                )?));
            }
            "--metadata-out" => {
                return Err(CliError::usage(format!(
                    "unknown option '--metadata-out' for `{command}`"
                )));
            }
            "--codec-import"
                if command == "emit le-binary-typescript" || command == "emit le-binary-rust" =>
            {
                index += 1;
                options.codec_import = Some(required_value(args, index, "--codec-import")?);
            }
            "--codec-import" => {
                return Err(CliError::usage(format!(
                    "unknown option '--codec-import' for `{command}`"
                )));
            }
            "--directive" => {
                index += 1;
                let name = required_value(args, index, "--directive")?;
                let name = name.trim_start_matches('@').to_string();
                if name.is_empty() {
                    return Err(CliError::usage("missing directive name for --directive"));
                }
                options.directive = Some(name);
            }
            "--format" => {
                index += 1;
                options.format = Some(required_value(args, index, "--format")?);
            }
            "--profile" if command == "schema diff" => {
                index += 1;
                options.profile = Some(required_value(args, index, "--profile")?);
            }
            "--profile" => {
                return Err(CliError::usage(format!(
                    "unknown option '--profile' for `{command}`"
                )));
            }
            "--version-directive" if command == "schema diff" => {
                index += 1;
                let name = required_value(args, index, "--version-directive")?;
                let name = name.trim_start_matches('@').to_string();
                if name.is_empty() {
                    return Err(CliError::usage(
                        "missing directive name for --version-directive",
                    ));
                }
                options.version_directive = Some(name);
            }
            "--version-directive" => {
                return Err(CliError::usage(format!(
                    "unknown option '--version-directive' for `{command}`"
                )));
            }
            "--check-version" if command == "schema diff" => {
                options.check_version = true;
            }
            "--check-version" => {
                return Err(CliError::usage(format!(
                    "unknown option '--check-version' for `{command}`"
                )));
            }
            "--breaking-only" => {
                options.breaking_only = true;
            }
            "--exit-code" => {
                options.exit_code = true;
            }
            "--json" => {
                options.json = true;
            }
            "--hash" if command == "normalize-sdl" => {
                options.hash = true;
            }
            "--hash" => {
                return Err(CliError::usage(format!(
                    "unknown option '--hash' for `{command}`"
                )));
            }
            "--help" | "-h" => {
                return Err(CliError::usage(format!(
                    "`{command}` does not have nested help yet; run `wesley --help`"
                )));
            }
            value if value.starts_with('-') => {
                return Err(CliError::usage(format!(
                    "unknown option '{value}' for `{command}`"
                )));
            }
            value => {
                return Err(CliError::usage(format!(
                    "unexpected argument '{value}' for `{command}`"
                )));
            }
        }

        index += 1;
    }

    Ok(options)
}

fn command_and_args(args: &[String]) -> (Option<&str>, &[String]) {
    let mut words = args.iter();
    (words.next().map(String::as_str), words.as_slice())
}

fn wants_help(args: &[String]) -> bool {
    args.iter()
        .any(|argument| argument == "--help" || argument == "-h")
}

fn required_value(args: &[String], index: usize, option: &str) -> Result<String, CliError> {
    let Some(value) = args.get(index) else {
        return Err(CliError::usage(format!("missing value for {option}")));
    };

    if value.starts_with('-') && !(option == "--schema" && value == "-") {
        return Err(CliError::usage(format!("missing value for {option}")));
    }

    Ok(value.clone())
}

fn read_file(output: &mut Output, path: &Path, label: &str) -> Result<String, CliError> {
    let result = fs::read_to_string(path).map_err(|source| CliError::Io {
        label: label.to_string(),
        path: path.to_path_buf(),
        source: source.to_string(),
    });
    output.input(path, label, &result)?;
    result
}

#[derive(Clone, Copy)]
enum OutputFormat {
    Text,
    Json,
    Summary,
}
