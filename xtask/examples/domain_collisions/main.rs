//! Run the opt-in Rust advisory experiment on a frozen consumer snapshot.
#![forbid(unsafe_code)]
mod cli;
mod scan;

use std::{env, io, process::ExitCode};

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    cli::emit(&args, &mut io::stdout().lock(), &mut io::stderr().lock())
}
