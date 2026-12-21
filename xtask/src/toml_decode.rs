//! Read a reviewed Wesley schema and one original TOML document. Keep parser
//! spans and token variants until each value has satisfied its wire rule.
#![deny(clippy::arithmetic_side_effects)]

mod scalar;
mod spelling;

use crate::Error;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::File,
    io::{Read, Write},
    ops::Range,
};
use toml::{
    Spanned,
    de::{DeArray, DeTable, DeValue},
};

struct Contract<'a> {
    root: &'a Value,
    text: &'a str,
}

struct Failure {
    parser: &'static str,
    result: Value,
    span: Option<Range<usize>>,
}

fn invalid(path: &str, kind: &str, reason: &str, span: Option<Range<usize>>) -> Failure {
    let phase = match reason {
        "date" | "digest" | "path" => "semantic",
        "schema" => "unsupported",
        _ => "structural",
    };
    Failure {
        parser: "parsed",
        result: json!({"phase":phase,"path":path,"kind":kind,"reason":reason}),
        span,
    }
}

fn pointer(parent: &str, key: &str) -> String {
    format!("{parent}/{}", key.replace('~', "~0").replace('/', "~1"))
}

impl Contract<'_> {
    fn table(&self, table: &DeTable<'_>, rule: &Value, path: &str) -> Result<Value, Failure> {
        let (Some(properties), Some(required)) = (
            rule.get("properties").and_then(Value::as_object),
            rule.get("required").and_then(Value::as_array),
        ) else {
            return Err(invalid(path, "table", "schema", None));
        };
        if rule.get("additionalProperties") != Some(&Value::Bool(false)) {
            return Err(invalid(path, "table", "schema", None));
        }
        let mut values = Map::new();
        for (key, token) in table {
            let name = key.get_ref().as_ref();
            let member = pointer(path, name);
            let field = properties.get(name).ok_or_else(|| {
                invalid(
                    &member,
                    token.get_ref().type_str(),
                    "unknown",
                    Some(key.span()),
                )
            })?;
            values.insert(name.to_owned(), self.value(token, field, &member)?);
        }
        for name in required {
            let name = name
                .as_str()
                .ok_or_else(|| invalid(path, "table", "schema", None))?;
            if !values.contains_key(name) {
                return Err(invalid(&pointer(path, name), "missing", "required", None));
            }
        }
        Ok(Value::Object(values))
    }

    fn array(&self, sequence: &DeArray<'_>, rule: &Value, path: &str) -> Result<Value, Failure> {
        let child = rule
            .get("items")
            .ok_or_else(|| invalid(path, "array", "schema", None))?;
        let mut values = Vec::new();
        for (index, token) in sequence.iter().enumerate() {
            let member = format!("{path}/{index}");
            if token.get_ref().is_table()
                && !self
                    .text
                    .get(token.span())
                    .is_some_and(|v| v.starts_with("[["))
            {
                return Err(invalid(&member, "table", "array-table", Some(token.span())));
            }
            values.push(self.value(token, child, &member)?);
        }
        Ok(Value::Array(values))
    }

    fn value(
        &self,
        token: &Spanned<DeValue<'_>>,
        rule: &Value,
        path: &str,
    ) -> Result<Value, Failure> {
        let observed = token.get_ref();
        let reject = |why| invalid(path, observed.type_str(), why, Some(token.span()));
        let rule = if let Some(reference) = rule.get("$ref") {
            let name = reference
                .as_str()
                .and_then(|r| r.strip_prefix("#/$defs/"))
                .ok_or_else(|| reject("schema"))?;
            self.root
                .get("$defs")
                .and_then(|defs| defs.get(name))
                .ok_or_else(|| reject("schema"))?
        } else {
            rule
        };
        let expected = rule
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| reject("schema"))?;
        match (expected, observed) {
            ("object", DeValue::Table(v)) => self.table(v, rule, path),
            ("array", DeValue::Array(v)) => self.array(v, rule, path),
            ("boolean", DeValue::Boolean(v)) => Ok(Value::Bool(*v)),
            ("integer", DeValue::Integer(v)) => i32::from_str_radix(v.as_str(), v.radix())
                .map(Value::from)
                .map_err(|_| reject("range")),
            ("string", DeValue::String(v)) => match scalar::refusal(rule, v) {
                Some(reason) => Err(reject(reason)),
                None => Ok(Value::String(v.to_string())),
            },
            _ => Err(reject("type")),
        }
    }
}

fn decode(root: &Value, bytes: &[u8]) -> Result<Value, Failure> {
    let syntax = |span| Failure {
        parser: "syntax",
        result: json!({"phase":"syntax"}),
        span,
    };
    let text =
        std::str::from_utf8(bytes).map_err(|e| syntax(Some(e.valid_up_to()..e.valid_up_to())))?;
    let parsed = DeTable::parse(text).map_err(|e| syntax(e.span()))?;
    if let Some(range) = spelling::extension(text) {
        return Err(Failure {
            parser: "parsed",
            ..syntax(Some(range))
        });
    }
    Contract { root, text }.table(parsed.get_ref(), root, "")
}

fn read(path: &OsString, limit: u64) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(|e| Error::with_source("cannot read TOML fixture", e))?;
    if u64::try_from(bytes.len()).map_or(true, |size| size > limit) {
        return Err(Error::Usage(format!("fixture exceeds {limit} bytes")));
    }
    Ok(bytes)
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub(super) fn run(args: &[OsString]) -> Result<(), Error> {
    let [schema_path, input_path] = args else {
        return Err(Error::Usage("expected toml-decode SCHEMA FILE".into()));
    };
    let schema = read(schema_path, 4_194_304)?;
    let root: Value = serde_json::from_slice(&schema)
        .map_err(|e| Error::with_source("invalid JSON schema", e))?;
    if root.get("$schema").and_then(Value::as_str)
        != Some("https://json-schema.org/draft/2020-12/schema")
        || root.get("type").and_then(Value::as_str) != Some("object")
    {
        return Err(Error::Usage("expected a Wesley v1 schema".into()));
    }
    let input = read(input_path, 262_144)?;
    let (result, span, parser_phase, outcome) = match decode(&root, &input) {
        Ok(value) => (
            json!({"phase":"accepted","value":value}),
            None,
            "parsed",
            Ok(()),
        ),
        Err(failure) => (
            failure.result,
            failure.span,
            failure.parser,
            Err(Error::DecodeRefusal),
        ),
    };
    let report = json!({"_schema":{"id":"wesley.toml_decode","version":"1.0.0"},
        "decoder":"rust","parserPhase":parser_phase,"inputSha256":digest(&input),"schemaSha256":digest(&schema),
        "result":result,"span":span.map(|s|[s.start,s.end])});
    writeln!(std::io::stdout().lock(), "{report}")
        .map_err(|e| Error::with_source("cannot write TOML result", e))?;
    outcome
}
