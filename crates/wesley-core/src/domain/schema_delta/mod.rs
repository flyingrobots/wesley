//! Schema delta data and L1 IR diffing.

use crate::domain::ir::{TypeDefinition, WesleyIR};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod enum_values;
mod fields;
mod root_types;
mod type_diff;
mod version_check;

pub use version_check::{
    RootVersionCheck, SchemaVersionCheck, SemverVersion, VersionCheckError, check_schema_versions,
    diff_schema_ir_ignoring_version,
};

/// Compatibility profile governing how schema changes are classified.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum DiffProfile {
    /// Standard GraphQL output compatibility rules (default).
    #[default]
    Graphql,
    /// JSON wire contract compatibility rules with SemVer bump classification.
    JsonWire,
}

/// SemVer bump level implied by a change under a SemVer-aware profile.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "camelCase")]
pub enum SemverBump {
    /// No version bump required.
    None,
    /// Patch bump (description-only changes).
    Patch,
    /// Minor bump (backward-compatible additive changes).
    Minor,
    /// Major bump (breaking wire changes).
    Major,
}

impl SemverBump {
    /// Returns the human-readable lowercase label for this SemVer bump.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Patch => "patch",
            Self::Minor => "minor",
            Self::Major => "major",
        }
    }
}

/// Machine-readable structural delta between two Wesley L1 schemas.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SchemaDelta {
    /// Types present in the new schema but absent from the old schema.
    pub added_types: Vec<TypeDelta>,
    /// Types present in the old schema but absent from the new schema.
    pub removed_types: Vec<TypeDelta>,
    /// Types present in both schemas whose L1 structure changed.
    pub modified_types: Vec<TypeModification>,
    /// Per-root (`OBJECT`) type deltas over each root type's transitive closure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub root_types: Vec<RootTypeDelta>,
    /// Highest SemVer bump across all changes when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
}

impl SchemaDelta {
    /// Returns true when the delta contains no structural changes.
    pub fn is_empty(&self) -> bool {
        self.added_types.is_empty()
            && self.removed_types.is_empty()
            && self.modified_types.is_empty()
    }

    /// Returns true when any change in the delta is classified as breaking.
    pub fn has_breaking_changes(&self) -> bool {
        self.added_types.iter().any(|change| change.breaking)
            || self.removed_types.iter().any(|change| change.breaking)
            || self.modified_types.iter().any(|change| change.breaking)
    }
}

/// Structural delta grouped for one root (`OBJECT`) type over its transitive closure.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RootTypeDelta {
    /// Root object type name.
    pub name: String,
    /// Whether the root type itself was added, removed, or modified.
    pub kind: ChangeKind,
    /// Whether any change in this root type's closure is breaking.
    pub breaking: bool,
    /// Highest SemVer bump in this root type's closure when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
    /// Types added within this root type's closure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_types: Vec<TypeDelta>,
    /// Types removed within this root type's closure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed_types: Vec<TypeDelta>,
    /// Types modified within this root type's closure (including the root type itself).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modified_types: Vec<TypeModification>,
}

/// Added or removed type-level delta entry.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TypeDelta {
    /// Type name.
    pub name: String,
    /// Whether the change is breaking for schema consumers.
    pub breaking: bool,
    /// SemVer bump implied by this change when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
    /// Human-readable change description.
    pub description: String,
}

/// Structural changes for a type that exists in both schemas.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TypeModification {
    /// Type name.
    pub name: String,
    /// Whether any nested change is breaking.
    pub breaking: bool,
    /// Highest SemVer bump among nested changes when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
    /// Human-readable summary.
    pub description: String,
    /// Type description change, if the type's own description changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_change: Option<SchemaElementChange>,
    /// Type kind change, if the name was reused for a different GraphQL type family.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind_change: Option<TypeKindChange>,
    /// Field or input-field changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub field_changes: Vec<SchemaElementChange>,
    /// Enum value changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enum_value_changes: Vec<SchemaElementChange>,
    /// Union member changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub union_member_changes: Vec<SchemaElementChange>,
    /// Implemented interface changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements_changes: Vec<SchemaElementChange>,
    /// Type directive changes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub directive_changes: Vec<SchemaElementChange>,
}

