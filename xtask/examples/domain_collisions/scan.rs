//! WS02 coverage with optional WS03 exception evidence.

#[path = "exceptions.rs"]
mod exceptions;
#[path = "inventory.rs"]
mod inventory;
#[path = "syntax.rs"]
mod syntax;
#[path = "witness.rs"]
mod witness;

use inventory::Candidate;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, io, path::Path};
use syntax::{Declaration, Spans};
use witness::Witness;

// Keep identities distinct across syntax inspection, review and serialization.
#[derive(Deserialize, PartialEq, Serialize)]
struct SchemaPath(String);

#[derive(Deserialize, PartialEq, Serialize)]
struct SchemaDigest(String);

#[derive(Deserialize, PartialEq, Serialize)]
struct Revision(String);

#[derive(Deserialize, PartialEq)]
struct DeclarationDigest(String);

#[derive(Clone, Deserialize, Serialize)]
struct ApprovalRef(String);

#[derive(Deserialize, PartialEq, Serialize)]
struct Symbol(String);

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Ownership {
    Unknown,
    Ws01,
}

#[derive(Serialize)]
#[serde(tag = "coverage", rename_all = "snake_case")]
enum Coverage {
    Parsed {
        declarations: Vec<Declaration>,
        limits: BTreeSet<&'static str>,
    },
    Failed {
        diagnostic: String,
    },
    Unsupported,
    Excluded,
}

#[derive(Default, Serialize)]
struct Counts {
    candidates: usize,
    parsed: usize,
    failed: usize,
    unsupported: usize,
    fallback: usize,
    excluded: usize,
    skipped: usize,
    declarations: usize,
    findings: usize,
}

impl Counts {
    fn observe(&mut self, coverage: &Coverage) {
        self.candidates = self.candidates.saturating_add(1);
        match coverage {
            Coverage::Parsed { declarations, .. } => {
                self.parsed = self.parsed.saturating_add(1);
                self.declarations = self.declarations.saturating_add(declarations.len());
                self.findings = self
                    .findings
                    .saturating_add(declarations.iter().filter(|d| d.matched()).count());
            }
            Coverage::Failed { .. } => self.failed = self.failed.saturating_add(1),
            Coverage::Unsupported => self.unsupported = self.unsupported.saturating_add(1),
            Coverage::Excluded => self.excluded = self.excluded.saturating_add(1),
        }
        self.skipped = self.unsupported.saturating_add(self.excluded);
    }
}

#[derive(Serialize)]
struct Record<'a> {
    path: &'a str,
    language: &'static str,
    parser: &'a str,
    sha256: Option<String>,
    ownership: &'static str,
    reason: &'static str,
    #[serde(flatten)]
    coverage: Coverage,
}

fn digest(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut output = String::with_capacity(64);
    for byte in hash {
        use std::fmt::Write as _;
        let _ = write!(&mut output, "{byte:02x}");
    }
    output
}

fn inspect<'a>(
    root: &Path,
    (path, candidate): (&'a str, &Candidate),
    (witness, mode): (&Witness, ReviewMode),
    spans: &Spans,
    parser: &'a str,
) -> Record<'a> {
    let mut record = Record {
        path,
        language: "rust",
        parser,
        sha256: None,
        ownership: "unknown",
        reason: "ignored",
        coverage: Coverage::Excluded,
    };
    match candidate {
        Candidate::Ignored => return record,
        Candidate::Unsupported(reason) => {
            record.coverage = Coverage::Unsupported;
            record.reason = reason;
            return record;
        }
        Candidate::Source => {}
    }
    let bytes = match inventory::read(root, path) {
        Ok(bytes) => bytes,
        Err(error) => {
            record.reason = "read_failed";
            record.coverage = Coverage::Failed {
                diagnostic: error.to_string(),
            };
            return record;
        }
    };
    record.sha256 = Some(digest(&bytes));
    match witness.exclusion(path, &bytes) {
        Ok(()) => {
            record.reason = "regenerated";
            record.ownership = "verified";
        }
        Err(reason) => {
            record.reason = reason;
            record.coverage = syntax::inspect(&bytes, spans, mode);
        }
    }
    record
}

