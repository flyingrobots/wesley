//! Parley-vous development-history instrumentation for `xtask` check executions.
//!
//! Records structured execution receipts for both passing and failing check runs into a
//! repository-scoped development history stream shared across Git worktrees, while keeping
//! live terminal output intact and treating any instrumentation failure as fail-open.

mod capture;
#[cfg(unix)]
mod git_identity;
mod ports;
mod query;
mod query_args;
mod records;
mod runner;
mod session;
mod signals;

pub(crate) use query::run_history_cli;
pub(crate) use session::Session;

use crate::Error;
use std::env;
use std::ffi::OsString;

/// Runs `body` inside an instrumented development-history [`Session`], closing the receipt
/// explicitly before returning the check result.
pub(crate) fn run_scoped<F>(
    command: &str,
    selected_checks: &[&str],
    argv: Vec<String>,
    body: F,
) -> Result<(), Error>
where
    F: FnOnce(&mut Session) -> Result<(), Error>,
{
    run_scoped_with_command(command, selected_checks, None, argv, body)
}

fn run_scoped_with_command<F>(
    command: &str,
    selected_checks: &[&str],
    executed_command: Option<&[String]>,
    argv: Vec<String>,
    body: F,
) -> Result<(), Error>
where
    F: FnOnce(&mut Session) -> Result<(), Error>,
{
    let mut session = Session::start(command, selected_checks, executed_command, argv);
    let outcome = body(&mut session);
    if let Err(err) = &outcome {
        session.record_unrecorded_failure(command, err);
    }
    session.finish();
    if outcome.is_ok()
        && let Some(sig) = signals::pending_signal()
    {
        return Err(Error::CommandFailed {
            command: command.to_owned(),
            code: 128_i32.saturating_add(sig),
        });
    }
    outcome
}

/// Runs a single command under a dedicated development-history receipt.
pub(crate) fn run_single_command(
    command: &str,
    check_id: &str,
    program: &str,
    args: &[&str],
) -> Result<(), Error> {
    let argv: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let mut executed = Vec::with_capacity(args.len().saturating_add(1));
    executed.push(program.to_owned());
    executed.extend(args.iter().map(|arg| (*arg).to_owned()));
    run_scoped_with_command(command, &[check_id], Some(&executed), argv, |session| {
        session.run_command(check_id, program, args)
    })
}

/// Runs `cargo xtask check --id <id> -- <program> [args...]`.
pub(crate) fn run_check_cli(args: &[OsString]) -> Result<(), Error> {
    let CheckCliAction::Run(parsed) = parse_check_args(args)? else {
        print_check_help();
        return Ok(());
    };
    let arg_refs: Vec<&str> = parsed.command_args.iter().map(String::as_str).collect();
    let argv: Vec<String> = env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let mut executed = Vec::with_capacity(parsed.command_args.len().saturating_add(1));
    executed.push(parsed.program.clone());
    executed.extend(parsed.command_args.iter().cloned());
    run_scoped_with_command(
        "check",
        &[parsed.check_id.as_str()],
        Some(&executed),
        argv,
        |session| session.run_command(&parsed.check_id, &parsed.program, &arg_refs),
    )
}

fn print_check_help() {
    println!(
        "\
Run an arbitrary check command with Parley-vous dev-history recording

Usage:
  cargo xtask check --id <check-id> -- <program> [args...]"
    );
}

enum CheckCliAction {
    Help,
    Run(CheckCliArgs),
}

struct CheckCliArgs {
    check_id: String,
    program: String,
    command_args: Vec<String>,
}

fn parse_check_args(args: &[OsString]) -> Result<CheckCliAction, Error> {
    let mut check_id: Option<String> = None;
    let mut index = 0_usize;
    let mut command_start: Option<usize> = None;
    while let Some(raw) = args.get(index) {
        let token = raw
            .to_str()
            .ok_or_else(|| Error::Usage("non-UTF-8 argument in `check`".to_owned()))?;
        match token {
            "--help" | "-h" => return Ok(CheckCliAction::Help),
            "--id" => {
                let next = index.saturating_add(1);
                let value = args
                    .get(next)
                    .and_then(|arg| arg.to_str())
                    .filter(|value| !value.trim().is_empty())
                    .ok_or_else(|| {
                        Error::Usage("`--id` requires a non-empty check id".to_owned())
                    })?;
                check_id = Some(value.to_owned());
                index = next;
            }
            "--" => {
                command_start = Some(index.saturating_add(1));
                break;
            }
            other => {
                return Err(Error::Usage(format!(
                    "unexpected argument `{other}` before `--` (usage: cargo xtask check --id <id> -- <program> [args...])"
                )));
            }
        }
        index = index.saturating_add(1);
    }

    let check_id = check_id
        .ok_or_else(|| Error::Usage("`check` requires `--id <check-id>` before `--`".to_owned()))?;
    let start = command_start
        .ok_or_else(|| Error::Usage("`check` requires `-- <program> [args...]`".to_owned()))?;
    let (program, command_args) = parse_command_slice(args.get(start..).unwrap_or_default())?;
    Ok(CheckCliAction::Run(CheckCliArgs {
        check_id,
        program,
        command_args,
    }))
}

fn parse_command_slice(command_slice: &[OsString]) -> Result<(String, Vec<String>), Error> {
    let Some(program_raw) = command_slice.first() else {
        return Err(Error::Usage(
            "`check` requires a program name after `--`".to_owned(),
        ));
    };
    let program = program_raw
        .to_str()
        .ok_or_else(|| Error::Usage("non-UTF-8 program name after `--`".to_owned()))?
        .to_owned();
    let mut command_args = Vec::new();
    for raw_arg in command_slice.get(1..).unwrap_or_default() {
        let text = raw_arg
            .to_str()
            .ok_or_else(|| Error::Usage("non-UTF-8 command argument after `--`".to_owned()))?;
        command_args.push(text.to_owned());
    }
    Ok((program, command_args))
}
