//! Run the opt-in Rust advisory experiment on a frozen consumer snapshot.
#![forbid(unsafe_code)]
mod scan;

use serde_json::{Value, json};
use std::{
    env,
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
            let mut ignored = Vec::new();
            let mut args = rest.iter();
            while let Some(flag) = args.next() {
                match flag.as_str() {
                    "--ws01" => policy = scan::Ownership::Ws01,
                    "--ignore" => ignored.push(
                        args.next()
                            .ok_or_else(|| io::Error::other("missing ignore path"))?
                            .clone(),
                    ),
                    _ => return Err(io::Error::other("expected --ws01 or --ignore PATH")),
                }
            }
            scan::report(Path::new(root), schema, revision, &ignored, policy)
        }
        _ => Err(io::Error::other(
            "expected ROOT SCHEMA REVISION [--ws01] [--ignore PATH]...",
        )),
    }
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let (write, status) = match run(&args) {
        Ok(value) => (writeln!(io::stdout().lock(), "{value}"), ExitCode::SUCCESS),
        Err(error) => {
            let line = json!({"_schema":{"id":"wesley.domain_collisions","version":"1.0.0"},"event":"error","problem":error.to_string()});
            (writeln!(io::stderr().lock(), "{line}"), ExitCode::from(2))
        }
    };
    if write.is_err() {
        ExitCode::from(4)
    } else {
        status
    }
}