pub(crate) fn report(
    root: &Path,
    schema: &str,
    revision: &str,
    ignored: &[String],
    ownership: Ownership,
) -> io::Result<Value> {
    build(
        root,
        schema,
        revision,
        ignored,
        (ownership, ReviewMode::Off),
    )
}

pub(crate) fn reviewed_report(
    root: &Path,
    schema: &str,
    revision: &str,
    ignored: &[String],
    ownership: Ownership,
) -> io::Result<Value> {
    build(
        root,
        schema,
        revision,
        ignored,
        (ownership, ReviewMode::Ws03),
    )
}

#[derive(Clone, Copy)]
enum ReviewMode {
    Off,
    Ws03,
}

fn build(
    root: &Path,
    schema: &str,
    revision: &str,
    ignored: &[String],
    (ownership, review): (Ownership, ReviewMode),
) -> io::Result<Value> {
    let inventory = inventory::collect(root, ignored)?;
    let sdl = String::from_utf8(inventory::read(root, schema)?).map_err(io::Error::other)?;
    let spans =
        wesley_core::adapters::domain_symbols::definition_spans(&sdl).map_err(io::Error::other)?;
    let witness = Witness::verify(root, schema, &sdl, ownership);
    let parser = parser_identity()?;
    let mut counts = Counts::default();
    let mut files = Vec::new();
    for (path, candidate) in &inventory.files {
        let record = inspect(root, (path, candidate), (&witness, review), &spans, &parser);
        counts.observe(&record.coverage);
        if counts.declarations > 100_000 {
            return Err(io::Error::other("report exceeds 100000 declarations"));
        }
        files.push(record);
    }
    let complete = counts.parsed > 0
        && counts.failed == 0
        && counts.unsupported == 0
        && !inventory.skipped.values().any(|reason| *reason == "link");
    let schema_digest = SchemaDigest(digest(sdl.as_bytes()));
    let mut report = json!({
        "_schema":{"id":"wesley.domain_collisions","version":"1.0.0"},
        "event":"coverage","root":".","revision":revision,"language":"rust",
        "source":{"path":schema,"sha256":schema_digest,"definitions":spans},
        "ignored":inventory.ignores,"skipped_subtrees":inventory.skipped_subtrees(),
        "ownership_policy":ownership,"syntax_complete":complete,"counts":counts,
    });
    if let ReviewMode::Ws03 = review {
        let revision = Revision(revision.to_owned());
        let schema = SchemaPath(schema.to_owned());
        let subject = exceptions::Subject {
            schema: &schema,
            schema_sha256: &schema_digest,
            revision: &revision,
        };
        report["exceptions"] = exceptions::evaluate(root, &subject, &mut files, counts.findings);
    }
    report["files"] = serde_json::to_value(files).map_err(io::Error::other)?;
    Ok(report)
}

// The workspace currently resolves multiple syn versions. Bind the observation
// to xtask's own lock edge instead of assuming the first matching package.
fn parser_identity() -> io::Result<String> {
    let lock = include_str!("../../../Cargo.lock")
        .parse::<toml::Table>()
        .map_err(io::Error::other)?;
    let packages = lock
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or_else(|| io::Error::other("missing Cargo packages"))?;
    packages
        .iter()
        .find(|package| package.get("name").and_then(toml::Value::as_str) == Some("xtask"))
        .and_then(|package| package.get("dependencies"))
        .and_then(toml::Value::as_array)
        .and_then(|edges| {
            edges
                .iter()
                .filter_map(toml::Value::as_str)
                .find(|name| name.starts_with("syn "))
        })
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other("unresolved syn lock edge"))
}
