//! Pure read-only cold query and drill-down execution (`cargo xtask history query|open`).

#[cfg(unix)]
use super::git_identity::discover_git_identity;
#[cfg(unix)]
use super::ports::{DevRoot, resolve_dev_history_root};
use super::query_args::print_history_help;
#[cfg(unix)]
use super::query_args::{
    OpenArgs, OpenCliAction, QueryArgs, QueryCliAction, parse_open_args, parse_query_args,
};
use crate::Error;
#[cfg(unix)]
use parley_vous_core::messages::QueryWindow;
#[cfg(unix)]
use parley_vous_core::port::Clock;
#[cfg(unix)]
use parley_vous_core::read::{
    AcceptedQuery, AskerRequest, BudgetRequest, DigestSpec, LineEnvelope, Load, LoadOptions,
    LoadedRecord, LocateOptions, OpenBudgetRequest, OpenRequest, Opened, QueryId, QueryRequest,
    WindowRequest, digest_for, lens_line, load_receipts, load_runs, open_in_order, plan_open,
    plan_query, rank_records, sufficient_bytes,
};
#[cfg(unix)]
use serde_json::{Map, Value, json};
#[cfg(unix)]
use std::collections::BTreeSet;
use std::ffi::OsString;
#[cfg(unix)]
use std::time::Instant;

#[cfg(unix)]
const WINDOW_UPPER_MARGIN_MS: i64 = 60_000;
#[cfg(unix)]
const READ_ONLY_RUN_ID: &str = "xtask-history-read";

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
    let QueryCliAction::Run(parsed) = parse_query_args(args)? else {
        print_history_help();
        return Ok(());
    };
    let mut clock = parley_vous::NativeClock::default();
    let now_ms = clock.wall().get();
    let accepted = plan_query_request(&parsed, now_ms)?;
    let ms_budget = accepted.budget().ms.and_then(|v| u64::try_from(v).ok());
    let started = Instant::now();

    let (env, load_options) = prepare_read_context("history query")?;
    let fs = parley_vous::NativeFilesystem::default();
    let load = load_receipts(&fs, &env, &load_options).map_err(|err| {
        runtime_failure("history query", format!("failed to load receipts: {err:?}"))
    })?;
    check_deadline("history query", "load", started, ms_budget)?;

    let inside = window_of(&load, accepted.window());
    let ranking = rank_records(accepted.view(), &inside);
    check_deadline("history query", "rank", started, ms_budget)?;

    let never = never_fold(&load, &inside);
    let timing = QueryTiming { now_ms, started };
    let line = render_query_digest(&accepted, &load, &ranking, &never, timing)?;
    println!("{}", line.trim_end_matches('\n'));
    Ok(())
}

#[cfg(unix)]
fn run_open(args: &[OsString]) -> Result<(), Error> {
    let OpenCliAction::Run(parsed) = parse_open_args(args)? else {
        print_history_help();
        return Ok(());
    };
    let mut clock = parley_vous::NativeClock::default();
    let accepted = plan_open_request(&parsed, clock.wall().get())?;
    let ms_budget = accepted
        .query()
        .budget()
        .ms
        .and_then(|v| u64::try_from(v).ok());
    let bytes_budget = accepted
        .query()
        .budget()
        .bytes
        .and_then(|v| u64::try_from(v).ok());
    let started = Instant::now();

    let (env, load_options) = prepare_read_context("history open")?;
    let fs = parley_vous::NativeFilesystem::default();
    let run_ids: BTreeSet<String> = accepted
        .records()
        .iter()
        .map(|key| key.run.clone())
        .collect();
    let runs = load_runs(&fs, &env, &load_options, &run_ids)
        .map_err(|err| runtime_failure("history open", format!("failed to load runs: {err:?}")))?;
    check_deadline("history open", "load", started, ms_budget)?;

    let opened = open_in_order(&runs.load, "", accepted.records(), bytes_budget);
    check_deadline("history open", "open", started, ms_budget)?;
    for item in &opened {
        let rendered = serialize_opened(item);
        let line = serde_json::to_string(&rendered)
            .map_err(|source| Error::with_source("failed to serialize opened record", source))?;
        println!("{line}");
    }
    Ok(())
}

