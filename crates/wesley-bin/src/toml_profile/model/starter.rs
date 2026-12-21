//! Depth-first emission keeps dotted headers attached to the right array item.
use super::{Atom, Column, Model, Output, Table, Value};
use crate::TomlError;
use std::{
    collections::BTreeMap,
    io::{self, Write},
};
use wesley_core::{TypeDefinition, WesleyIR};

#[derive(PartialEq, Eq)]
enum Group {
    Value,
    Child,
    ArrayOfTables,
}

impl Column {
    fn group(&self) -> Group {
        match self.value {
            Value::Single(Atom::Table(_)) => Group::Child,
            Value::Array {
                array: Atom::Table(_),
            } => Group::ArrayOfTables,
            _ => Group::Value,
        }
    }
}

struct Starter<'a> {
    model: &'a Model,
    types: BTreeMap<&'a str, &'a TypeDefinition>,
    path: Vec<&'a str>,
    output: Output,
}

impl Model {
    pub(in crate::toml_profile) fn starter(&self, shape: &WesleyIR) -> Result<String, TomlError> {
        let mut starter = Starter {
            model: self,
            types: shape
                .types
                .iter()
                .map(|ty| (ty.name.as_str(), ty))
                .collect(),
            path: Vec::new(),
            output: Output::default(),
        };
        starter
            .output
            .write_all(b"# Placeholder values only. Review and replace before use.\n")
            .map_err(|_| TomlError::OutputLimit)?;
        starter.table(&self.root, Group::Child)?;
        starter.output.finish()
    }
}

impl<'a> Starter<'a> {
    fn table(&mut self, name: &'a str, group: Group) -> Result<(), TomlError> {
        let ty = self.types.get(name).copied().ok_or(TomlError::Profile)?;
        let table = self.model.tables.get(name).ok_or(TomlError::Profile)?;
        comment(&mut self.output, ty.description.as_deref()).map_err(|_| TomlError::OutputLimit)?;
        if !self.path.is_empty() {
            self.header(group).map_err(|_| TomlError::OutputLimit)?;
        }
        for group in [Group::Value, Group::Child, Group::ArrayOfTables] {
            self.group(table, ty, group)?;
        }
        Ok(())
    }

    fn header(&mut self, group: Group) -> io::Result<()> {
        let (open, close) = if group == Group::ArrayOfTables {
            ("[[", "]]")
        } else {
            ("[", "]")
        };
        write!(self.output, "{open}")?;
        for (index, part) in self.path.iter().enumerate() {
            if index != 0 {
                self.output.write_all(b".")?;
            }
            self.output.write_all(part.as_bytes())?;
        }
        writeln!(self.output, "{close}")
    }

    fn group(
        &mut self,
        table: &'a Table,
        ty: &TypeDefinition,
        group: Group,
    ) -> Result<(), TomlError> {
        for (key, column) in table.iter().filter(|(_, col)| col.group() == group) {
            let field = ty
                .fields
                .iter()
                .find(|f| f.name == column.field)
                .ok_or(TomlError::Profile)?;
            if group != Group::Value {
                self.output
                    .write_all(b"\n")
                    .map_err(|_| TomlError::OutputLimit)?;
            }
            comment(&mut self.output, field.description.as_deref())
                .map_err(|_| TomlError::OutputLimit)?;
            match &column.value {
                Value::Single(Atom::Table(name))
                | Value::Array {
                    array: Atom::Table(name),
                } => {
                    self.path.push(key);
                    self.table(name, column.group())?;
                    self.path.pop();
                }
                Value::Single(atom) | Value::Array { array: atom } => {
                    // The base name covers both a scalar and its list elements.
                    // Built-ins may have no declaration in the input.
                    let description = self
                        .types
                        .get(field.r#type.base.as_str())
                        .and_then(|ty| ty.description.as_deref());
                    comment(&mut self.output, description).map_err(|_| TomlError::OutputLimit)?;
                    self.scalar(key, atom, &column.value)?;
                }
            }
        }
        Ok(())
    }

    fn scalar(&mut self, key: &str, atom: &Atom, value: &Value) -> Result<(), TomlError> {
        let example = match atom {
            Atom::Int32 => "0",
            Atom::Boolean => "false",
            Atom::Id | Atom::String => "example",
            Atom::IsoDate => "2000-01-01",
            Atom::Sha256 => "0000000000000000000000000000000000000000000000000000000000000000",
            Atom::RelativePosixPath => "example/file",
            Atom::Enum(name) => self
                .model
                .enums
                .get(name)
                .and_then(|e| e.keys().next())
                .ok_or(TomlError::Profile)?,
            Atom::Table(_) => return Err(TomlError::Profile),
        };
        let (open, close) = match value {
            Value::Single(_) => ("", ""),
            Value::Array { .. } => ("[", "]"),
        };
        write!(self.output, "{key} = {open}").map_err(|_| TomlError::OutputLimit)?;
        if matches!(atom, Atom::Int32 | Atom::Boolean) {
            self.output.write_all(example.as_bytes())
        } else {
            quoted(&mut self.output, example)
        }
        .map_err(|_| TomlError::OutputLimit)?;
        writeln!(self.output, "{close}").map_err(|_| TomlError::OutputLimit)
    }
}

fn comment(output: &mut Output, description: Option<&str>) -> io::Result<()> {
    if let Some(text) = description {
        for line in text.split('\n') {
            output.write_all(b"# ")?;
            for ch in line.trim_end_matches('\r').chars() {
                scalar_char(output, ch)?;
            }
            output.write_all(b"\n")?;
        }
    }
    Ok(())
}

fn quoted(output: &mut Output, text: &str) -> io::Result<()> {
    output.write_all(b"\"")?;
    for ch in text.chars() {
        if matches!(ch, '\\' | '"') {
            output.write_all(b"\\")?;
        }
        scalar_char(output, ch)?;
    }
    output.write_all(b"\"")
}

fn scalar_char(output: &mut Output, ch: char) -> io::Result<()> {
    if ch.is_control() {
        write!(output, "\\u{:04X}", u32::from(ch))
    } else {
        write!(output, "{ch}")
    }
}
