//! Declared per-root-type SemVer validation against structural schema diffs.

use super::root_types::diff_root_types;
use super::{ChangeKind, DiffProfile, RootTypeDelta, SemverBump};
use crate::domain::ir::{TypeDefinition, TypeKind, WesleyIR};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use thiserror::Error;

/// Parsed `MAJOR.MINOR.PATCH` semantic version.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SemverVersion {
    /// Major version component.
    pub major: u64,
    /// Minor version component.
    pub minor: u64,
    /// Patch version component.
    pub patch: u64,
}

impl SemverVersion {
    /// Parses a strict `MAJOR.MINOR.PATCH` semantic version string.
    ///
    /// # Errors
    ///
    /// Returns [`VersionCheckError::InvalidSemver`] when `input` does not have
    /// three dot-separated non-negative integers without leading zeros.
    ///
    /// # Panics
    ///
    /// This function does not intentionally panic.
    pub fn parse(input: &str, type_name: &str, directive: &str) -> Result<Self, VersionCheckError> {
        let mut parts = input.split('.');
        let (Some(major_str), Some(minor_str), Some(patch_str), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(VersionCheckError::InvalidSemver {
                type_name: type_name.to_owned(),
                directive: directive.to_owned(),
                value: input.to_owned(),
            });
        };

        let major =
            parse_semver_component(major_str).ok_or_else(|| VersionCheckError::InvalidSemver {
                type_name: type_name.to_owned(),
                directive: directive.to_owned(),
                value: input.to_owned(),
            })?;
        let minor =
            parse_semver_component(minor_str).ok_or_else(|| VersionCheckError::InvalidSemver {
                type_name: type_name.to_owned(),
                directive: directive.to_owned(),
                value: input.to_owned(),
            })?;
        let patch =
            parse_semver_component(patch_str).ok_or_else(|| VersionCheckError::InvalidSemver {
                type_name: type_name.to_owned(),
                directive: directive.to_owned(),
                value: input.to_owned(),
            })?;

        Ok(Self {
            major,
            minor,
            patch,
        })
    }

    /// Computes the SemVer bump from `previous` to `self`.
    ///
    /// Returns `None` when `self < previous` (a version downgrade).
    pub fn bump_from(self, previous: Self) -> Option<SemverBump> {
        if self < previous {
            return None;
        }
        if self == previous {
            return Some(SemverBump::None);
        }
        if self.major > previous.major {
            Some(SemverBump::Major)
        } else if self.minor > previous.minor {
            Some(SemverBump::Minor)
        } else {
            Some(SemverBump::Patch)
        }
    }
}

impl fmt::Display for SemverVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Errors produced when reading or validating declared root-type versions.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum VersionCheckError {
    /// No directive name was supplied.
    #[error("version directive name must not be empty")]
    EmptyDirectiveName,
    /// No root object type in either schema carried the version directive.
    #[error("no root object type carries @{directive}")]
    NoVersionedRootTypes {
        /// Directive name (without `@`).
        directive: String,
    },
    /// The version directive on a root type did not supply a readable version string.
    #[error("invalid @{directive} on root type {type_name}: {detail}")]
    InvalidDirectiveArgument {
        /// Root object type name.
        type_name: String,
        /// Directive name (without `@`).
        directive: String,
        /// Explanation of what was expected.
        detail: String,
    },
    /// The declared version string was not valid `MAJOR.MINOR.PATCH` SemVer.
    #[error("invalid SemVer '{value}' in @{directive} on root type {type_name}")]
    InvalidSemver {
        /// Root object type name.
        type_name: String,
        /// Directive name (without `@`).
        directive: String,
        /// Observed raw version string.
        value: String,
    },
}

/// Version-check result for one versioned root (`OBJECT`) type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RootVersionCheck {
    /// Root object type name.
    pub name: String,
    /// Declared version in the old schema, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub old_version: Option<String>,
    /// Declared version in the new schema, if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_version: Option<String>,
    /// SemVer bump required by the diff profile.
    pub required_bump: SemverBump,
    /// SemVer bump declared by the version directive, if comparable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared_bump: Option<SemverBump>,
    /// Whether the declared version satisfies the required bump.
    pub passed: bool,
    /// Human-readable reason when `passed` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_reason: Option<String>,
}

/// Aggregated result of checking declared root-type versions across a schema diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[must_use]
pub struct SchemaVersionCheck {
    /// Directive name (without `@`) read for declared versions.
    pub directive: String,
    /// Diff profile used to determine required SemVer bumps.
    pub profile: DiffProfile,
    /// Per-root-type version check results, ordered by root type name.
    pub root_types: Vec<RootVersionCheck>,
    /// True when every checked root type satisfied its required SemVer bump.
    pub passed: bool,
}

