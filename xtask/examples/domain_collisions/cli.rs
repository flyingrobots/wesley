//! Parse the advisory command and write exactly one report or error.
use super::scan;
use serde_json::{Value, json};
use std::{
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

fn run(args: &[String]) -> io::Result<Value> {
    match args {
        [flag] if matches!(flag.as_str(), "--help" | "--schema") => {
            serde_json::from_str(include_str!("report.schema.json")).map_err(io::Error::other)
        }
        [root, schema, revision, rest @ ..] if !revision.is_empty() => {
            let mut policy = scan::Ownership::Unknown;
            let mut reviewed = false;
            let mut ignored = Vec::new();
            let mut args = rest.iter();
            while let Some(flag) = args.next() {
                match flag.as_str() {
                    "--ws01" => policy = scan::Ownership::Ws01,
                    "--ws03" => reviewed = true,
                    "--ignore" => ignored.push(
                        args.next()
                            .ok_or_else(|| io::Error::other("missing ignore path"))?
                            .clone(),
                    ),
                    _ => return Err(io::Error::other("expected --ws01, --ws03 or --ignore PATH")),
                }
            }
            let report = if reviewed {
                scan::reviewed_report
            } else {
                scan::report
            };
            report(Path::new(root), schema, revision, &ignored, policy)
        }
        _ => Err(io::Error::other(
            "expected ROOT SCHEMA REVISION [--ws01] [--ws03] [--ignore PATH]...",
        )),
    }
}

pub(crate) fn emit(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> ExitCode {
    let (write, status) = match run(args) {
        Ok(value) => (writeln!(stdout, "{value}"), ExitCode::SUCCESS),
        Err(error) => {
            let line = json!({"_schema":{"id":"wesley.domain_collisions","version":"1.0.0"},"event":"error","problem":error.to_string()});
            (writeln!(stderr, "{line}"), ExitCode::from(2))
        }
    };
    if write.is_err() {
        ExitCode::from(4)
    } else {
        status
    }
}
