//! Normalize SDL, inspect schemas and compare schema revisions.

use crate::config::schema_path_or_manifest_default;
use crate::error::{CliError, at_input_path};
use crate::help::print_schema_help;
use crate::parley::Output;
use crate::schema_sdl_input::{SchemaSdlInput, read_schema_input};
use crate::{
    EXIT_FAILURE, EXIT_OK, OutputFormat, ParsedOptions, command_and_args, parse_options, read_file,
    wants_help,
};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};
use wesley_core::{
    DiffProfile, RootTypeDelta, SchemaDelta, SemverBump, TypeModification, compute_content_hash,
    compute_registry_hash, compute_type_hashes, diff_schema_ir_with_profile,
    list_schema_operations_sdl, lower_schema_sdl, normalize_schema_sdl,
};

pub(super) fn run_normalize_sdl_command(
    args: &[String],
    output: &mut Output,
) -> Result<u8, CliError> {
    let options = parse_options(args, "normalize-sdl")?;
    let schema_path = options.required_schema("normalize-sdl")?;
    let input = read_schema_input(output, &schema_path)?;
    let normalized =
        normalize_schema_sdl(&input.sdl).map_err(|error| at_input_path(&input.path, error))?;

    if options.hash {
        output.text(compute_content_hash(&normalized));
    } else {
        output.text(normalized);
    }

    Ok(EXIT_OK)
}

pub(super) fn run_schema_command(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let (command, args) = command_and_args(args);
    match command {
        None | Some("--help") | Some("-h") => {
            output.text(print_schema_help());
            Ok(EXIT_OK)
        }
        Some("lower" | "hash" | "operations" | "diff") if wants_help(args) => {
            output.text(print_schema_help());
            Ok(EXIT_OK)
        }
        Some("lower") => lower(args, output),
        Some("hash") => hash(args, output),
        Some("operations") => operations(args, output),
        Some("diff") => diff(args, output),
        Some(command) => Err(CliError::usage(format!(
            "unknown schema command '{command}'"
        ))),
    }
}

fn lower(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "schema lower")?;
    let schema_path = schema_path_or_manifest_default(output, &options, "schema lower")?;
    let input = read_schema_input(output, &schema_path)?;
    let ir = lower_schema_sdl(&input.sdl).map_err(|error| at_input_path(&input.path, error))?;
    output.json(&ir)?;
    Ok(EXIT_OK)
}

fn hash(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "schema hash")?;
    let schema_path = schema_path_or_manifest_default(output, &options, "schema hash")?;
    let input = read_schema_input(output, &schema_path)?;
    let ir = lower_schema_sdl(&input.sdl).map_err(|error| at_input_path(&input.path, error))?;
    let schema_hash = compute_registry_hash(&ir)?;

    if options.json || output.machine {
        let type_hashes = compute_type_hashes(&ir)?;
        output.json(&serde_json::json!({
            "schemaHash": schema_hash,
            "typeHashes": type_hashes,
        }))?;
    } else {
        output.text(schema_hash);
    }

    Ok(EXIT_OK)
}

fn operations(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "schema operations")?;
    let schema_path = schema_path_or_manifest_default(output, &options, "schema operations")?;
    let input = read_schema_input(output, &schema_path)?;
    let operations = list_schema_operations_sdl(&input.sdl)
        .map_err(|error| at_input_path(&input.path, error))?;

    output.json(&operations)?;
    Ok(EXIT_OK)
}

fn diff(args: &[String], output: &mut Output) -> Result<u8, CliError> {
    let options = parse_options(args, "schema diff")?;
    let profile = options.diff_profile()?;
    let output_format = options.output_format()?;
    let (old_input, new_input) = read_schema_diff_inputs(output, &options)?;
    let old_ir =
        lower_schema_sdl(&old_input.sdl).map_err(|error| at_input_path(&old_input.path, error))?;
    let new_ir =
        lower_schema_sdl(&new_input.sdl).map_err(|error| at_input_path(&new_input.path, error))?;
    let delta = diff_schema_ir_with_profile(&old_ir, &new_ir, profile);

    print_schema_delta(
        output,
        &delta,
        output_format,
        profile,
        options.breaking_only,
    )?;

    if options.exit_code && delta.has_breaking_changes() {
        Ok(EXIT_FAILURE)
    } else {
        Ok(EXIT_OK)
    }
}

