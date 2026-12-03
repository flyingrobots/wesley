//! Indexes lowered schema types and fields for executable selection checks.

use super::{operation_error, operation_error_value};
use crate::domain::error::WesleyError;
use crate::domain::ir::{Field, TypeDefinition, TypeKind, WesleyIR};
use std::collections::{BTreeSet, HashMap};

pub(super) struct SchemaIndex<'a> {
    types: HashMap<&'a str, &'a TypeDefinition>,
}

impl<'a> SchemaIndex<'a> {
    pub(super) fn new(ir: &'a WesleyIR) -> Self {
        let types = ir
            .types
            .iter()
            .map(|type_def| (type_def.name.as_str(), type_def))
            .collect::<HashMap<_, _>>();
        Self { types }
    }

    pub(super) fn require_type(&self, name: &str) -> Result<&'a TypeDefinition, WesleyError> {
        self.types
            .get(name)
            .copied()
            .ok_or_else(|| operation_error_value(format!("Unknown selection parent type '{name}'")))
    }

    pub(super) fn type_kind(&self, name: &str) -> Option<TypeKind> {
        self.types.get(name).map(|type_def| type_def.kind)
    }

    pub(super) fn possible_runtime_types(
        &self,
        name: &str,
    ) -> Result<BTreeSet<String>, WesleyError> {
        let type_def = self.require_type(name)?;
        match type_def.kind {
            TypeKind::Object => Ok(BTreeSet::from([name.to_string()])),
            TypeKind::Interface => Ok(self
                .types
                .values()
                .filter(|candidate| {
                    candidate.kind == TypeKind::Object
                        && candidate
                            .implements
                            .iter()
                            .any(|interface| interface == name)
                })
                .map(|candidate| candidate.name.clone())
                .collect()),
            TypeKind::Union => Ok(type_def.union_members.iter().cloned().collect()),
            _ => operation_error(format!("Type '{name}' is not a composite fragment parent")),
        }
    }

    pub(super) fn field(
        &self,
        parent_type: &str,
        field_name: &str,
    ) -> Result<&'a Field, WesleyError> {
        let type_def = self.require_type(parent_type)?;
        type_def
            .fields
            .iter()
            .find(|field| field.name == field_name)
            .ok_or_else(|| {
                operation_error_value(format!(
                    "Type '{parent_type}' does not define selected field '{field_name}'"
                ))
            })
    }
}
