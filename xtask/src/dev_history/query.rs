//! Cold query and drill-down execution (`cargo xtask history query|open`).

#[cfg(unix)]
use super::git_identity::discover_git_identity;
#[cfg(unix)]
use super::ports::{DevHistoryMode, DevRoot, SilentStreams, resolve_dev_history_mode};
use super::query_args::print_history_help;
#[cfg(unix)]
use super::query_args::{parse_open_args, parse_query_args};
use crate::Error;
#[cfg(unix)]
use parley_vous_core::port::Clock;
#[cfg(unix)]
use parley_vous_core::read::{
    AskerRequest, BudgetRequest, OpenBudgetRequest, OpenOutcome, OpenRequest, Opened, QueryOptions,
    QueryOutcome, QueryRequest, ReaderIdentity, WindowRequest, open_records, query_receipts,
};
#[cfg(unix)]
use serde_json::{Map, Value, json};
use std::ffi::OsString;

#[cfg(unix)]
const HISTORY_READER_TOOL: &str = "wesley-xtask-history";
#[cfg(unix)]
const WINDOW_UPPER_MARGIN_MS: i64 = 60_000;

/// Dispatches `cargo xtask history <query|open> [options]`.
pub(crate) fn run_history_cli(args: &[OsString]) -> Result<(), Error> {
    let Some(subcommand) = args.first().and_then(|arg| arg.to_str()) else {
        print_history_help();
        return Ok(());
    };
    let rest = args.get(1..).unwrap_or_default();
    match subcommand {
        "--help" | "-h" | "help" => {
            print_history_help();
            Ok(())
        }
        "query" => run_query(rest),
        "open" => run_open(rest),
        other => Err(Error::Usage(format!(
            "unknown `history` subcommand `{other}` (expected `query` or `open`)"
        ))),
    }
}

#[cfg(unix)]
fn run_query(args: &[OsString]) -> Result<(), Error> {
    let parsed = parse_query_args(args)?;
    let root = resolve_query_root()?;
    root.ensure_exists().map_err(Error::Usage)?;
    let env = root.read_environment().map_err(Error::Usage)?;
    let history = root.discover_history_segments();

    let mut fs = parley_vous::NativeFilesystem::default();
    let mut clock = parley_vous::NativeClock::default();
    let mut randomness = parley_vous::NativeRandomness;
    let mut streams = SilentStreams;

    let to_ms = parsed.to_ms.unwrap_or_else(|| {
        clock
            .wall()
            .get()
            .saturating_add(WINDOW_UPPER_MARGIN_MS)
            .max(0)
    });

    let request = QueryRequest {
        asker: Some(AskerRequest {
            tool: Some(parsed.asker),
            cwd: None,
            task: parsed.task,
        }),
        view: Some(parsed.view),
        budget: Some(BudgetRequest {
            records: Some(json!(parsed.records)),
            bytes: parsed.bytes.map(|value| json!(value)),
            ms: parsed.ms.map(|value| json!(value)),
        }),
        window: Some(WindowRequest {
            from: Some(json!(parsed.from_ms)),
            to: Some(json!(to_ms)),
        }),
        note: parsed.note,
        fold: parsed.fold.map(Value::Bool),
    };
    let options = query_options(history);

    match query_receipts(
        &mut fs,
        &env,
        &mut clock,
        &mut randomness,
        &mut streams,
        &request,
        &options,
    ) {
        Ok(QueryOutcome::Answered(answer)) => {
            println!("{}", answer.digest_line);
            Ok(())
        }
        Ok(QueryOutcome::Refused(refusals)) => {
            let messages: Vec<String> = refusals
                .into_iter()
                .map(|refusal| {
                    format!(
                        "{}: {} ({})",
                        refusal.code.as_str(),
                        refusal.problem,
                        refusal.remedy
                    )
                })
                .collect();
            Err(Error::Usage(format!(
                "history query refused: {}",
                messages.join("; ")
            )))
        }
        Ok(QueryOutcome::Declined(declined)) => Err(Error::CheckFailed {
            check: "history query".to_owned(),
            failures: vec![format!(
                "query declined ({:?}/{:?}): {}",
                declined.decline.phase, declined.decline.bound, declined.decline.problem
            )],
        }),
        Err(err) => Err(Error::Usage(format!("history query failed: {err:?}"))),
    }
}

