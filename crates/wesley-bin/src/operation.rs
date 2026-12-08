//! Resolve operation selections and directive arguments.

use crate::error::{CliError, at_input_path};
use crate::help::print_operation_help;
use crate::parley::Output;
use crate::schema_sdl_input::read_schema_input;
use crate::{EXIT_OK, command_and_args, parse_options, read_file, wants_help};
use wesley_core::{
    SelectionInput, extract_operation_directive_args, resolve_operation_selections,
    resolve_operation_selections_with_schema_input,
};

pub(super) fn run_operation_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_operation_help());
            Ok(EXIT_OK)
        }
        Some("selections" | "directive-args") if wants_help(args) => {
            output.text(print_operation_help());
            Ok(EXIT_OK)
        }
        Some("selections") => selections(args, output),
        Some("directive-args") => directive_args(args, output),
        Some(command) => Err(CliError::usage(format!(
            "unknown operation command '{command}'"
        ))),
    }
}

fn selections(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "operation selections")?;
    let operation_path = options.required_operation("operation selections")?;
    let operation_sdl = read_file(output, &operation_path, "operation")?;
    let selections = if let Some(schema_path) = options.schema.as_ref() {
        let schema_input = read_schema_input(output, schema_path)?;
        resolve_operation_selections_with_schema_input(&schema_input.sdl, &operation_sdl).map_err(
            |failure| {
                let path = match failure.input {
                    SelectionInput::Schema => &schema_input.path,
                    SelectionInput::Operation => &operation_path,
                };
                at_input_path(path, failure.error)
            },
        )?
    } else {
        resolve_operation_selections(&operation_sdl)
            .map_err(|error| at_input_path(&operation_path, error))?
    };

    if options.json || output.machine {
        output.json(&selections)?;
    } else {
        for selection in selections {
            output.text(selection);
        }
    }

    Ok(EXIT_OK)
}

fn directive_args(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "operation directive-args")?;
    let operation_path = options.required_operation("operation directive-args")?;
    let directive_name = options.required_directive("operation directive-args")?;
    let operation_sdl = read_file(output, &operation_path, "operation")?;
    let directives = extract_operation_directive_args(&operation_sdl, &directive_name)?;

    output.json(&directives)?;
    Ok(EXIT_OK)
}
