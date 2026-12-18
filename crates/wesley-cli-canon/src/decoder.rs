//! Strict JSON decoder for `wesley.cli.canon/v1`.

use crate::{CanonError, CanonV1, FORMAT_V1, PROFILE_V1, validate_canon};
use serde::de::{self, Deserialize, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::fmt;

const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;
const MAX_JSON_DEPTH: usize = 64;
const ARBITRARY_PRECISION_NUMBER_KEY: &str = "$serde_json::private::Number";

/// Decodes and strictly validates a `wesley.cli.canon/v1` JSON document.
///
/// Rejects duplicate JSON keys before map conversion, nonfinite or unsupported
/// numbers, unknown fields, NUL bytes, trailing data, unsupported versions or
/// profiles, and semantic/reference violations.
///
/// # Errors
///
/// Returns [`CanonError`] if the input exceeds bounds, fails strict JSON
/// decoding, or violates any `wesley.cli.canon/v1` invariant.
///
/// # Panics
///
/// This function does not intentionally panic.
pub fn decode_strict_json(input: &str) -> Result<CanonV1, CanonError> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(CanonError::InputLimit {
            detail: format!(
                "input length {} exceeds maximum {MAX_INPUT_BYTES} bytes",
                input.len()
            ),
        });
    }

    let mut de = serde_json::Deserializer::from_str(input);
    let value = StrictSeed {
        depth: 0,
        path: "$".to_owned(),
    }
    .deserialize(&mut de)
    .map_err(map_serde_json_error)?;
    de.end().map_err(|err| CanonError::InvalidJson {
        detail: err.to_string(),
    })?;

    check_envelope_versions(&value)?;

    let canon: CanonV1 = serde_json::from_value(value).map_err(map_struct_error)?;
    validate_canon(&canon)
}

fn check_envelope_versions(value: &Value) -> Result<(), CanonError> {
    let Some(obj) = value.as_object() else {
        return Err(CanonError::InvalidJson {
            detail: "top-level Canon artifact must be a JSON object".to_owned(),
        });
    };
    if let Some(format_val) = obj.get("format") {
        let Some(format) = format_val.as_str() else {
            return Err(CanonError::InvalidContract {
                subject: "format".to_owned(),
                detail: "expected string `format`".to_owned(),
            });
        };
        if format != FORMAT_V1 {
            return Err(CanonError::UnsupportedFormat {
                found: format.to_owned(),
            });
        }
    }
    if let Some(profile_val) = obj.get("profile") {
        let Some(profile) = profile_val.as_str() else {
            return Err(CanonError::InvalidContract {
                subject: "profile".to_owned(),
                detail: "expected string `profile`".to_owned(),
            });
        };
        if profile != PROFILE_V1 {
            return Err(CanonError::UnsupportedProfile {
                found: profile.to_owned(),
            });
        }
    }
    Ok(())
}

fn map_serde_json_error(err: serde_json::Error) -> CanonError {
    let msg = err.to_string();
    if let Some(rest) = msg.strip_prefix("WESLEY_DUP_KEY:")
        && let Some((path, rest)) = rest.split_once('\t')
        && let Some((key, _)) = rest.split_once('\t')
    {
        return CanonError::DuplicateJsonKey {
            key: key.to_owned(),
            path: path.to_owned(),
        };
    }
    if let Some(rest) = msg.strip_prefix("WESLEY_BAD_NUM:")
        && let Some((path, rest)) = rest.split_once('\t')
        && let Some((detail, _)) = rest.split_once('\t')
    {
        return CanonError::InvalidNumber {
            path: path.to_owned(),
            detail: detail.to_owned(),
        };
    }
    if let Some(rest) = msg.strip_prefix("WESLEY_BAD_STR:")
        && let Some((path, rest)) = rest.split_once('\t')
        && let Some((detail, _)) = rest.split_once('\t')
    {
        return CanonError::InvalidString {
            path: path.to_owned(),
            detail: detail.to_owned(),
        };
    }
    if let Some(rest) = msg.strip_prefix("WESLEY_LIMIT:")
        && let Some((detail, _)) = rest.split_once('\t')
    {
        return CanonError::InputLimit {
            detail: detail.to_owned(),
        };
    }
    CanonError::InvalidJson { detail: msg }
}

fn map_struct_error(err: serde_json::Error) -> CanonError {
    let msg = err.to_string();
    if let Some(rest) = msg.strip_prefix("unknown field `")
        && let Some((field, _)) = rest.split_once('`')
    {
        return CanonError::UnknownField {
            field: field.to_owned(),
            path: "$".to_owned(),
        };
    }
    CanonError::InvalidJson { detail: msg }
}

