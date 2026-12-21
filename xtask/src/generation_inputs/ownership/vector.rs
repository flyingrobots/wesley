//! Admit WG01 vectors only after a canonical encoding check, schema validation
//! and agreement between the recorded recipe and the entire output inventory.

use super::super::{
    canonical_bytes, closure, hex_id, read,
    recipe::{Recipe, Target},
    sha256,
};
use super::disk::Names;
use crate::Error;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsStr,
    path::Path,
};

const VECTOR_LIMIT: u64 = 262_144;
const SCHEMA: &str = include_str!("../../../../schemas/xtask-generation-vector-v1.schema.json");
const TOML_SCHEMA: &str =
    include_str!("../../../../schemas/xtask-generation-vector-v2.schema.json");

#[derive(Deserialize, Serialize)]
pub(super) struct Record {
    pub(super) target: String,
    pub(super) sha256: String,
}

pub(super) struct Vector {
    pub(super) digest: String,
    pub(super) files: BTreeMap<String, Record>,
    pub(super) inputs: BTreeMap<String, Value>,
}

fn invalid() -> Error {
    Error::Usage("invalid prior or regenerated input vector".into())
}

impl Vector {
    pub(super) fn prior(path: &Path, pin: &OsStr, names: &mut Names) -> Result<Self, Error> {
        let expected = hex_id(pin, 64, "prior digest")?;
        let bytes = read(path, VECTOR_LIMIT, "prior vector")?;
        let digest = sha256(&bytes);
        if digest != expected {
            return Err(Error::Usage("prior digest mismatch".into()));
        }
        let admitted = Self::canonical(&bytes, names)?;
        if admitted.inputs.get("profile") != Some(&json!("wesley-native/v1")) {
            return Err(Error::Usage("ownership requires a native v1 vector".into()));
        }
        Ok(admitted)
    }

    // Admission establishes shape and internal consistency only. The ownership
    // path above separately authenticates the bytes against the prior pin.
    pub(super) fn canonical(bytes: &[u8], names: &mut Names) -> Result<Self, Error> {
        if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > VECTOR_LIMIT {
            return Err(invalid());
        }
        let mut value: Value = serde_json::from_slice(bytes).map_err(|_| invalid())?;
        value.sort_all_objects();
        // A duplicate member cannot survive re-encoding, even with the same value.
        if canonical_bytes(&value)? != bytes {
            return Err(Error::Usage("noncanonical prior vector".into()));
        }
        let vector = Self::validate(value, sha256(bytes))?;
        for path in vector.files.keys() {
            names.output(path)?;
        }
        Ok(vector)
    }

    pub(super) fn generated(value: Value) -> Result<Self, Error> {
        let digest = sha256(&canonical_bytes(&value)?);
        Self::validate(value, digest)
    }

    fn validate(mut value: Value, digest: String) -> Result<Self, Error> {
        let source = match value.get("vectorVersion").and_then(Value::as_u64) {
            Some(1) => SCHEMA,
            Some(2) => TOML_SCHEMA,
            _ => return Err(invalid()),
        };
        let schema: Value = serde_json::from_str(source).map_err(|_| invalid())?;
        let validator = jsonschema::validator_for(&schema).map_err(|_| invalid())?;
        if !validator.is_valid(&value) {
            return Err(invalid());
        }
        let input = value.get("inputs").ok_or_else(invalid)?;
        let recipe = recorded_recipe(input)?;
        check_build(input, recipe.target)?;
        let files: BTreeMap<String, Record> =
            serde_json::from_value(value.get_mut("files").ok_or_else(invalid)?.take())
                .map_err(|_| invalid())?;
        let expected = recipe.products().collect::<BTreeSet<_>>();
        if files.keys().ne(expected) || files.values().any(|f| f.target != recipe.target.command())
        {
            return Err(Error::Usage(
                "prior file inventory or target mismatch".into(),
            ));
        }
        let mut inputs: BTreeMap<String, Value> =
            serde_json::from_value(value.get_mut("inputs").ok_or_else(invalid)?.take())
                .map_err(|_| invalid())?;
        inputs.insert(
            "sdlDigest".into(),
            value.get_mut("sdlDigest").ok_or_else(invalid)?.take(),
        );
        Ok(Self {
            digest,
            files,
            inputs,
        })
    }

    pub(super) fn changes(&self, prior: Option<&Self>) -> Vec<&str> {
        let Some(prior) = prior else {
            return Vec::new();
        };
        self.inputs
            .iter()
            .filter(|(key, value)| prior.inputs.get(*key) != Some(*value))
            .map(|(key, _)| key.as_str())
            .collect()
    }
}

fn recorded_recipe(input: &Value) -> Result<Recipe, Error> {
    let docs = input
        .get("documents")
        .and_then(Value::as_object)
        .ok_or_else(invalid)?;
    let documents: Vec<_> = docs
        .iter()
        .map(|(path, doc)| json!({"path":path,"imports":doc.get("imports")}))
        .collect();
    let mut raw =
        json!({"root":input.get("root"), "documents":documents, "target":input.get("target")});
    let options = input
        .get("options")
        .and_then(Value::as_object)
        .ok_or_else(invalid)?;
    for (key, value) in options {
        if !value.is_null() {
            raw.as_object_mut()
                .ok_or_else(invalid)?
                .insert(key.clone(), value.clone());
        }
    }
    let recipe = Recipe::parse(&canonical_bytes(&raw)?)?;
    if input.get("options") != Some(&recipe.options()) {
        return Err(invalid());
    }
    closure::ordered(&recipe)?;
    Ok(recipe)
}

fn check_build(input: &Value, target: Target) -> Result<(), Error> {
    let emitter = match target {
        Target::Toml => "wesley-emit-toml",
        Target::Rust => "wesley-emit-rust",
        Target::Typescript => "wesley-emit-typescript",
        Target::LeBinaryRust => "wesley-emit-rust:le-binary",
        Target::LeBinaryTypescript => "wesley-emit-typescript:le-binary",
    };
    if input.pointer("/emitter/name").and_then(Value::as_str) != Some(emitter)
        || input.pointer("/generator/version") != input.pointer("/emitter/version")
    {
        return Err(invalid());
    }
    for field in ["/generator/version", "/l1/version"] {
        let version = input
            .pointer(field)
            .and_then(Value::as_str)
            .ok_or_else(invalid)?;
        semver::Version::parse(version).map_err(|_| invalid())?;
    }
    for field in [
        "/scalarMappings/sha256",
        "/templates/sha256",
        "/emitter/sha256",
    ] {
        if input.pointer(field) != input.pointer("/generator/sha256") {
            return Err(invalid());
        }
    }
    Ok(())
}
