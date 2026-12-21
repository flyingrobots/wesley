//! Resolve requests against one synthetic approval compiled into the example.
//! The input tree supplies neither the authority nor the approved bytes.

use super::{
    ApprovalRef, Coverage, DeclarationDigest, Record, Revision, SchemaDigest, SchemaPath, Symbol,
    digest, inventory,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io, path::Path};

const REVIEW: &str = include_str!("ws03-review.toml");
const ALLOWLIST: &str = ".wesley-allowlist.toml";

pub(super) struct Subject<'a> {
    pub(super) schema: &'a SchemaPath,
    pub(super) schema_sha256: &'a SchemaDigest,
    pub(super) revision: &'a Revision,
}

#[derive(Deserialize, Serialize)]
struct CandidatePath(String);

#[derive(Deserialize, Serialize)]
struct Reason(String);

#[derive(Deserialize)]
struct Reviewer(String);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Request {
    approval_ref: ApprovalRef,
    path: CandidatePath,
    symbol: Symbol,
    reason: Reason,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    reviewer: Reviewer,
    decision: String,
    revision: Revision,
    schema: SchemaPath,
    schema_sha256: SchemaDigest,
    declaration_sha256: DeclarationDigest,
    request: Request,
}

#[derive(Serialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Status {
    Invalid,
    Expired,
    Unused,
    Stale,
    Applied,
}

impl Review {
    fn resolve(&self, subject: &Subject<'_>, files: &mut [Record<'_>]) -> Status {
        if self.reviewer.0 != "ws03-fixture-reviewer" || self.decision != "suppress" {
            return Status::Invalid;
        }
        if subject.revision != &self.revision {
            return Status::Expired;
        }
        if subject.schema != &self.schema || subject.schema_sha256 != &self.schema_sha256 {
            return Status::Stale;
        }
        let Some(file) = files.iter_mut().find(|f| f.path == self.request.path.0) else {
            return Status::Unused;
        };
        let Coverage::Parsed { declarations, .. } = &mut file.coverage else {
            return Status::Unused;
        };
        let mut matches = declarations
            .iter_mut()
            .filter(|d| d.matched() && d.symbol == self.request.symbol);
        let Some(target) = matches.next() else {
            return Status::Unused;
        };
        if matches.next().is_some() {
            return Status::Invalid;
        }
        if target.suppress(&self.declaration_sha256, &self.request.approval_ref) {
            Status::Applied
        } else {
            Status::Stale
        }
    }
}

fn requests(bytes: &[u8]) -> Option<Vec<toml::Value>> {
    // Limit the whole document before parsing, then bound the per-row work.
    if bytes.len() > 65_536 {
        return None;
    }
    let mut document = toml::from_slice::<toml::Table>(bytes).ok()?;
    let toml::Value::Array(rows) = document.remove("allow")? else {
        return None;
    };
    (document.is_empty() && rows.len() <= 256).then_some(rows)
}

pub(super) fn evaluate(
    root: &Path,
    subject: &Subject<'_>,
    files: &mut [Record<'_>],
    findings: usize,
) -> Value {
    let mut report = json!({
        "review_sha256":digest(REVIEW.as_bytes()), "allowlist_sha256":null,
        "input":"invalid","entries":[],"visible":findings
    });
    let bytes = match inventory::read(root, ALLOWLIST) {
        Ok(bytes) => bytes,
        Err(error) => {
            report["input"] = if error.kind() == io::ErrorKind::NotFound {
                json!("missing")
            } else {
                json!("unreadable")
            };
            return report;
        }
    };
    report["allowlist_sha256"] = json!(digest(&bytes));
    let Some(rows) = requests(&bytes) else {
        return report;
    };
    report["input"] = json!("parsed");
    let approval = toml::from_str::<Review>(REVIEW)
        .ok()
        .filter(|r| unique_target(&rows, &r.request))
        .and_then(|review| {
            let approved = toml::Value::try_from(&review.request).ok()?;
            Some((approved, review))
        });
    let mut entries = Vec::new();
    for row in &rows {
        // Compare whole TOML tables so extra keys cannot claim review authority.
        let status = match &approval {
            Some((approved, review)) if row == approved => review.resolve(subject, files),
            _ => Status::Invalid,
        };
        if status == Status::Applied {
            report["visible"] = json!(findings.saturating_sub(1));
        }
        entries.push(json!({
            "status":status,
            "approval_ref":row.get("approval_ref").and_then(toml::Value::as_str),
        }));
    }
    report["entries"] = Value::Array(entries);
    report
}

// Even an otherwise malformed second request makes the same target ambiguous.
fn unique_target(rows: &[toml::Value], request: &Request) -> bool {
    rows.iter()
        .filter(|row| {
            row.get("path").and_then(toml::Value::as_str) == Some(&request.path.0)
                && row.get("symbol").and_then(toml::Value::as_str) == Some(&request.symbol.0)
        })
        .count()
        == 1
}