#[cfg(not(unix))]
fn run_query(args: &[OsString]) -> Result<(), Error> {
    if args
        .iter()
        .any(|arg| matches!(arg.to_str(), Some("--help" | "-h")))
    {
        print_history_help();
        return Ok(());
    }
    Err(Error::CheckFailed {
        check: "history query".to_owned(),
        failures: vec![
            "parley-vous native filesystem reader is currently only available on Unix hosts"
                .to_owned(),
        ],
    })
}

#[cfg(not(unix))]
fn run_open(args: &[OsString]) -> Result<(), Error> {
    if args
        .iter()
        .any(|arg| matches!(arg.to_str(), Some("--help" | "-h")))
    {
        print_history_help();
        return Ok(());
    }
    Err(Error::CheckFailed {
        check: "history open".to_owned(),
        failures: vec![
            "parley-vous native filesystem reader is currently only available on Unix hosts"
                .to_owned(),
        ],
    })
}

#[cfg(unix)]
fn plan_query_request(parsed: &QueryArgs, now_ms: i64) -> Result<AcceptedQuery, Error> {
    let to_ms = parsed
        .to_ms
        .unwrap_or_else(|| now_ms.saturating_add(WINDOW_UPPER_MARGIN_MS).max(0));
    let request = QueryRequest {
        asker: Some(AskerRequest {
            tool: Some(parsed.asker.clone()),
            cwd: None,
            task: parsed.task.clone(),
        }),
        view: Some(parsed.view.clone()),
        budget: Some(BudgetRequest {
            records: Some(json!(parsed.records)),
            bytes: parsed.bytes.map(|value| json!(value)),
            ms: parsed.ms.map(|value| json!(value)),
        }),
        window: Some(WindowRequest {
            from: Some(json!(parsed.from_ms)),
            to: Some(json!(to_ms)),
        }),
        note: parsed.note.clone(),
        fold: parsed.fold.map(Value::Bool),
    };
    plan_query(&request).map_err(|refusals| {
        let messages: Vec<String> = refusals
            .into_iter()
            .map(|r| format!("{}: {} ({})", r.code.as_str(), r.problem, r.remedy))
            .collect();
        Error::Usage(format!("history query refused: {}", messages.join("; ")))
    })
}

#[cfg(unix)]
fn plan_open_request(
    parsed: &OpenArgs,
    now_ms: i64,
) -> Result<parley_vous_core::read::AcceptedOpen, Error> {
    let to_ms = now_ms.saturating_add(WINDOW_UPPER_MARGIN_MS).max(0);
    let request = OpenRequest {
        asker: Some(AskerRequest {
            tool: Some(parsed.asker.clone()),
            cwd: None,
            task: parsed.task.clone(),
        }),
        view: Some(parsed.view.clone()),
        window: Some(WindowRequest {
            from: Some(json!(0)),
            to: Some(json!(to_ms)),
        }),
        note: parsed.note.clone(),
        records: Some(parsed.records.clone()),
        budget: Some(OpenBudgetRequest {
            bytes: parsed.bytes.map(|value| json!(value)),
            ms: parsed.ms.map(|value| json!(value)),
        }),
    };
    plan_open(&request).map_err(|refusals| {
        let messages: Vec<String> = refusals
            .into_iter()
            .map(|r| format!("{}: {} ({})", r.code.as_str(), r.problem, r.remedy))
            .collect();
        Error::Usage(format!("history open refused: {}", messages.join("; ")))
    })
}

