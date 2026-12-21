//! WS02 opt-in report boundary.

use std::path::Path;

pub(crate) enum Ownership {
    Unknown,
    Ws01,
}

pub(crate) fn report(
    _root: &Path,
    _schema: &str,
    _revision: &str,
    _ignored: &[String],
    _ownership: Ownership,
) -> Result<serde_json::Value, std::io::Error> {
    Ok(serde_json::json!({}))
}