#[cfg(unix)]
fn run_open(args: &[OsString]) -> Result<(), Error> {
    let parsed = parse_open_args(args)?;
    let root = resolve_query_root()?;
    root.ensure_exists().map_err(Error::Usage)?;
    let env = root.read_environment().map_err(Error::Usage)?;
    let history = root.discover_history_segments();

    let mut fs = parley_vous::NativeFilesystem::default();
    let mut clock = parley_vous::NativeClock::default();
    let mut randomness = parley_vous::NativeRandomness;
    let mut streams = SilentStreams;

    let to_ms = clock
        .wall()
        .get()
        .saturating_add(WINDOW_UPPER_MARGIN_MS)
        .max(0);

    let request = OpenRequest {
        asker: Some(AskerRequest {
            tool: Some(parsed.asker),
            cwd: None,
            task: parsed.task,
        }),
        view: Some(parsed.view),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(to_ms)),
        }),
        note: parsed.note,
        records: Some(parsed.records),
        budget: Some(OpenBudgetRequest {
            bytes: parsed.bytes.map(|value| json!(value)),
            ms: parsed.ms.map(|value| json!(value)),
        }),
    };
    let options = query_options(history);

    match open_records(
        &mut fs,
        &env,
        &mut clock,
        &mut randomness,
        &mut streams,
        &request,
        &options,
    ) {
        Ok(OpenOutcome::Answered(answer)) => {
            for opened in &answer.opened {
                let rendered = serialize_opened(opened);
                let line = serde_json::to_string(&rendered).map_err(|source| {
                    Error::with_source("failed to serialize opened record", source)
                })?;
                println!("{line}");
            }
            Ok(())
        }
        Ok(OpenOutcome::Refused(refusals)) => {
            let messages: Vec<String> = refusals
                .into_iter()
                .map(|refusal| {
                    format!(
                        "{}: {} ({})",
                        refusal.code.as_str(),
                        refusal.problem,
                        refusal.remedy
                    )
                })
                .collect();
            Err(Error::Usage(format!(
                "history open refused: {}",
                messages.join("; ")
            )))
        }
        Ok(OpenOutcome::Declined(declined)) => Err(Error::CheckFailed {
            check: "history open".to_owned(),
            failures: vec![format!(
                "open declined ({:?}/{:?}): {}",
                declined.decline.phase, declined.decline.bound, declined.decline.problem
            )],
        }),
        Err(err) => Err(Error::Usage(format!("history open failed: {err:?}"))),
    }
}

#[cfg(not(unix))]
fn run_query(_args: &[OsString]) -> Result<(), Error> {
    Err(Error::Usage(
        "parley-vous native filesystem reader is currently only available on Unix hosts".to_owned(),
    ))
}

#[cfg(not(unix))]
fn run_open(_args: &[OsString]) -> Result<(), Error> {
    Err(Error::Usage(
        "parley-vous native filesystem reader is currently only available on Unix hosts".to_owned(),
    ))
}

#[cfg(unix)]
fn query_options(history: Vec<String>) -> QueryOptions {
    QueryOptions {
        history,
        sidecars: true,
        validate: true,
        reader: ReaderIdentity {
            name: HISTORY_READER_TOOL.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
        },
        session: None,
    }
}

#[cfg(unix)]
fn resolve_query_root() -> Result<DevRoot, Error> {
    let git = discover_git_identity();
    match resolve_dev_history_mode(git.git_common_dir.as_deref()) {
        DevHistoryMode::Enabled(root) => Ok(root),
        DevHistoryMode::Disabled => Err(Error::Usage(
            "development history is disabled by WESLEY_DEV_HISTORY".to_owned(),
        )),
    }
}

#[cfg(unix)]
fn serialize_opened(opened: &Opened) -> Value {
    let mut object = Map::new();
    object.insert(
        "id".to_owned(),
        json!({ "run": opened.id.run, "seq": opened.id.seq }),
    );
    object.insert(
        "outcome".to_owned(),
        Value::String(opened.outcome.as_str().to_owned()),
    );
    if let Some(record) = &opened.record {
        object.insert("record".to_owned(), record.value.clone());
    }
    if let Some(held) = &opened.held {
        object.insert("held".to_owned(), held.value.clone());
    }
    if let Some(sidecar) = &opened.sidecar {
        let state = sidecar
            .state
            .reason()
            .strip_prefix("sidecar.")
            .unwrap_or(sidecar.state.reason());
        object.insert(
            "sidecar".to_owned(),
            json!({
                "seq": sidecar.seq,
                "source": sidecar.source,
                "path": sidecar.path,
                "resolved": sidecar.resolved,
                "state": state,
            }),
        );
    }
    if let Some(bundle) = &opened.bundle {
        object.insert(
            "bundle".to_owned(),
            json!({
                "terminated": bundle.terminated,
                "status": bundle.status,
                "redacted": bundle.redacted,
            }),
        );
    }
    if let Some(bytes) = opened.bytes {
        object.insert("bytes".to_owned(), json!(bytes));
    }
    if let Some(problem) = &opened.problem {
        object.insert("problem".to_owned(), Value::String(problem.clone()));
    }
    if let Some(remedy) = &opened.remedy {
        object.insert("remedy".to_owned(), Value::String(remedy.clone()));
    }
    Value::Object(object)
}
