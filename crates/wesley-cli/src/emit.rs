//! Generate a target artifact and report its destination after the writes succeed.
use super::{
    CliError, DEFAULT_CODEC_IMPORT, EXIT_OK, LE_BINARY_RUST_DEFAULT_CODEC_IMPORT,
    LE_BINARY_RUST_GENERATOR_NAME, LE_BINARY_TYPESCRIPT_GENERATOR_NAME, Output,
    RUST_GENERATOR_NAME, RUST_GENERATOR_VERSION, TYPESCRIPT_GENERATOR_NAME,
    TYPESCRIPT_GENERATOR_VERSION, at_input_path, emit_le_binary_rust, emit_le_binary_typescript,
    emit_rust_with_operations, emit_typescript_with_operations, list_schema_operations_sdl,
    lower_schema_sdl, parse_options, print_emit_help, read_file, wants_help,
    write_emit_metadata_if_requested, write_file,
};

pub(super) fn run_emit_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    match args.first().map(String::as_str) {
        None | Some("--help") | Some("-h") => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("rust") if wants_help(&args[1..]) => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("rust") => {
            let options = parse_options(&args[1..], "emit rust")?;
            let schema_path = options.required_schema("emit rust")?;
            let out_path = options.required_out("emit rust")?;
            let sdl = read_file(output, &schema_path, "schema")?;
            let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
            let operations = list_schema_operations_sdl(&sdl)
                .map_err(|error| at_input_path(&schema_path, error))?;
            let rust = emit_rust_with_operations(&ir, &operations);

            write_file(&out_path, &rust, "Rust output")?;
            write_emit_metadata_if_requested(
                options.metadata_out.as_deref(),
                &ir,
                RUST_GENERATOR_NAME,
                RUST_GENERATOR_VERSION,
            )?;
            if output.machine {
                output
                    .json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
            }
            Ok(EXIT_OK)
        }
        Some("typescript") if wants_help(&args[1..]) => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("typescript") => {
            let options = parse_options(&args[1..], "emit typescript")?;
            let schema_path = options.required_schema("emit typescript")?;
            let out_path = options.required_out("emit typescript")?;
            let sdl = read_file(output, &schema_path, "schema")?;
            let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
            let operations = list_schema_operations_sdl(&sdl)
                .map_err(|error| at_input_path(&schema_path, error))?;
            let typescript = emit_typescript_with_operations(&ir, &operations);

            write_file(&out_path, &typescript, "TypeScript output")?;
            write_emit_metadata_if_requested(
                options.metadata_out.as_deref(),
                &ir,
                TYPESCRIPT_GENERATOR_NAME,
                TYPESCRIPT_GENERATOR_VERSION,
            )?;
            if output.machine {
                output
                    .json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
            }
            Ok(EXIT_OK)
        }
        Some("le-binary-typescript") if wants_help(&args[1..]) => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("le-binary-typescript") => {
            let options = parse_options(&args[1..], "emit le-binary-typescript")?;
            let schema_path = options.required_schema("emit le-binary-typescript")?;
            let out_path = options.required_out("emit le-binary-typescript")?;
            let sdl = read_file(output, &schema_path, "schema")?;
            let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
            let operations = list_schema_operations_sdl(&sdl)
                .map_err(|error| at_input_path(&schema_path, error))?;
            let codec_import = options
                .codec_import
                .as_deref()
                .unwrap_or(DEFAULT_CODEC_IMPORT);
            let typescript = emit_le_binary_typescript(&ir, &operations, codec_import);

            write_file(&out_path, &typescript, "LE binary TypeScript output")?;
            write_emit_metadata_if_requested(
                options.metadata_out.as_deref(),
                &ir,
                LE_BINARY_TYPESCRIPT_GENERATOR_NAME,
                TYPESCRIPT_GENERATOR_VERSION,
            )?;
            if output.machine {
                output
                    .json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
            }
            Ok(EXIT_OK)
        }
        Some("le-binary-rust") if wants_help(&args[1..]) => {
            output.text(print_emit_help());
            Ok(EXIT_OK)
        }
        Some("le-binary-rust") => {
            let options = parse_options(&args[1..], "emit le-binary-rust")?;
            let schema_path = options.required_schema("emit le-binary-rust")?;
            let out_path = options.required_out("emit le-binary-rust")?;
            let sdl = read_file(output, &schema_path, "schema")?;
            let ir = lower_schema_sdl(&sdl).map_err(|error| at_input_path(&schema_path, error))?;
            let operations = list_schema_operations_sdl(&sdl)
                .map_err(|error| at_input_path(&schema_path, error))?;
            let codec_import = options
                .codec_import
                .as_deref()
                .unwrap_or(LE_BINARY_RUST_DEFAULT_CODEC_IMPORT);
            let rust = emit_le_binary_rust(&ir, &operations, codec_import);

            write_file(&out_path, &rust, "LE binary Rust output")?;
            write_emit_metadata_if_requested(
                options.metadata_out.as_deref(),
                &ir,
                LE_BINARY_RUST_GENERATOR_NAME,
                RUST_GENERATOR_VERSION,
            )?;
            if output.machine {
                output
                    .json(&serde_json::json!({"path":out_path,"metadata":options.metadata_out}))?;
            }
            Ok(EXIT_OK)
        }
        Some(command) => Err(CliError::usage(format!("unknown emit command '{command}'"))),
    }
}