/// Verifies each root (`OBJECT`) type's declared version directive against the
/// SemVer bump required by `profile`.
///
/// The named `directive_name` (with or without leading `@`) is excluded from
/// the structural diff so bumping the version directive itself does not trigger
/// a requirement for another bump.
///
/// # Errors
///
/// Returns [`VersionCheckError`] if `directive_name` is empty, no root object
/// type carries the directive in either schema, or a directive's version
/// argument is missing or not valid `MAJOR.MINOR.PATCH` SemVer.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn check_schema_versions(
    old_ir: &WesleyIR,
    new_ir: &WesleyIR,
    profile: DiffProfile,
    directive_name: &str,
) -> Result<SchemaVersionCheck, VersionCheckError> {
    let directive = directive_name.trim_start_matches('@');
    if directive.is_empty() {
        return Err(VersionCheckError::EmptyDirectiveName);
    }

    let stripped_old = strip_version_argument(old_ir, directive);
    let stripped_new = strip_version_argument(new_ir, directive);
    let root_deltas = diff_root_types(&stripped_old, &stripped_new, profile);
    let delta_by_name: BTreeMap<&str, &RootTypeDelta> = root_deltas
        .iter()
        .map(|delta| (delta.name.as_str(), delta))
        .collect();

    let old_objects = object_type_index(old_ir);
    let new_objects = object_type_index(new_ir);
    let root_names: BTreeSet<&str> = old_objects
        .keys()
        .copied()
        .chain(new_objects.keys().copied())
        .collect();

    let mut root_types = Vec::new();
    for root_name in root_names {
        let old_ty = old_objects.get(root_name).copied();
        // The new schema may hold the name as another kind (an interface or an input): that is a
        // change of kind, which must be judged as a change, not as a removal.
        let new_any = new_ir.types.iter().find(|ty| ty.name == root_name);
        let old_ver = old_ty
            .map(|ty| extract_declared_version(ty, directive))
            .transpose()?
            .flatten();
        let new_ver = new_any
            .map(|ty| extract_declared_version(ty, directive))
            .transpose()?
            .flatten();

        if old_ver.is_none() && new_ver.is_none() {
            continue;
        }

        let required_bump = delta_by_name
            .get(root_name)
            .map_or(SemverBump::None, |delta| required_bump_for_delta(delta));

        let new_state = match new_any {
            None => NewRootState::Removed,
            Some(_) => NewRootState::Present(new_ver),
        };

        root_types.push(evaluate_root_version(
            root_name,
            directive,
            old_ver,
            new_state,
            required_bump,
        ));
    }

    if root_types.is_empty() {
        return Err(VersionCheckError::NoVersionedRootTypes {
            directive: directive.to_owned(),
        });
    }

    let passed = root_types.iter().all(|entry| entry.passed);
    Ok(SchemaVersionCheck {
        directive: directive.to_owned(),
        profile,
        root_types,
        passed,
    })
}

enum NewRootState {
    Removed,
    Present(Option<SemverVersion>),
}

fn evaluate_root_version(
    root_name: &str,
    directive: &str,
    old_ver: Option<SemverVersion>,
    new_state: NewRootState,
    required_bump: SemverBump,
) -> RootVersionCheck {
    match (old_ver, new_state) {
        (Some(old_v), NewRootState::Present(Some(new_v))) => match new_v.bump_from(old_v) {
            None => RootVersionCheck {
                name: root_name.to_owned(),
                old_version: Some(old_v.to_string()),
                new_version: Some(new_v.to_string()),
                required_bump,
                declared_bump: None,
                passed: false,
                failure_reason: Some(format!(
                    "declared version {new_v} is lower than previous version {old_v}"
                )),
            },
            Some(declared) => {
                let passed = declared >= required_bump;
                let failure_reason = if passed {
                    None
                } else {
                    Some(format!(
                        "declared bump {} ({old_v} -> {new_v}) is below required {}",
                        declared.as_str(),
                        required_bump.as_str()
                    ))
                };
                RootVersionCheck {
                    name: root_name.to_owned(),
                    old_version: Some(old_v.to_string()),
                    new_version: Some(new_v.to_string()),
                    required_bump,
                    declared_bump: Some(declared),
                    passed,
                    failure_reason,
                }
            }
        },
        (Some(old_v), NewRootState::Present(None)) => RootVersionCheck {
            name: root_name.to_owned(),
            old_version: Some(old_v.to_string()),
            new_version: None,
            required_bump,
            declared_bump: None,
            passed: false,
            failure_reason: Some(format!(
                "@{directive} version directive removed (was {old_v})"
            )),
        },
        // Deleting a versioned root type is a breaking change. The type carries no version
        // afterwards, so no declared bump can satisfy it.
        (Some(old_v), NewRootState::Removed) => RootVersionCheck {
            name: root_name.to_owned(),
            old_version: Some(old_v.to_string()),
            new_version: None,
            required_bump: SemverBump::Major,
            declared_bump: None,
            passed: false,
            failure_reason: Some(format!(
                "root type removed (was {old_v}); deletion is breaking and cannot declare a new version"
            )),
        },
        (None, NewRootState::Present(Some(new_v))) => {
            if required_bump == SemverBump::None {
                RootVersionCheck {
                    name: root_name.to_owned(),
                    old_version: None,
                    new_version: Some(new_v.to_string()),
                    required_bump,
                    declared_bump: None,
                    passed: true,
                    failure_reason: None,
                }
            } else {
                RootVersionCheck {
                    name: root_name.to_owned(),
                    old_version: None,
                    new_version: Some(new_v.to_string()),
                    required_bump,
                    declared_bump: None,
                    passed: false,
                    failure_reason: Some(format!(
                        "root type changed (requires {}) without a previous @{directive} version",
                        required_bump.as_str()
                    )),
                }
            }
        }
        (None, NewRootState::Present(None) | NewRootState::Removed) => RootVersionCheck {
            name: root_name.to_owned(),
            old_version: None,
            new_version: None,
            required_bump,
            declared_bump: None,
            passed: true,
            failure_reason: None,
        },
    }
}

