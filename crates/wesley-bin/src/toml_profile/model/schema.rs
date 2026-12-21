//! Structural constraints are independent of the example values.
use super::{Atom, Model, Table, Value as ColumnValue};
use crate::TomlError;
use serde_json::{Map, Value, json};

impl Atom {
    fn constraint(&self) -> Value {
        match self {
            Self::Boolean => json!({"type":"boolean"}),
            Self::Int32 => json!({"type":"integer","minimum":i32::MIN,"maximum":i32::MAX}),
            Self::String | Self::Id => json!({"type":"string"}),
            Self::IsoDate => json!({"type":"string", "minLength":10, "maxLength":10,
                "pattern":"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$"}),
            Self::Sha256 => json!({"type":"string", "minLength":64, "maxLength":64,
                "pattern":"^[0-9a-f]{64}$"}),
            Self::RelativePosixPath => json!({"type":"string","minLength":1,
                "pattern":r"^[^/]+(/[^/]+)*$",
                "not":{"pattern":r"[:\\\u0000-\u001f\u007f-\u009f]|(^|/)\.{1,2}(/|$)"}}),
            Self::Enum(name) | Self::Table(name) => json!({"$ref": format!("#/$defs/{name}")}),
        }
    }
}

fn object(columns: &Table) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for (wire, column) in columns {
        if column.required {
            required.push(wire);
        }
        let schema = match &column.value {
            ColumnValue::Single(atom) => atom.constraint(),
            ColumnValue::Array { array } => json!({"type":"array","items":array.constraint()}),
        };
        properties.insert(wire.clone(), schema);
    }
    json!({"type":"object", "additionalProperties":false,"properties":properties,"required":required})
}

impl Model {
    pub(in crate::toml_profile) fn schema(&self) -> Result<String, TomlError> {
        let root = self.tables.get(&self.root).ok_or(TomlError::Profile)?;
        let mut schema = object(root);
        let mut definitions = Map::new();
        for (name, table) in &self.tables {
            if name != &self.root {
                definitions.insert(name.clone(), object(table));
            }
        }
        for (name, members) in &self.enums {
            let values = members.keys().collect::<Vec<_>>();
            definitions.insert(name.clone(), json!({"type":"string","enum":values}));
        }
        schema["$defs"] = Value::Object(definitions);
        schema["$schema"] = json!("https://json-schema.org/draft/2020-12/schema");
        schema.sort_all_objects();
        // One declaration per definition, independent of the reference fanout.
        let mut bytes = super::Output::default();
        serde_json::to_writer_pretty(&mut bytes, &schema).map_err(|_| TomlError::OutputLimit)?;
        std::io::Write::write_all(&mut bytes, b"\n").map_err(|_| TomlError::OutputLimit)?;
        bytes.finish()
    }
}
