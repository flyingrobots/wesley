//! `cargo xtask docs-replay`: replays the CLI sessions the documentation shows
//! against the built binary, and checks the generated CLI reference.

use crate::dev_history::{self, Session};
use crate::{Error, built_cli};

/// The documents whose shell sessions are replayed against the built CLI.
const REPLAYED_DOCUMENTS: [&str; 2] = ["README.md", "docs/getting-started.md"];

/// Builds the CLI, replays the sessions the documentation shows, and checks
/// that the generated CLI reference still matches the binary.
pub(crate) fn run() -> Result<(), Error> {
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    dev_history::run_scoped(
        "docs-replay",
        &["docs-replay-examples", "docs-replay-cli-reference"],
        argv,
        run_with,
    )
}

/// Runs the documentation replay checks inside an existing development-history session.
pub(crate) fn run_with(session: &mut Session) -> Result<(), Error> {
    let built_cli = built_cli::build_wesley(built_cli::Stdout::Announce)?;
    let built_cli = built_cli.to_string_lossy();

    let mut replay = vec![
        "scripts/run-doc-examples.mjs",
        "--wesley",
        built_cli.as_ref(),
    ];
    replay.extend(REPLAYED_DOCUMENTS);
    session.run_command("docs-replay-examples", "node", &replay)?;

    session.run_command(
        "docs-replay-cli-reference",
        "node",
        &[
            "scripts/generate-cli-reference.mjs",
            "--wesley",
            built_cli.as_ref(),
            "--check",
        ],
    )
}