#[cfg(unix)]
fn prepare_read_context(check: &str) -> Result<(super::ports::DevEnvironment, LoadOptions), Error> {
    let root = resolve_read_root();
    let cwd = root
        .root_posix()
        .map_err(|err| runtime_failure(check, err))?;
    let env = root
        .read_environment()
        .map_err(|err| runtime_failure(check, err))?;
    let history = root.discover_history_segments();
    let load_options = LoadOptions {
        locate: LocateOptions {
            cwd: Some(cwd),
            history,
        },
        sidecars: true,
        validate: true,
    };
    Ok((env, load_options))
}

#[cfg(unix)]
fn resolve_read_root() -> DevRoot {
    let git = discover_git_identity();
    resolve_dev_history_root(git.git_common_dir.as_deref())
}

#[cfg(unix)]
fn window_of<'l>(load: &'l Load, window: &QueryWindow) -> Vec<&'l LoadedRecord> {
    let from = u64::try_from(window.from).unwrap_or(0);
    let to = u64::try_from(window.to).unwrap_or(0);
    load.bundles
        .iter()
        .flat_map(|bundle| bundle.records.iter())
        .filter(|record| record.t.is_some_and(|t| (from..=to).contains(&t)))
        .collect()
}

#[cfg(unix)]
fn never_fold(load: &Load, window: &[&LoadedRecord]) -> BTreeSet<String> {
    let foldable: BTreeSet<&str> = load
        .bundles
        .iter()
        .filter(|bundle| bundle.foldable())
        .map(|bundle| bundle.run.as_str())
        .collect();
    window
        .iter()
        .map(|record| record.run.as_str())
        .filter(|run| !foldable.contains(run))
        .map(String::from)
        .collect()
}

#[cfg(unix)]
#[derive(Clone, Copy)]
struct QueryTiming {
    now_ms: i64,
    started: Instant,
}

#[cfg(unix)]
fn render_query_digest(
    accepted: &AcceptedQuery,
    load: &Load,
    ranking: &parley_vous_core::read::Ranking,
    never: &BTreeSet<String>,
    timing: QueryTiming,
) -> Result<String, Error> {
    let wall_ms = u64::try_from(timing.now_ms.max(0)).unwrap_or(0);
    let envelope = LineEnvelope {
        run: READ_ONLY_RUN_ID.to_owned(),
        seq: 2,
        t: wall_ms,
    };
    let answers = QueryId {
        run: READ_ONLY_RUN_ID.to_owned(),
        seq: 1,
    };
    let spec = DigestSpec {
        query: accepted,
        answers: &answers,
        session: None,
        envelope: &envelope,
        unread: !load.defects.is_empty(),
    };
    let ranked = ranking.records();
    let digested = digest_for(&spec, &ranked, Some(&ranking.outcomes), never)
        .map_err(|err| runtime_failure("history query", format!("digest failed: {err:?}")))?;
    let ms_budget = accepted.budget().ms.and_then(|v| u64::try_from(v).ok());
    check_deadline("history query", "digest", timing.started, ms_budget)?;
    if !digested.fits {
        let needed = sufficient_bytes(&spec, ranked.len(), digested.folded)
            .unwrap_or_else(|_| u64::try_from(digested.bytes).unwrap_or(u64::MAX));
        return Err(runtime_failure(
            "history query",
            format!(
                "query declined (digest/bytes): even an empty digest requires at least {needed} bytes"
            ),
        ));
    }
    lens_line(&digested.lens)
        .map_err(|err| runtime_failure("history query", format!("lens render failed: {err:?}")))
}

#[cfg(unix)]
fn check_deadline(
    check: &str,
    phase: &str,
    started: Instant,
    ms_budget: Option<u64>,
) -> Result<(), Error> {
    let Some(limit_ms) = ms_budget else {
        return Ok(());
    };
    let elapsed = started.elapsed();
    if elapsed > std::time::Duration::from_millis(limit_ms) {
        let elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        return Err(runtime_failure(
            check,
            format!("declined ({phase}/ms): elapsed {elapsed_ms}ms exceeded budget {limit_ms}ms"),
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn runtime_failure(check: &str, detail: String) -> Error {
    Error::CheckFailed {
        check: check.to_owned(),
        failures: vec![detail],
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
