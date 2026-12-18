//! CLI argument parsing and help text for `cargo xtask history <query|open>`.

#[cfg(unix)]
use crate::Error;
#[cfg(unix)]
use parley_vous_core::read::RecordRequest;
#[cfg(unix)]
use serde_json::json;
#[cfg(unix)]
use std::ffi::OsString;

#[cfg(unix)]
const DEFAULT_ASKER_TOOL: &str = "wesley-xtask";
#[cfg(unix)]
const DEFAULT_VIEW: &str = "what-failed";
#[cfg(unix)]
const DEFAULT_RECORD_LIMIT: u64 = 50;

pub(super) fn print_history_help() {
    println!(
        "\
Query and inspect Wesley Parley-vous development history

Usage:
  cargo xtask history query [options]
  cargo xtask history open <run>:<seq> [<run>:<seq> ...] [options]

Query options:
  --view <token>     Parley-vous view: what-failed (default), what-ran, what-changed,
                     how-it-decided, everything
  --from <ms>        Inclusive lower bound in POSIX milliseconds (default: 0)
  --to <ms>          Inclusive upper bound in POSIX milliseconds (default: now + 60s)
  --records <n>      Maximum records named in the lens digest (default: 50)
  --bytes <n>        Optional byte bound on the lens digest
  --ms <n>           Optional millisecond deadline for the read
  --no-fold          Disable invocation folding to see every individual retry
  --asker <tool>     Caller identity recorded on the query (default: wesley-xtask)
  --task <id>        Optional task id recorded on the query
  --note <text>      Optional free-text note recorded on the query

Open options:
  --bytes <n>        Optional byte bound across opened records
  --ms <n>           Optional millisecond deadline
  --view <token>     View token recorded with the drill-down (default: what-failed)
  --asker <tool>     Caller identity recorded on the drill-down (default: wesley-xtask)
  --task <id>        Optional task id
  --note <text>      Optional free-text note"
    );
}

#[cfg(unix)]
pub(super) enum QueryCliAction {
    Help,
    Run(QueryArgs),
}

#[cfg(unix)]
pub(super) struct QueryArgs {
    pub(super) view: String,
    pub(super) from_ms: i64,
    pub(super) to_ms: Option<i64>,
    pub(super) records: u64,
    pub(super) bytes: Option<u64>,
    pub(super) ms: Option<u64>,
    pub(super) fold: Option<bool>,
    pub(super) asker: String,
    pub(super) task: Option<String>,
    pub(super) note: Option<String>,
}

#[cfg(unix)]
pub(super) fn parse_query_args(args: &[OsString]) -> Result<QueryCliAction, Error> {
    let mut parsed = QueryArgs {
        view: DEFAULT_VIEW.to_owned(),
        from_ms: 0,
        to_ms: None,
        records: DEFAULT_RECORD_LIMIT,
        bytes: None,
        ms: None,
        fold: None,
        asker: DEFAULT_ASKER_TOOL.to_owned(),
        task: None,
        note: None,
    };
    let mut index = 0_usize;
    while let Some(raw) = args.get(index) {
        let flag = raw
            .to_str()
            .ok_or_else(|| Error::Usage("non-UTF-8 argument in `history query`".to_owned()))?;
        match flag {
            "--help" | "-h" => return Ok(QueryCliAction::Help),
            "--view" => parsed.view = take_value(args, &mut index, "--view")?,
            "--from" => parsed.from_ms = parse_i64_value(args, &mut index, "--from")?,
            "--to" => parsed.to_ms = Some(parse_i64_value(args, &mut index, "--to")?),
            "--records" => parsed.records = parse_u64_value(args, &mut index, "--records")?,
            "--bytes" => parsed.bytes = Some(parse_u64_value(args, &mut index, "--bytes")?),
            "--ms" => parsed.ms = Some(parse_u64_value(args, &mut index, "--ms")?),
            "--no-fold" => parsed.fold = Some(false),
            "--fold" => parsed.fold = Some(true),
            "--asker" => parsed.asker = take_value(args, &mut index, "--asker")?,
            "--task" => parsed.task = Some(take_value(args, &mut index, "--task")?),
            "--note" => parsed.note = Some(take_value(args, &mut index, "--note")?),
            other => {
                return Err(Error::Usage(format!(
                    "unknown `history query` option `{other}`"
                )));
            }
        }
        index = index.saturating_add(1);
    }
    Ok(QueryCliAction::Run(parsed))
}

#[cfg(unix)]
pub(super) enum OpenCliAction {
    Help,
    Run(OpenArgs),
}