/// Change in the GraphQL type family for a named type.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TypeKindChange {
    /// Previous kind.
    pub old_kind: crate::domain::ir::TypeKind,
    /// New kind.
    pub new_kind: crate::domain::ir::TypeKind,
    /// Whether the change is breaking for schema consumers.
    pub breaking: bool,
    /// SemVer bump implied by this change when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
    /// Human-readable change description.
    pub description: String,
}

/// A named nested schema element change.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SchemaElementChange {
    /// Element name.
    pub name: String,
    /// Added, removed, changed, or description.
    pub kind: ChangeKind,
    /// Whether the change is breaking for schema consumers.
    pub breaking: bool,
    /// SemVer bump implied by this change when using a SemVer-aware profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semver_bump: Option<SemverBump>,
    /// Human-readable change description.
    pub description: String,
}

/// Kind of structural change.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChangeKind {
    /// Element was added.
    Added,
    /// Element was removed.
    Removed,
    /// Element exists in both schemas but changed.
    Changed,
    /// Element's description changed.
    Description,
}

/// Computes the structural delta between two already-lowered L1 IR documents
/// using the default GraphQL compatibility profile.
pub fn diff_schema_ir(old_ir: &WesleyIR, new_ir: &WesleyIR) -> SchemaDelta {
    diff_schema_ir_with_profile(old_ir, new_ir, DiffProfile::Graphql)
}

/// Computes the structural delta between two already-lowered L1 IR documents
/// under the selected compatibility profile, grouped per root (`OBJECT`) type.
pub fn diff_schema_ir_with_profile(
    old_ir: &WesleyIR,
    new_ir: &WesleyIR,
    profile: DiffProfile,
) -> SchemaDelta {
    let mut delta = diff_flat_ir(old_ir, new_ir, profile);
    delta.root_types = root_types::diff_root_types(old_ir, new_ir, profile);
    delta
}

pub(super) fn diff_flat_ir(
    old_ir: &WesleyIR,
    new_ir: &WesleyIR,
    profile: DiffProfile,
) -> SchemaDelta {
    let old_types = type_map(&old_ir.types);
    let new_types = type_map(&new_ir.types);

    let added_types = new_types
        .keys()
        .filter(|name| !old_types.contains_key(*name))
        .map(|name| TypeDelta {
            name: (*name).to_string(),
            breaking: false,
            semver_bump: profile_bump(profile, SemverBump::Minor),
            description: format!("Type \"{name}\" added"),
        })
        .collect::<Vec<_>>();

    let removed_types = old_types
        .keys()
        .filter(|name| !new_types.contains_key(*name))
        .map(|name| TypeDelta {
            name: (*name).to_string(),
            breaking: true,
            semver_bump: profile_bump(profile, SemverBump::Major),
            description: format!("Type \"{name}\" removed"),
        })
        .collect::<Vec<_>>();

    let mut modified_types = Vec::new();
    for (name, new_type) in &new_types {
        let Some(old_type) = old_types.get(name) else {
            continue;
        };

        if let Some(modification) = type_diff::diff_type(
            old_type,
            new_type,
            old_ir.enum_value_directives.get(*name),
            new_ir.enum_value_directives.get(*name),
            profile,
        ) {
            modified_types.push(modification);
        }
    }

    let semver_bump = max_delta_bump(profile, &added_types, &removed_types, &modified_types);

    SchemaDelta {
        added_types,
        removed_types,
        modified_types,
        root_types: Vec::new(),
        semver_bump,
    }
}

pub(super) fn profile_bump(profile: DiffProfile, bump: SemverBump) -> Option<SemverBump> {
    match profile {
        DiffProfile::Graphql => None,
        DiffProfile::JsonWire => Some(bump),
    }
}

pub(super) fn max_delta_bump(
    profile: DiffProfile,
    added_types: &[TypeDelta],
    removed_types: &[TypeDelta],
    modified_types: &[TypeModification],
) -> Option<SemverBump> {
    if profile == DiffProfile::Graphql {
        return None;
    }
    let max_bump = added_types
        .iter()
        .filter_map(|change| change.semver_bump)
        .chain(removed_types.iter().filter_map(|change| change.semver_bump))
        .chain(
            modified_types
                .iter()
                .filter_map(|change| change.semver_bump),
        )
        .max()
        .unwrap_or(SemverBump::None);
    Some(max_bump)
}

fn type_map(types: &[TypeDefinition]) -> BTreeMap<&str, &TypeDefinition> {
    types
        .iter()
        .map(|type_def| (type_def.name.as_str(), type_def))
        .collect()
}
