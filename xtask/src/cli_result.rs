//! The benchmark measures lowering; receipt and envelope bytes are not IR bytes.
use super::Error;
use serde_json::Value;
use std::{collections::HashSet, path::Path, process::Command};

/// serde_json has already established valid JSON. A string followed by a colon
/// is a member name, so check its decoded spelling in the current object.
fn unique_members(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut objects = Vec::<HashSet<String>>::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => objects.push(HashSet::new()),
            b'}' => {
                objects.pop();
            }
            b'"' => {
                let start = i;
                i += 1;
                while bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                let Some(after_string) = text.get(i + 1..) else {
                    return false;
                };
                if after_string.trim_start().starts_with(':') {
                    let Some(key) = text
                        .get(start..=i)
                        .and_then(|encoded| serde_json::from_str(encoded).ok())
                    else {
                        return false;
                    };
                    if !objects.last_mut().is_some_and(|keys| keys.insert(key)) {
                        return false;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    true
}

fn lower(stdout: &[u8]) -> Result<Vec<u8>, Error> {
    let invalid = || {
        Error::Usage("schema lower did not return one complete, successful Parley-vous run".into())
    };
    let text = std::str::from_utf8(stdout).map_err(|_| invalid())?;
    let lines: Vec<Value> = text
        .strip_suffix('\n')
        .ok_or_else(invalid)?
        .split('\n')
        .map(|text| {
            let value = serde_json::from_str(text).map_err(|_| invalid())?;
            if !unique_members(text) {
                return Err(invalid());
            }
            Ok(value)
        })
        .collect::<Result<_, _>>()?;
    let [start, result, end] = lines.as_slice() else {
        return Err(invalid());
    };
    // A JSON Schema integer accepts 1.0 and 1e0. Parley-vous requires digits.
    let mut previous = None;
    for line in &lines {
        let seq = line["seq"].as_u64().ok_or_else(invalid)?;
        if line["t"].as_u64().is_none()
            || previous.is_some_and(|p| p >= seq)
            || line["run"] != start["run"]
        {
            return Err(invalid());
        }
        previous = Some(seq);
    }
    if end["status"].as_u64() != Some(0)
        || start["tool"] != "wesley"
        || end["receipt"] != start["paths"]["receipt"]
    {
        return Err(invalid());
    }
    super::cli_result_schemas::validate([start, result, end])?;
    serde_json::to_vec(&result["value"]).map_err(|_| invalid())
}

pub(super) fn run_wesley_schema_lower(
    wesley_bin: &Path,
    schema_path: &Path,
) -> Result<Vec<u8>, Error> {
    let output = Command::new(wesley_bin)
        .args(["schema", "lower", "--schema"])
        .arg(schema_path)
        .arg("--json")
        .output()
        .map_err(|source| {
            Error::Usage(format!(
                "failed to spawn `{}` schema lower: {source}",
                wesley_bin.display()
            ))
        })?;

    if output.status.success() {
        lower(&output.stdout)
    } else {
        Err(Error::Usage(format!(
            "benchmark lower failed for `{}`\nstderr:\n{}",
            schema_path.display(),
            String::from_utf8_lossy(&output.stderr)
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, lower};
    const RAW: &str = concat!(
        "{\"event\":\"run\",\"seq\":0,\"t\":1,\"run\":\"a\",\"tool\":\"wesley\",\"v\":\"1\",\"paths\":{\"receipt\":\"/r\"},\"_schema\":{\"id\":\"parley-vous.run.bootstrap\",\"version\":\"1.0.0\"}}\n",
        "{\"event\":\"result\",\"seq\":3,\"t\":1,\"run\":\"a\",\"value\":{\"version\":\"1.0.0\",\"types\":[],\"sample\":1.5},\"_schema\":{\"id\":\"wesley.schema_lower.result\",\"version\":\"1.0.0\"}}\n",
        "{\"event\":\"end\",\"seq\":4,\"t\":1,\"run\":\"a\",\"receipt\":\"/r\",\"redacted\":false,\"status\":0,\"_schema\":{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}\n"
    );
    #[test]
    fn duplicate_nested_member_is_refused() {
        assert!(
            lower(
                RAW.replace("\"types\":[]", r#""types":7,"typ\u0065s":[]"#)
                    .as_bytes()
            )
            .is_err()
        );
    }
    #[test]
    fn unicode_member_names_are_compared_after_unescaping() {
        let unique = RAW.replace(r#""sample":1.5"#, r#""sample":{"café":"☃"}"#);
        let output = lower(unique.as_bytes()).expect("unique Unicode member must be accepted");
        let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(value["sample"]["café"], "☃");

        let duplicate = unique.replace(r#""café":"☃""#, r#""café":"☃","caf\u00e9":"duplicate""#);
        assert_ne!(duplicate, unique, "fixture must contain the duplicate");
        assert!(
            duplicate
                .lines()
                .all(|line| serde_json::from_str::<serde_json::Value>(line).is_ok()),
            "duplicate fixture must contain valid JSON records"
        );
        let error = lower(duplicate.as_bytes()).expect_err("escaped duplicate must be refused");
        assert!(
            matches!(&error, Error::Usage(message)
                if message == "schema lower did not return one complete, successful Parley-vous run"),
            "unexpected rejection: {error:?}"
        );
    }
    #[test]
    fn conflicting_terminal_status_is_refused() {
        assert!(
            lower(
                RAW.replace("\"status\":0", "\"status\":4,\"status\":0")
                    .as_bytes()
            )
            .is_err()
        );
    }
    #[test]
    fn protocol_integer_lexemes_are_checked_before_extracting_ir() {
        assert!(lower(RAW.replace("\"seq\":0", "\"seq\":0.0").as_bytes()).is_err());
        assert!(lower(RAW.replace("\"t\":1", "\"t\":1e0").as_bytes()).is_err());
        assert!(lower(RAW.replace("\"t\":1", "\"t\":9007199254740992").as_bytes()).is_err());
        assert!(lower(RAW.replace("\"status\":0", "\"status\":-0").as_bytes()).is_err());
    }
    #[test]
    fn declared_schemas_refuse_malformed_records_before_ir_is_exposed() {
        for (field, from, to) in [
            ("bootstrap version", r#""v":"1","#, ""),
            (
                "bootstrap invocation",
                r#""v":"1""#,
                r#""v":"1","inv":null"#,
            ),
            ("bootstrap empty version", r#""v":"1""#, r#""v":"""#),
            (
                "bootstrap identity extensions",
                r#""id":"parley-vous.run.bootstrap""#,
                r#""id":"parley-vous.run.bootstrap","extra":1"#,
            ),
            (
                "IR version",
                r#""version":"1.0.0","types""#,
                r#""version":false,"types""#,
            ),
            ("terminal redaction", r#""redacted":false,"#, ""),
            (
                "terminal identity extensions",
                r#""id":"parley-vous.end""#,
                r#""id":"parley-vous.end","extra":false"#,
            ),
        ] {
            let mutated = RAW.replace(from, to);
            assert_ne!(mutated, RAW, "fixture must change");
            assert!(
                lower(mutated.as_bytes()).is_err(),
                "accepted malformed {field}"
            );
        }
    }
    #[test]
    fn declared_optional_fields_and_forward_extensions_are_accepted() {
        let input = RAW.replace(
            r#""v":"1""#,
            r#""v":"1","inv":"content","session":"session","future":false"#,
        );
        assert!(lower(input.as_bytes()).is_ok());
    }
    #[test]
    fn legal_payload_fraction_survives() {
        let ir: serde_json::Value =
            serde_json::from_slice(&lower(RAW.as_bytes()).unwrap()).unwrap();
        assert_eq!(ir["sample"], 1.5);
    }
}