#[cfg(unix)]
pub(super) struct OpenArgs {
    pub(super) records: Vec<RecordRequest>,
    pub(super) bytes: Option<u64>,
    pub(super) ms: Option<u64>,
    pub(super) view: String,
    pub(super) asker: String,
    pub(super) task: Option<String>,
    pub(super) note: Option<String>,
}

#[cfg(unix)]
pub(super) fn parse_open_args(args: &[OsString]) -> Result<OpenCliAction, Error> {
    let mut parsed = OpenArgs {
        records: Vec::new(),
        bytes: None,
        ms: None,
        view: DEFAULT_VIEW.to_owned(),
        asker: DEFAULT_ASKER_TOOL.to_owned(),
        task: None,
        note: None,
    };
    let mut index = 0_usize;
    while let Some(raw) = args.get(index) {
        let token = raw
            .to_str()
            .ok_or_else(|| Error::Usage("non-UTF-8 argument in `history open`".to_owned()))?;
        match token {
            "--help" | "-h" => return Ok(OpenCliAction::Help),
            "--bytes" => parsed.bytes = Some(parse_u64_value(args, &mut index, "--bytes")?),
            "--ms" => parsed.ms = Some(parse_u64_value(args, &mut index, "--ms")?),
            "--view" => parsed.view = take_value(args, &mut index, "--view")?,
            "--asker" => parsed.asker = take_value(args, &mut index, "--asker")?,
            "--task" => parsed.task = Some(take_value(args, &mut index, "--task")?),
            "--note" => parsed.note = Some(take_value(args, &mut index, "--note")?),
            other if other.starts_with('-') => {
                return Err(Error::Usage(format!(
                    "unknown `history open` option `{other}`"
                )));
            }
            record_ref => parsed.records.push(parse_record_ref(record_ref)?),
        }
        index = index.saturating_add(1);
    }
    if parsed.records.is_empty() {
        return Err(Error::Usage(
            "`history open` requires at least one `<run>:<seq>` record reference".to_owned(),
        ));
    }
    Ok(OpenCliAction::Run(parsed))
}

#[cfg(unix)]
fn parse_record_ref(record_ref: &str) -> Result<RecordRequest, Error> {
    let (run, seq_str) = record_ref.rsplit_once(':').ok_or_else(|| {
        Error::Usage(format!(
            "invalid record reference `{record_ref}` (expected `<run>:<seq>`)"
        ))
    })?;
    if run.trim().is_empty()
        || run == "."
        || run.contains('/')
        || run.contains('\\')
        || run.contains(':')
        || run.contains("..")
        || run.chars().any(char::is_control)
    {
        return Err(Error::Usage(format!(
            "invalid run identifier in `{record_ref}` (must be a single non-empty run id without path separators, `:`, control characters, or `..`)"
        )));
    }
    let seq: u64 = seq_str.parse().map_err(|_| {
        Error::Usage(format!(
            "invalid sequence number in `{record_ref}` (expected non-negative integer)"
        ))
    })?;
    Ok(RecordRequest {
        run: Some(run.to_owned()),
        seq: Some(json!(seq)),
    })
}

#[cfg(unix)]
fn take_value(args: &[OsString], index: &mut usize, flag: &str) -> Result<String, Error> {
    let next = index.saturating_add(1);
    let value = args
        .get(next)
        .and_then(|raw| raw.to_str())
        .ok_or_else(|| Error::Usage(format!("`{flag}` requires a UTF-8 value")))?;
    *index = next;
    Ok(value.to_owned())
}

#[cfg(unix)]
fn parse_u64_value(args: &[OsString], index: &mut usize, flag: &str) -> Result<u64, Error> {
    let raw = take_value(args, index, flag)?;
    raw.parse::<u64>().map_err(|_| {
        Error::Usage(format!(
            "`{flag}` expects a non-negative integer, got `{raw}`"
        ))
    })
}

#[cfg(unix)]
fn parse_i64_value(args: &[OsString], index: &mut usize, flag: &str) -> Result<i64, Error> {
    let raw = take_value(args, index, flag)?;
    raw.parse::<i64>()
        .map_err(|_| Error::Usage(format!("`{flag}` expects an integer, got `{raw}`")))
}

#[cfg(all(test, unix))]
mod tests {
    use super::parse_record_ref;

    #[test]
    fn record_ref_rejects_traversal_colons_whitespace_and_control_chars() {
        for bad in [
            "../secret:0",
            "..:0",
            ".:0",
            "foo/bar:0",
            "foo\\bar:0",
            "C:secret:0",
            "   :0",
            "run\0evil:0",
            "run\nevil:0",
            ":0",
        ] {
            let err = parse_record_ref(bad).expect_err("expected usage error");
            assert!(
                err.to_string().contains("invalid run identifier"),
                "unexpected error for `{bad}`: {err}"
            );
        }
    }
}