fn required_bump_for_delta(delta: &RootTypeDelta) -> SemverBump {
    if delta.kind == ChangeKind::Added {
        return SemverBump::None;
    }
    if let Some(bump) = delta.semver_bump {
        return bump;
    }
    if delta.breaking {
        return SemverBump::Major;
    }
    let description_only = delta.added_types.is_empty()
        && delta.removed_types.is_empty()
        && delta.modified_types.iter().all(|modification| {
            modification.kind_change.is_none()
                && modification.enum_value_changes.is_empty()
                && modification.union_member_changes.is_empty()
                && modification.implements_changes.is_empty()
                && modification.directive_changes.is_empty()
                && modification
                    .field_changes
                    .iter()
                    .all(|change| change.kind == ChangeKind::Description)
                && (modification.description_change.is_some()
                    || !modification.field_changes.is_empty())
        });
    if description_only {
        SemverBump::Patch
    } else {
        SemverBump::Minor
    }
}

/// Removes only the version argument of `directive` from every type, so every other argument
/// of the directive stays in the structural comparison.
fn strip_version_argument(ir: &WesleyIR, directive: &str) -> WesleyIR {
    let mut stripped = ir.clone();
    // Only object types carry a declared version, so only they lose it. A directive on any other
    // kind of type is a contract argument that stays in the comparison.
    for ty in stripped
        .types
        .iter_mut()
        .filter(|ty| ty.kind == TypeKind::Object)
    {
        let Some(serde_json::Value::Object(map)) = ty.directives.get_mut(directive) else {
            continue;
        };
        if map.contains_key("version") {
            map.remove("version");
        } else if map.len() == 1 {
            map.clear();
        }
        // A directive left with no arguments is the same as no directive, so adopting a first
        // version on an unversioned type is not reported as a structural change.
        if map.is_empty() {
            ty.directives.shift_remove(directive);
        }
    }
    stripped
}

/// Diffs two schemas with the declared version argument of `directive` removed, so a version
/// bump alone does not appear as a change in the structural diff. Other arguments still do.
#[must_use]
pub fn diff_schema_ir_ignoring_version(
    old_ir: &WesleyIR,
    new_ir: &WesleyIR,
    profile: DiffProfile,
    directive_name: &str,
) -> super::SchemaDelta {
    let directive = directive_name.trim_start_matches('@');
    super::diff_schema_ir_with_profile(
        &strip_version_argument(old_ir, directive),
        &strip_version_argument(new_ir, directive),
        profile,
    )
}

fn object_type_index(ir: &WesleyIR) -> BTreeMap<&str, &TypeDefinition> {
    ir.types
        .iter()
        .filter(|ty| ty.kind == TypeKind::Object)
        .map(|ty| (ty.name.as_str(), ty))
        .collect()
}

fn extract_declared_version(
    ty: &TypeDefinition,
    directive: &str,
) -> Result<Option<SemverVersion>, VersionCheckError> {
    let Some(raw) = ty.directives.get(directive) else {
        return Ok(None);
    };
    let version_str = match raw {
        serde_json::Value::Object(map) => {
            if let Some(value) = map.get("version") {
                value
                    .as_str()
                    .ok_or_else(|| VersionCheckError::InvalidDirectiveArgument {
                        type_name: ty.name.clone(),
                        directive: directive.to_owned(),
                        detail: "argument `version` must be a string".to_owned(),
                    })?
            } else if map.len() == 1 {
                map.values()
                    .next()
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| VersionCheckError::InvalidDirectiveArgument {
                        type_name: ty.name.clone(),
                        directive: directive.to_owned(),
                        detail: "single directive argument must be a string".to_owned(),
                    })?
            } else {
                return Err(VersionCheckError::InvalidDirectiveArgument {
                    type_name: ty.name.clone(),
                    directive: directive.to_owned(),
                    detail: "directive must supply a `version` string argument".to_owned(),
                });
            }
        }
        _ => {
            return Err(VersionCheckError::InvalidDirectiveArgument {
                type_name: ty.name.clone(),
                directive: directive.to_owned(),
                detail: "directive must supply a `version` string argument".to_owned(),
            });
        }
    };

    SemverVersion::parse(version_str, &ty.name, directive).map(Some)
}

fn parse_semver_component(component: &str) -> Option<u64> {
    if component.is_empty() || !component.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if component.len() > 1 && component.starts_with('0') {
        return None;
    }
    component.parse::<u64>().ok()
}
