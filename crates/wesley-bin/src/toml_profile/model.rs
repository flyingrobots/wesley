//! Bound the reachable table graph before materializing the TOML model.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use wesley_core::{Field, TypeDefinition, TypeKind, WesleyIR};

use super::{Names, Problem, TomlError};

type Table = BTreeMap<String, Column>;
type Members = BTreeMap<String, String>;

#[derive(Debug, Serialize)]
pub(super) struct Model {
    root: String,
    tables: BTreeMap<String, Table>,
    enums: BTreeMap<String, Members>,
}

#[derive(Debug, Serialize)]
struct Column {
    field: String,
    required: bool,
    value: Value,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum Value {
    Single(Atom),
    Array { array: Atom },
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum Atom {
    Int32,
    Boolean,
    String,
    Id,
    IsoDate,
    Sha256,
    RelativePosixPath,
    Enum(String),
    Table(String),
}

struct Projection<'a> {
    names: &'a Names<'a>,
    types: BTreeMap<&'a str, &'a TypeDefinition>,
    reachable: BTreeSet<&'a str>,
    path: BTreeSet<&'a str>,
    remaining: usize,
}

pub(super) fn project(ir: &WesleyIR, root: &str, names: &Names<'_>) -> Result<Model, TomlError> {
    let mut graph = Projection {
        names,
        types: ir.types.iter().map(|ty| (ty.name.as_str(), ty)).collect(),
        reachable: BTreeSet::new(),
        path: BTreeSet::new(),
        remaining: 4096,
    };
    let definition = graph.types.get(root).copied().ok_or(TomlError::Profile)?;
    if reserved_scalar(root) || !matches!(definition.kind, TypeKind::Object | TypeKind::InputObject)
    {
        return Err(names.reject(root, Problem::RootKind));
    }
    graph.visit(definition, root)?;
    graph.materialize(root)
}

impl<'a> Projection<'a> {
    fn visit(&mut self, ty: &'a TypeDefinition, via: &str) -> Result<(), TomlError> {
        if self.path.contains(ty.name.as_str()) {
            return Err(self.names.reject(via, Problem::Cycle));
        }
        if self.path.len() >= 32 {
            return Err(self.names.reject(via, Problem::Depth));
        }
        if ty.fields.is_empty() || ty.directives.contains_key("oneOf") {
            return Err(self.names.reject(via, Problem::UnsupportedType));
        }
        // Count every path, even when another field has already visited this type.
        self.remaining = self
            .remaining
            .checked_sub(ty.fields.len())
            .ok_or_else(|| self.names.reject(via, Problem::Expansion))?;
        self.path.insert(&ty.name);
        self.reachable.insert(&ty.name);
        for field in &ty.fields {
            let coordinate = format!("{}.{}", ty.name, field.name);
            if let Some(problem) = unsupported(field) {
                return Err(self.names.reject(&coordinate, problem));
            }
            self.visit_type(&field.r#type.base, &coordinate)?;
        }
        self.path.remove(ty.name.as_str());
        Ok(())
    }

    fn visit_type(&mut self, name: &str, via: &str) -> Result<(), TomlError> {
        let Some(ty) = self.types.get(name).copied() else {
            return scalar(name)
                .map(|_| ())
                .ok_or_else(|| self.names.reject(via, Problem::UnsupportedType));
        };
        if ty.kind != TypeKind::Scalar && reserved_scalar(name) {
            return Err(self.names.reject(via, Problem::UnsupportedType));
        }
        match ty.kind {
            TypeKind::Object | TypeKind::InputObject => self.visit(ty, via),
            TypeKind::Enum => {
                if ty.enum_values.is_empty() {
                    return Err(self.names.reject(via, Problem::UnsupportedType));
                }
                self.reachable.insert(&ty.name);
                Ok(())
            }
            TypeKind::Scalar if scalar(name).is_some() => Ok(()),
            _ => Err(self.names.reject(via, Problem::UnsupportedType)),
        }
    }

    fn materialize(&self, root: &str) -> Result<Model, TomlError> {
        let mut model = Model {
            root: root.to_owned(),
            tables: BTreeMap::new(),
            enums: BTreeMap::new(),
        };
        for name in &self.reachable {
            let ty = self.types.get(name).ok_or(TomlError::Profile)?;
            if ty.kind == TypeKind::Enum {
                model.enums.insert(ty.name.clone(), self.members(ty)?);
            } else {
                model.tables.insert(ty.name.clone(), self.table(ty)?);
            }
        }
        Ok(model)
    }

    fn table(&self, ty: &TypeDefinition) -> Result<Table, TomlError> {
        let mut table = Table::new();
        for field in &ty.fields {
            let coordinate = format!("{}.{}", ty.name, field.name);
            let wire = self.names.wire(&coordinate, &field.name);
            if let Some(previous) = table.get(&wire) {
                let first = format!("{}.{}", ty.name, previous.field);
                return Err(self.names.collision(wire, &first, &coordinate));
            }
            let atom = self.atom(&field.r#type.base)?;
            let value = if field.r#type.is_list {
                Value::Array { array: atom }
            } else {
                Value::Single(atom)
            };
            table.insert(
                wire,
                Column {
                    field: field.name.clone(),
                    required: !field.r#type.nullable,
                    value,
                },
            );
        }
        Ok(table)
    }

    fn atom(&self, name: &str) -> Result<Atom, TomlError> {
        match self.types.get(name).map(|ty| ty.kind) {
            Some(TypeKind::Enum) => Ok(Atom::Enum(name.to_owned())),
            Some(TypeKind::Object | TypeKind::InputObject) => Ok(Atom::Table(name.to_owned())),
            _ => scalar(name).ok_or(TomlError::Profile),
        }
    }

    fn members(&self, ty: &TypeDefinition) -> Result<Members, TomlError> {
        let mut members = Members::new();
        for member in &ty.enum_values {
            let coordinate = format!("{}.{member}", ty.name);
            let wire = self.names.enum_wire(&coordinate, member);
            if let Some(previous) = members.get(&wire) {
                let first = format!("{}.{previous}", ty.name);
                return Err(self.names.collision(wire, &first, &coordinate));
            }
            members.insert(wire, member.clone());
        }
        Ok(members)
    }
}

fn unsupported(field: &Field) -> Option<Problem> {
    if !field.arguments.is_empty() {
        Some(Problem::Arguments)
    } else if field.default_value.is_some() {
        Some(Problem::Default)
    } else if !field.r#type.list_wrappers.is_empty() {
        Some(Problem::NestedList)
    } else if field.r#type.is_list && field.r#type.list_item_nullable != Some(false) {
        Some(Problem::NullableElement)
    } else {
        None
    }
}

fn reserved_scalar(name: &str) -> bool {
    name == "Float" || scalar(name).is_some()
}

fn scalar(name: &str) -> Option<Atom> {
    match name {
        "Int" => Some(Atom::Int32),
        "Boolean" => Some(Atom::Boolean),
        "String" => Some(Atom::String),
        "ID" => Some(Atom::Id),
        "IsoDate" => Some(Atom::IsoDate),
        "Sha256" => Some(Atom::Sha256),
        "RelativePosixPath" => Some(Atom::RelativePosixPath),
        _ => None,
    }
}

mod schema;
mod starter;

const OUTPUT_LIMIT: usize = 4 * 1024 * 1024;

// Bound each write, including repeated descriptions, escaped enum samples and
// each segment of a dotted path. Never allocate the fully expanded string first.
#[derive(Default)]
struct Output(Vec<u8>);

impl std::io::Write for Output {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > OUTPUT_LIMIT.saturating_sub(self.0.len()) {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Output {
    fn finish(self) -> Result<String, TomlError> {
        String::from_utf8(self.0).map_err(|_| TomlError::Profile)
    }
}
