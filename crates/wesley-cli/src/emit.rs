//! Generate a target artifact and report its destination after the writes succeed.

use crate::artifact::{same_output_entry, write_file};
use crate::error::{CliError, at_input_path};
use crate::help::print_emit_help;
use crate::parley::Output;
use crate::{
    EXIT_OK, RUST_NATIVE_EXECUTION_MODE, command_and_args, parse_options, read_file, wants_help,
};
use std::path::Path;
use wesley_core::{WesleyIR, compute_registry_hash, list_schema_operations_sdl, lower_schema_sdl};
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
        Some("rust" | "typescript" | "le-binary-typescript" | "le-binary-rust")
            if wants_help(args) =>
        {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("rust") => emit_rust_command(args, output),
        Some("typescript") => emit_typescript_command(args, output),
        Some("le-binary-typescript") => emit_le_binary_typescript_command(args, output),
        Some("le-binary-rust") => emit_le_binary_rust_command(args, output),
        Some(command) => Err(CliError::usage(format!("unknown emit command '{command}'"))),
    }
}

fn emit_rust_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "emit rust")?;
    let schema_path = options.required_schema("emit rust")?;
    let out_path = options.required_out("emit rust")?;
    let sdl = read_file(output, &schema_path, "schema")?;
    let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let operations =
        list_schema_operations_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let rust = emit_rust_with_operations(&ir, &operations);

    write_emit_artifact(
        &out_path,
        &rust,
        "Rust output",
        options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        options.metadata_out.as_deref(),
        &ir,
        RUST_GENERATOR_NAME,
        RUST_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
    }
    Ok(EXIT_OK)
}

fn emit_typescript_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "emit typescript")?;
    let schema_path = options.required_schema("emit typescript")?;
    let out_path = options.required_out("emit typescript")?;
    let sdl = read_file(output, &schema_path, "schema")?;
    let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let operations =
        list_schema_operations_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let typescript = emit_typescript_with_operations(&ir, &operations);

    write_emit_artifact(
        &out_path,
        &typescript,
        "TypeScript output",
        options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        options.metadata_out.as_deref(),
        &ir,
        TYPESCRIPT_GENERATOR_NAME,
        TYPESCRIPT_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
    }
    Ok(EXIT_OK)
}

fn emit_le_binary_typescript_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "emit le-binary-typescript")?;
    let schema_path = options.required_schema("emit le-binary-typescript")?;
    let out_path = options.required_out("emit le-binary-typescript")?;
    let sdl = read_file(output, &schema_path, "schema")?;
    let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let operations =
        list_schema_operations_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let codec_import = options
        .codec_import
        .as_deref()
        .unwrap_or(DEFAULT_CODEC_IMPORT);
    let typescript = emit_le_binary_typescript(&ir, &operations, codec_import);

    write_emit_artifact(
        &out_path,
        &typescript,
        "LE binary TypeScript output",
        options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        options.metadata_out.as_deref(),
        &ir,
        LE_BINARY_TYPESCRIPT_GENERATOR_NAME,
        TYPESCRIPT_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
    }
    Ok(EXIT_OK)
}

fn emit_le_binary_rust_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "emit le-binary-rust")?;
    let schema_path = options.required_schema("emit le-binary-rust")?;
    let out_path = options.required_out("emit le-binary-rust")?;
    let sdl = read_file(output, &schema_path, "schema")?;
    let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let operations =
        list_schema_operations_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
    let codec_import = options
        .codec_import
        .as_deref()
        .unwrap_or(LE_BINARY_RUST_DEFAULT_CODEC_IMPORT);
    let rust = emit_le_binary_rust(&ir, &operations, codec_import);

    write_emit_artifact(
        &out_path,
        &rust,
        "LE binary Rust output",
        options.metadata_out.as_deref(),
    )?;
    write_emit_metadata_if_requested(
        options.metadata_out.as_deref(),
        &ir,
        LE_BINARY_RUST_GENERATOR_NAME,
        RUST_GENERATOR_VERSION,
    )?;
    if output.machine {
        output.json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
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

    let ensure_distinct_destinations = || {
        if same_output_entry(path, metadata_path) {
            return Err(CliError::usage(
                "--out and --metadata-out must name different output files",
            ));
        }
        Ok(())
    };

    ensure_distinct_destinations()?;
    write_file(path, content, label)?;
    // Creating the artifact can make another spelling or a symbolic link resolve.
    ensure_distinct_destinations()
}

fn write_emit_metadata_if_requested(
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

    write_file(path, &json, "emit metadata")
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
