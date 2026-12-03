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
                if text[i + 1..].trim_start().starts_with(':') {
                    let Ok(key) = serde_json::from_str(&text[start..=i]) else {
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
    let ids = [
        "parley-vous.run.bootstrap",
        "wesley.schema_lower.result",
        "parley-vous.end",
    ];
    let mut previous = None;
    for (line, id) in lines.iter().zip(ids) {
        let seq = line["seq"].as_u64().ok_or_else(invalid)?;
        if line["_schema"]["id"] != id
            || line["_schema"]["version"] != "1.0.0"
            || seq > 9_007_199_254_740_991
            || !line["t"]
                .as_u64()
                .is_some_and(|n| n <= 9_007_199_254_740_991)
            || line["run"] != start["run"]
            || previous.is_some_and(|p| p >= seq)
        {
            return Err(invalid());
        }
        previous = Some(seq);
    }
    if start["event"] != "run"
        || start["tool"] != "wesley"
        || start["seq"] != 0
        || start["run"].as_str().is_none_or(str::is_empty)
        || start["paths"]["receipt"]
            .as_str()
            .is_none_or(|p| !p.starts_with('/'))
        || end["receipt"] != start["paths"]["receipt"]
        || result["event"] != "result"
        || !result["value"]["types"].is_array()
        || end["event"] != "end"
        || end["status"].as_u64() != Some(0)
    {
        return Err(invalid());
    }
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
    use super::lower;
    const RAW: &str = concat!(
        "{\"event\":\"run\",\"seq\":0,\"t\":1,\"run\":\"a\",\"tool\":\"wesley\",\"paths\":{\"receipt\":\"/r\"},\"_schema\":{\"id\":\"parley-vous.run.bootstrap\",\"version\":\"1.0.0\"}}\n",
        "{\"event\":\"result\",\"seq\":3,\"t\":1,\"run\":\"a\",\"value\":{\"version\":\"1.0.0\",\"types\":[],\"sample\":1.5},\"_schema\":{\"id\":\"wesley.schema_lower.result\",\"version\":\"1.0.0\"}}\n",
        "{\"event\":\"end\",\"seq\":4,\"t\":1,\"run\":\"a\",\"receipt\":\"/r\",\"status\":0,\"_schema\":{\"id\":\"parley-vous.end\",\"version\":\"1.0.0\"}}\n"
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
    fn legal_payload_fraction_survives() {
        let ir: serde_json::Value =
            serde_json::from_slice(&lower(RAW.as_bytes()).unwrap()).unwrap();
        assert_eq!(ir["sample"], 1.5);
    }
}
