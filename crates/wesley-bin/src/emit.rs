//! Generate a target artifact and report its destination after the writes succeed.

mod toml;

use crate::artifact::{ensure_distinct_output_entries, write_file, write_file_checked};
use crate::error::{CliError, at_input_path};
use crate::help::print_emit_help;
use crate::parley::Output;
use crate::schema_sdl_input::read_schema_input;
use crate::{
    EXIT_OK, ParsedOptions, RUST_NATIVE_EXECUTION_MODE, command_and_args, parse_options, wants_help,
};
use std::path::{Path, PathBuf};
use wesley_core::{
    SchemaOperation, WesleyIR, compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl,
};
use wesley_emit_rust::{
    GENERATOR_NAME as RUST_GENERATOR_NAME, GENERATOR_VERSION as RUST_GENERATOR_VERSION,
    LE_BINARY_RUST_DEFAULT_CODEC_IMPORT, LE_BINARY_RUST_GENERATOR_NAME, emit_le_binary_rust,
    emit_rust_with_operations,
};
use wesley_emit_typescript::{
    DEFAULT_CODEC_IMPORT, GENERATOR_NAME as TYPESCRIPT_GENERATOR_NAME,
    GENERATOR_VERSION as TYPESCRIPT_GENERATOR_VERSION,
    LE_BINARY_GENERATOR_NAME as LE_BINARY_TYPESCRIPT_GENERATOR_NAME, emit_le_binary_typescript,
    emit_typescript_with_operations,
};

pub(super) fn run_emit_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("toml" | "rust" | "typescript" | "le-binary-typescript" | "le-binary-rust")
            if wants_help(args) =>
        {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("toml") => toml::emit(args, output),
        Some("rust") => emit_rust_command(args, output),
        Some("typescript") => emit_typescript_command(args, output),
        Some("le-binary-typescript") => emit_le_binary_typescript_command(args, output),
        Some("le-binary-rust") => emit_le_binary_rust_command(args, output),
        Some(command) => Err(CliError::usage(format!("unknown emit command '{command}'"))),
    }
}

struct PreparedEmit {
    options: ParsedOptions,
    out_path: PathBuf,
    ir: WesleyIR,
    operations: Vec<SchemaOperation>,
}

fn prepare_emit(
    args: &[String],
    output: &mut Output,
    command: &str,
) -> Result<PreparedEmit, CliError> {
    let options = parse_options(args, command)?;
    let schema_path = options.required_schema(command)?;
    let out_path = options.required_out(command)?;
    let input = read_schema_input(output, &schema_path)?;
    let ir = lower_schema_sdl(&input.sdl).map_err(|error| at_input_path(&input.path, error))?;
    let operations = list_schema_operations_sdl(&input.sdl)
        .map_err(|error| at_input_path(&input.path, error))?;
    Ok(PreparedEmit {
        options,
        out_path,
        ir,
        operations,
    })
}

fn emit_rust_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let prepared = prepare_emit(args, output, "emit rust")?;
    let rust = emit_rust_with_operations(&prepared.ir, &prepared.operations);

    write_emit_artifact(
        &prepared.out_path,
        &rust,
        "Rust output",
        prepared.options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        &prepared.out_path,
        prepared.options.metadata_out.as_deref(),
        &prepared.ir,
        RUST_GENERATOR_NAME,
        RUST_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(
            &serde_json::json!({"path":prepared.out_path,"metadata":prepared.options.metadata_out}),
        )?;
    }
    Ok(EXIT_OK)
}

fn emit_typescript_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let prepared = prepare_emit(args, output, "emit typescript")?;
    let typescript = emit_typescript_with_operations(&prepared.ir, &prepared.operations);

    write_emit_artifact(
        &prepared.out_path,
        &typescript,
        "TypeScript output",
        prepared.options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        &prepared.out_path,
        prepared.options.metadata_out.as_deref(),
        &prepared.ir,
        TYPESCRIPT_GENERATOR_NAME,
        TYPESCRIPT_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(
            &serde_json::json!({"path":prepared.out_path,"metadata":prepared.options.metadata_out}),
        )?;
    }
    Ok(EXIT_OK)
}

fn emit_le_binary_typescript_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let prepared = prepare_emit(args, output, "emit le-binary-typescript")?;
    let codec_import = prepared
        .options
        .codec_import
        .as_deref()
        .unwrap_or(DEFAULT_CODEC_IMPORT);
    let typescript = emit_le_binary_typescript(&prepared.ir, &prepared.operations, codec_import);

    write_emit_artifact(
        &prepared.out_path,
        &typescript,
        "LE binary TypeScript output",
        prepared.options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        &prepared.out_path,
        prepared.options.metadata_out.as_deref(),
        &prepared.ir,
        LE_BINARY_TYPESCRIPT_GENERATOR_NAME,
        TYPESCRIPT_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(
            &serde_json::json!({"path":prepared.out_path,"metadata":prepared.options.metadata_out}),
        )?;
    }
    Ok(EXIT_OK)
}

fn emit_le_binary_rust_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let prepared = prepare_emit(args, output, "emit le-binary-rust")?;
    let codec_import = prepared
        .options
        .codec_import
        .as_deref()
        .unwrap_or(LE_BINARY_RUST_DEFAULT_CODEC_IMPORT);
    let rust = emit_le_binary_rust(&prepared.ir, &prepared.operations, codec_import);

    write_emit_artifact(
        &prepared.out_path,
        &rust,
        "LE binary Rust output",
        prepared.options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        &prepared.out_path,
        prepared.options.metadata_out.as_deref(),
        &prepared.ir,
        LE_BINARY_RUST_GENERATOR_NAME,
        RUST_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(
            &serde_json::json!({"path":prepared.out_path,"metadata":prepared.options.metadata_out}),
        )?;
    }
    Ok(EXIT_OK)
}

fn write_emit_artifact(
    path: &Path,
    content: &str,
    label: &str,
    metadata_path: Option<&Path>,
) -> Result<(), CliError> {
    let Some(metadata_path) = metadata_path else {
        return write_file(path, content, label);
    };

    let check = || ensure_distinct_output_entries(path, metadata_path);
    check()?;
    write_file_checked(path, content, label, check)
}

fn write_emit_metadata_if_requested(
    artifact: &Path,
    path: Option<&Path>,
    ir: &WesleyIR,
    generator: &'static str,
    generator_version: &'static str,
) -> Result<(), CliError> {
    let Some(path) = path else {
        return Ok(());
    };

    let schema_hash = compute_registry_hash(ir)?;
    let schema_hash_qualified = format!("sha256:{schema_hash}");

    let metadata = EmitMetadata {
        schema_hash,
        schema_hash_qualified,
        generator,
        generator_version,
        execution_mode: RUST_NATIVE_EXECUTION_MODE,
    };
    let mut json = serde_json::to_string_pretty(&metadata)?;
    json.push('\n');

    // Creating either output's parent can make an alias resolve.
    write_file_checked(path, &json, "emit metadata", || {
        ensure_distinct_output_entries(artifact, path)
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct EmitMetadata {
    schema_hash: String,
    schema_hash_qualified: String,
    generator: &'static str,
    generator_version: &'static str,
    execution_mode: &'static str,
}