fn read_schema_diff_inputs(
    output: &mut Output,
    options: &ParsedOptions,
) -> Result<(SchemaSdlInput, SchemaSdlInput), CliError> {
    let explicit_mode = options.old_schema.is_some() || options.new_schema.is_some();
    let git_mode = options.schema.is_some() || options.revision.is_some();

    match (explicit_mode, git_mode) {
        (true, true) => Err(CliError::usage(
            "`schema diff` accepts either --old/--new or --schema with --against/--base",
        )),
        (true, false) => {
            let old_schema_path = options
                .old_schema
                .clone()
                .ok_or_else(|| CliError::usage("missing --old for `schema diff`"))?;
            let new_schema_path = options
                .new_schema
                .clone()
                .ok_or_else(|| CliError::usage("missing --new for `schema diff`"))?;

            Ok((
                SchemaSdlInput {
                    path: old_schema_path.clone(),
                    sdl: read_file(output, &old_schema_path, "old schema")?,
                },
                SchemaSdlInput {
                    path: new_schema_path.clone(),
                    sdl: read_file(output, &new_schema_path, "new schema")?,
                },
            ))
        }
        (false, true) => {
            let schema_path = options
                .schema
                .clone()
                .ok_or_else(|| CliError::usage("missing --schema for `schema diff`"))?;
            if schema_path == Path::new("-") {
                return Err(CliError::usage(
                    "`schema diff` requires a file path for --schema, not `-`",
                ));
            }
            let revision = options
                .revision
                .as_deref()
                .ok_or_else(|| CliError::usage("missing --against or --base for `schema diff`"))?;

            let (revision_spec, old_sdl) = read_git_file(output, revision, &schema_path)?;
            Ok((
                SchemaSdlInput {
                    // The Git object expression that was read, so the label in a
                    // diagnostic can be passed to `git show` as is.
                    path: PathBuf::from(revision_spec),
                    sdl: old_sdl,
                },
                SchemaSdlInput {
                    path: schema_path.clone(),
                    sdl: read_file(output, &schema_path, "schema")?,
                },
            ))
        }
        (false, false) => Err(CliError::usage(
            "`schema diff` needs --old/--new or --schema with --against/--base",
        )),
    }
}

/// Reads `schema_path` at `revision`. Returns the Git object expression that was
/// read (`<revision>:<repository-relative path>`) and the file contents.
fn read_git_file(
    output: &mut Output,
    revision: &str,
    schema_path: &Path,
) -> Result<(String, String), CliError> {
    let absolute_schema_path = absolute_path(schema_path)?;
    let search_dir = absolute_schema_path
        .parent()
        .ok_or_else(|| CliError::Git("schema path has no parent directory".to_string()))?;
    let repo_root_text = git_stdout(search_dir, ["rev-parse", "--show-toplevel"])?;
    let repo_root = fs::canonicalize(repo_root_text.trim()).map_err(|source| {
        CliError::Git(format!(
            "failed to resolve Git repository root `{}`: {source}",
            repo_root_text.trim()
        ))
    })?;
    let relative_path = absolute_schema_path.strip_prefix(&repo_root).map_err(|_| {
        CliError::Git(format!(
            "schema file `{}` is outside Git repository `{}`",
            absolute_schema_path.display(),
            repo_root.display()
        ))
    })?;
    let git_path = relative_path.to_string_lossy().replace('\\', "/");
    let revision_spec = format!("{revision}:{git_path}");

    let result = git_stdout(&repo_root, ["show", revision_spec.as_str()]);
    output.input(Path::new(&revision_spec), "historical schema", &result)?;
    let contents = result?;
    Ok((revision_spec, contents))
}

fn absolute_path(path: &Path) -> Result<PathBuf, CliError> {
    let path = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .map_err(|source| CliError::Git(format!("failed to read current directory: {source}")))?
            .join(path)
    };

    fs::canonicalize(&path).map_err(|source| CliError::Io {
        label: "schema".to_string(),
        path,
        source: source.to_string(),
    })
}

fn git_stdout<const N: usize>(working_dir: &Path, args: [&str; N]) -> Result<String, CliError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(working_dir)
        .args(args)
        .output()
        .map_err(|source| CliError::Git(format!("failed to run git: {source}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(CliError::Git(format!(
            "git command failed in `{}`: {detail}",
            working_dir.display()
        )));
    }

    String::from_utf8(output.stdout)
        .map_err(|source| CliError::Git(format!("git output was not UTF-8: {source}")))
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct FlatChange {
    breaking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    semver_bump: Option<SemverBump>,
    description: String,
}

fn print_schema_delta(
    output: &mut Output,
    delta: &SchemaDelta,
    output_format: OutputFormat,
    profile: DiffProfile,
    breaking_only: bool,
) -> Result<(), CliError> {
    let changes = flattened_delta_changes(
        &delta.added_types,
        &delta.removed_types,
        &delta.modified_types,
        breaking_only,
    );

    match output_format {
        OutputFormat::Text if !output.machine => {
            output.text(format_delta_text(delta, &changes, profile, breaking_only));
        }
        OutputFormat::Text | OutputFormat::Json if breaking_only => {
            output.json(&serde_json::json!({ "changes": changes }))?;
        }
        OutputFormat::Text | OutputFormat::Json => {
            output.json(delta)?;
        }
        OutputFormat::Summary => output.text(format_delta_summary(&changes, profile)),
    }

    Ok(())
}

