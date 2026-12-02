# Replaying the diagnostic exhibits

Build Wesley at the pinned head with `cargo build --locked -p wesley-cli`. Use
the resulting `wesley` binary. The checked-in historical fixture is
`test/fixtures/parser-diagnostics/parser-syntax-error.graphql` at that head.

From the reviewed checkout, set `CARGO_TARGET_DIR` to the Cargo target
directory and `HOME` to the absolute path of this exhibit directory for the
following subprocess. The script reads its bundled fixtures relative to
`HOME` and transmits no data.

```sh
CARGO_TARGET_DIR=/path/to/target HOME=/path/to/exhibit sh /path/to/exhibit/diagnostics.sh
```

The harness requires status 1 from each malformed-input command and a failed
Git lookup of the nested diagnostic label. The compared filenames and
coordinates are shown in the transcript and interpreted in the case.
This is an investigative witness of the reviewed defect. A maintained
regression must assert the desired fixed behavior, and should fail on the
reviewed head before it is added to the suite.

## Focused runs

```sh
cargo test --locked --offline -j 2 -p wesley-core -p wesley-cli --test parse_location --test schema_parse_location
cargo xtask preflight
cargo fmt --all --check
```

The fresh base replay used the same two integration test files copied into a
private archive of the base, a distinct Cargo target, and `--no-fail-fast` so
both targets ran. The first assertion in the CLI route sweep stops that test,
so its baseline failure cannot calibrate every later command.

Rust 1.100.1 and Cargo 1.100.1 ran on arm64 macOS with rustfmt 1.11.0. The
sandbox blocked network and writes outside the case pilot, and Cargo used the
existing dependency cache read-only. The guard capped each invocation at 145
seconds, 1 GiB scratch, 8 MiB log, and two Cargo jobs. Some compiler invocations
printed SDK cache permission warnings. The focused exit was 0, fresh base
exit was 101 at diagnostic assertions, preflight exited 1 at formatting, and
its later stages were not reached. The format control at the base exited 0.

The diagnostic transcript includes a case-local absolute path to demonstrate
the bad label shape. The filing projection redacts the machine path.
