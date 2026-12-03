//! The benchmark measures lowering; receipt and envelope bytes are not IR bytes.
use super::Error;
use serde_json::Value;
use std::{path::Path, process::Command};

fn lower(stdout: &[u8]) -> Result<Vec<u8>, Error> {
    let invalid = || {
        Error::Usage("schema lower did not return one complete, successful Parley-vous run".into())
    };
    let text = std::str::from_utf8(stdout).map_err(|_| invalid())?;
    let lines: Vec<Value> = text
        .strip_suffix('\n')
        .ok_or_else(invalid)?
        .split('\n')
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()
        .map_err(|_| invalid())?;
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
            || line["t"].as_u64().is_none()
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
        || end["status"] != 0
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
