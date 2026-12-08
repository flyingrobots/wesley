//! Per-root (`OBJECT`) type transitive-closure diffing.

use super::{ChangeKind, DiffProfile, RootTypeDelta, diff_flat_ir, max_delta_bump};
use crate::domain::ir::{
    DirectiveDefinition, TypeDefinition, TypeKind, WesleyIR, build_type_closure_ir,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn diff_root_types(
    old_ir: &WesleyIR,
    new_ir: &WesleyIR,
    profile: DiffProfile,
) -> Vec<RootTypeDelta> {
    let old_type_index = type_index(old_ir);
    let new_type_index = type_index(new_ir);
    let old_dir_index = directive_index(old_ir);
    let new_dir_index = directive_index(new_ir);

    let root_names: BTreeSet<&str> = old_ir
        .types
        .iter()
        .chain(new_ir.types.iter())
        .filter(|ty| ty.kind == TypeKind::Object)
        .map(|ty| ty.name.as_str())
        .collect();

    let mut root_deltas = Vec::new();
    for root_name in root_names {
        let old_closure = build_type_closure_ir(old_ir, &old_type_index, &old_dir_index, root_name);
        let new_closure = build_type_closure_ir(new_ir, &new_type_index, &new_dir_index, root_name);
        let closure_delta = diff_flat_ir(&old_closure, &new_closure, profile);

        if closure_delta.is_empty() {
            continue;
        }

        let kind = if !old_type_index.contains_key(root_name) {
            ChangeKind::Added
        } else if !new_type_index.contains_key(root_name) {
            ChangeKind::Removed
        } else {
            ChangeKind::Changed
        };

        let breaking = closure_delta.has_breaking_changes();
        let semver_bump = max_delta_bump(
            profile,
            &closure_delta.added_types,
            &closure_delta.removed_types,
            &closure_delta.modified_types,
        );

        root_deltas.push(RootTypeDelta {
            name: root_name.to_owned(),
            kind,
            breaking,
            semver_bump,
            added_types: closure_delta.added_types,
            removed_types: closure_delta.removed_types,
            modified_types: closure_delta.modified_types,
        });
    }

    root_deltas
}

fn type_index(ir: &WesleyIR) -> BTreeMap<&str, &TypeDefinition> {
    ir.types.iter().map(|ty| (ty.name.as_str(), ty)).collect()
}

fn directive_index(ir: &WesleyIR) -> BTreeMap<&str, &DirectiveDefinition> {
    ir.directive_definitions
        .iter()
        .map(|def| (def.name.as_str(), def))
        .collect()
}
