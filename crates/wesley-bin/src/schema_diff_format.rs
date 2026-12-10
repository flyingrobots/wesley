//! Formatting for `wesley schema diff` and declared-version checks.

use crate::OutputFormat;
use crate::error::CliError;
use crate::parley::Output;
use wesley_core::{
    DiffProfile, RootTypeDelta, RootVersionCheck, SchemaDelta, SchemaVersionCheck, SemverBump,
    TypeModification,
};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct FlatChange {
    breaking: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    semver_bump: Option<SemverBump>,
    description: String,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct DeltaWithVersionCheck<'a> {
    #[serde(flatten)]
    delta: &'a SchemaDelta,
    version_check: &'a SchemaVersionCheck,
}

pub(super) struct DiffFormatOptions {
    pub(super) output_format: OutputFormat,
    pub(super) profile: DiffProfile,
    pub(super) breaking_only: bool,
}

pub(super) fn print_schema_delta(
    output: &mut Output,
    delta: &SchemaDelta,
    version_check: Option<&SchemaVersionCheck>,
    format_options: DiffFormatOptions,
) -> Result<(), CliError> {
    let DiffFormatOptions {
        output_format,
        profile,
        breaking_only,
    } = format_options;
    let changes = flattened_delta_changes(
        &delta.added_types,
        &delta.removed_types,
        &delta.modified_types,
        breaking_only,
    );

    match output_format {
        OutputFormat::Text if !output.machine => {
            let mut text = format_delta_text(delta, &changes, profile, breaking_only);
            if let Some(check) = version_check {
                text.push_str("\n\n");
                text.push_str(&format_version_check_text(check));
            }
            output.text(text);
        }
        OutputFormat::Text | OutputFormat::Json if breaking_only => {
            if let Some(check) = version_check {
                output.json(&serde_json::json!({
                    "changes": changes,
                    "versionCheck": check,
                }))?;
            } else {
                output.json(&serde_json::json!({ "changes": changes }))?;
            }
        }
        OutputFormat::Text | OutputFormat::Json => {
            if let Some(check) = version_check {
                output.json(&DeltaWithVersionCheck {
                    delta,
                    version_check: check,
                })?;
            } else {
                output.json(delta)?;
            }
        }
        OutputFormat::Summary => {
            let mut summary = format_delta_summary(&changes, profile);
            if let Some(check) = version_check {
                summary.push_str("; ");
                summary.push_str(&format_version_check_summary(check));
            }
            output.text(summary);
        }
    }

    Ok(())
}

fn format_version_check_text(check: &SchemaVersionCheck) -> String {
    let mut lines = vec![format!("Version check (@{}):", check.directive)];
    for entry in &check.root_types {
        lines.push(format!("  {}", format_root_version_line(entry)));
    }
    lines.join("\n")
}

fn format_root_version_line(entry: &RootVersionCheck) -> String {
    let status = if entry.passed { "PASS" } else { "FAIL" };
    let range = match (&entry.old_version, &entry.new_version) {
        (Some(old_v), Some(new_v)) => format!("{old_v} -> {new_v}"),
        (None, Some(new_v)) => format!("new -> {new_v}"),
        (Some(old_v), None) => format!("{old_v} -> removed"),
        (None, None) => "none".to_string(),
    };
    match &entry.failure_reason {
        Some(reason) => format!(
            "{status}  {} ({range}, required: {}): {reason}",
            entry.name,
            entry.required_bump.as_str()
        ),
        None => format!(
            "{status}  {} ({range}, required: {})",
            entry.name,
            entry.required_bump.as_str()
        ),
    }
}

fn format_version_check_summary(check: &SchemaVersionCheck) -> String {
    let total = check.root_types.len();
    let failed = check
        .root_types
        .iter()
        .filter(|entry| !entry.passed)
        .count();
    if failed == 0 {
        format!("version check passed ({total} checked)")
    } else {
        format!("version check failed ({failed} of {total} failed)")
    }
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