struct StrictSeed {
    depth: usize,
    path: String,
}

impl<'de> DeserializeSeed<'de> for StrictSeed {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        if self.depth > MAX_JSON_DEPTH {
            return Err(de::Error::custom(format!(
                "WESLEY_LIMIT:JSON nesting depth exceeds {MAX_JSON_DEPTH}\t"
            )));
        }
        deserializer.deserialize_any(StrictVisitor {
            depth: self.depth,
            path: self.path,
        })
    }
}

struct StrictVisitor {
    depth: usize,
    path: String,
}

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a strict JSON value")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(v)))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(v)))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Err(de::Error::custom(format!(
            "WESLEY_BAD_NUM:{}\tnon-integer or nonfinite number `{v}`\t",
            self.path
        )))
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if v.contains('\0') {
            return Err(de::Error::custom(format!(
                "WESLEY_BAD_STR:{}\tstring contains NUL byte\t",
                self.path
            )));
        }
        Ok(Value::String(v.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut items = Vec::new();
        let mut idx = 0usize;
        while let Some(elem) = seq.next_element_seed(StrictSeed {
            depth: self.depth.saturating_add(1),
            path: format!("{}[{idx}]", self.path),
        })? {
            items.push(elem);
            idx = idx.saturating_add(1);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut out = Map::new();
        while let Some(token) = map.next_key::<KeyToken>()? {
            let key = match token {
                KeyToken::SyntheticNumber if out.is_empty() => {
                    let raw: String = map.next_value()?;
                    return decode_arbitrary_precision_number(&raw, &self.path);
                }
                KeyToken::SyntheticNumber => ARBITRARY_PRECISION_NUMBER_KEY.to_owned(),
                KeyToken::ObjectKey(key) => key,
            };
            if key.contains('\0') {
                return Err(de::Error::custom(format!(
                    "WESLEY_BAD_STR:{}\tJSON key contains NUL byte\t",
                    self.path
                )));
            }
            if out.contains_key(&key) {
                return Err(de::Error::custom(format!(
                    "WESLEY_DUP_KEY:{}\t{key}\t",
                    self.path
                )));
            }
            let val = map.next_value_seed(StrictSeed {
                depth: self.depth.saturating_add(1),
                path: format!("{}.{}", self.path, key),
            })?;
            out.insert(key, val);
        }
        Ok(Value::Object(out))
    }
}

/// Distinguishes a real JSON object key from `serde_json`'s synthetic number map
/// emitted when `serde_json/arbitrary_precision` is enabled by another workspace crate.
///
/// `serde_json::de::MapKey` implements `deserialize_newtype_struct` by calling
/// `visit_newtype_struct`, whereas `serde_json::number::NumberFieldDeserializer`
/// forwards `deserialize_newtype_struct` to `deserialize_any` and calls `visit_str`
/// with `$serde_json::private::Number`.
enum KeyToken {
    ObjectKey(String),
    SyntheticNumber,
}

impl<'de> Deserialize<'de> for KeyToken {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: de::Deserializer<'de>,
    {
        struct KeyTokenVisitor;

        impl<'de> Visitor<'de> for KeyTokenVisitor {
            type Value = KeyToken;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a JSON object key")
            }

            fn visit_newtype_struct<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: de::Deserializer<'de>,
            {
                String::deserialize(deserializer).map(KeyToken::ObjectKey)
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                if v == ARBITRARY_PRECISION_NUMBER_KEY {
                    Ok(KeyToken::SyntheticNumber)
                } else {
                    Ok(KeyToken::ObjectKey(v.to_owned()))
                }
            }
        }

        deserializer.deserialize_newtype_struct("wesley_cli_canon_object_key", KeyTokenVisitor)
    }
}

fn decode_arbitrary_precision_number<E: de::Error>(raw: &str, path: &str) -> Result<Value, E> {
    if raw != "-0" && !raw.starts_with('+') {
        if let Ok(value) = raw.parse::<i64>() {
            return Ok(Value::Number(Number::from(value)));
        }
        if let Ok(value) = raw.parse::<u64>() {
            return Ok(Value::Number(Number::from(value)));
        }
    }
    Err(de::Error::custom(format!(
        "WESLEY_BAD_NUM:{path}\tnon-integer or nonfinite number `{raw}`\t"
    )))
}