fn flattened_delta_changes(
    added_types: &[wesley_core::TypeDelta],
    removed_types: &[wesley_core::TypeDelta],
    modified_types: &[TypeModification],
    breaking_only: bool,
) -> Vec<FlatChange> {
    let mut changes = Vec::new();

    for change in removed_types {
        changes.push(flat_change(
            change.breaking,
            change.semver_bump,
            &change.description,
        ));
    }

    for modification in modified_types {
        if let Some(description_change) = &modification.description_change {
            changes.push(flat_change(
                description_change.breaking,
                description_change.semver_bump,
                &description_change.description,
            ));
        }
        if let Some(kind_change) = &modification.kind_change {
            changes.push(flat_change(
                kind_change.breaking,
                kind_change.semver_bump,
                &kind_change.description,
            ));
        }

        for list in [
            &modification.field_changes,
            &modification.enum_value_changes,
            &modification.union_member_changes,
            &modification.implements_changes,
            &modification.directive_changes,
        ] {
            for change in list {
                changes.push(flat_change(
                    change.breaking,
                    change.semver_bump,
                    &change.description,
                ));
            }
        }
    }

    for change in added_types {
        changes.push(flat_change(
            change.breaking,
            change.semver_bump,
            &change.description,
        ));
    }

    if breaking_only {
        changes.retain(|change| change.breaking);
    }

    changes
}

fn flat_change(breaking: bool, semver_bump: Option<SemverBump>, description: &str) -> FlatChange {
    FlatChange {
        breaking,
        semver_bump,
        description: description.to_string(),
    }
}

fn format_delta_text(
    delta: &SchemaDelta,
    flat_changes: &[FlatChange],
    profile: DiffProfile,
    breaking_only: bool,
) -> String {
    if delta.root_types.is_empty() {
        return format_flat_text(flat_changes, profile);
    }

    let mut sections = Vec::new();
    for root in &delta.root_types {
        let root_changes = flattened_delta_changes(
            &root.added_types,
            &root.removed_types,
            &root.modified_types,
            breaking_only,
        );
        if root_changes.is_empty() {
            continue;
        }
        sections.push(format_root_section(root, &root_changes, profile));
    }

    if sections.is_empty() {
        return "No changes detected.".to_string();
    }

    sections.join("\n\n")
}

fn format_root_section(
    root: &RootTypeDelta,
    changes: &[FlatChange],
    profile: DiffProfile,
) -> String {
    let header = match (profile, root.semver_bump) {
        (DiffProfile::JsonWire, Some(bump)) => format!("{} ({}):", root.name, bump.as_str()),
        _ => format!("{}:", root.name),
    };
    let mut lines = vec![header];
    for change in changes {
        lines.push(format!("  {}", format_change_line(change, profile)));
    }
    lines.join("\n")
}

fn format_flat_text(changes: &[FlatChange], profile: DiffProfile) -> String {
    if changes.is_empty() {
        return "No changes detected.".to_string();
    }

    changes
        .iter()
        .map(|change| format_change_line(change, profile))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_change_line(change: &FlatChange, profile: DiffProfile) -> String {
    let tag = match (profile, change.semver_bump) {
        (DiffProfile::JsonWire, Some(SemverBump::Major)) => "major   ",
        (DiffProfile::JsonWire, Some(SemverBump::Minor)) => "minor   ",
        (DiffProfile::JsonWire, Some(SemverBump::Patch)) => "patch   ",
        (DiffProfile::JsonWire, Some(SemverBump::None)) => "none    ",
        _ if change.breaking => "BREAKING",
        _ => "safe    ",
    };
    format!("{tag}  {}", change.description)
}

fn format_delta_summary(changes: &[FlatChange], profile: DiffProfile) -> String {
    if changes.is_empty() {
        return "No changes detected.".to_string();
    }

    if profile == DiffProfile::JsonWire {
        let major = changes
            .iter()
            .filter(|change| change.semver_bump == Some(SemverBump::Major))
            .count();
        let minor = changes
            .iter()
            .filter(|change| change.semver_bump == Some(SemverBump::Minor))
            .count();
        let patch = changes
            .iter()
            .filter(|change| change.semver_bump == Some(SemverBump::Patch))
            .count();
        let mut parts = Vec::new();
        if major > 0 {
            parts.push(format!("{major} major"));
        }
        if minor > 0 {
            parts.push(format!("{minor} minor"));
        }
        if patch > 0 {
            parts.push(format!("{patch} patch"));
        }
        return if parts.is_empty() {
            "No changes detected.".to_string()
        } else {
            parts.join(", ")
        };
    }

    let breaking = changes.iter().filter(|change| change.breaking).count();
    let safe = changes.len() - breaking;
    let mut parts = Vec::new();

    if breaking > 0 {
        parts.push(format!("{breaking} breaking"));
    }
    if safe > 0 {
        parts.push(format!("{safe} safe"));
    }

    parts.join(", ")
}
