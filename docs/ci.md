# CI

What runs on a pull request, what runs on `main`, and how to run the same things locally. The workflows are in `.github/workflows/`; this page names them by their file.

## The one command

Run the product preflight from the repository root to check the compiler locally.

```bash
cargo xtask preflight
```

_Listing 1. Run the native checks used by the product job._

Preflight checks the Git identity, runs `cargo fmt --check`, checks Rust file sizes, then runs `cargo clippy --workspace --all-targets -- -D warnings`, the documentation checks, `cargo test --workspace`, `cargo xtask lean-core-check`, `cargo xtask packaged-tests`, a smoke run of the CLI, and `cargo xtask docs-replay`, which replays the documented sessions. It needs Node for that last step. Run it before opening a pull request. The lean core check runs Clippy with warnings denied on all `wesley-core` targets with default features disabled, runs its tests, and checks its normal dependency graph for an async runtime.

In hosted CI (`rust-native.yml` and `release-crates.yml`), preflight runs with `WESLEY_PREFLIGHT_SKIP_SLOW_XTASK_TESTS=1` so `xtask/tests/generation_recovery.rs` and `xtask/tests/generation_stage.rs` are skipped in the debug workspace run (`cargo-test-workspace` runs `--exclude xtask` and `cargo-test-xtask-fast` runs every other `xtask` binary/integration target). Both suites are ~18× faster in release mode and still run on every PR and push in the parallel `Rust release tests` job (and explicitly in `release-gauntlet`). Set `WESLEY_PREFLIGHT_SKIP_SLOW_XTASK_TESTS=1` locally only when pairing preflight with `cargo test --release -p xtask --test generation_recovery --test generation_stage --locked`.

## On a pull request

The two required validation workflows cover the product and repository tooling. The security workflows have separate responsibilities.

| Workflow                | What it runs                                                                             |
| ----------------------- | ---------------------------------------------------------------------------------------- |
| `rust-native.yml`       | Dependency policy, native preflight, Bats, release tests, doctests and parser fuzz smoke |
| `preflight.yml`         | Repository hygiene, retired import protection and Node tooling tests                     |
| `dependency-review.yml` | Review of new dependencies                                                               |
| `codeql.yml`            | Rust and JavaScript/TypeScript analysis                                                  |

_Table 1. Checks that run when a change is proposed._

The Pages workflow builds the compiler WebAssembly and packages the Rust and TypeScript browser emitters from the immutable repository revisions named in `pages.yml`, patching the Rust browser emitter's `wesley-ir` and `wesley-core` dependencies to this checkout so it reads the IR wire version produced by the browser compiler. The compiler returns L1 IR JSON and its registry hash. Before uploading the site, CI checks that response and runs both emitter modules against the IR. The artifact includes emitter and dependency license files at `emitters/licenses/`. The playground loads both modules when it first compiles a valid schema. The modules generate the Rust and TypeScript workbench files and terminal output from the compiler’s IR. A module-load failure appears in its model file and terminal output. The next valid compilation retries that module. The Chrome smoke gives the first DevTools command up to 30 seconds to start. A process exit or a closed DevTools pipe reports the failed command and elapsed time. The remaining emitter migration is tracked in [#882](https://github.com/flyingrobots/wesley/issues/882).

The native product job also runs on pushes to `main`. It verifies the SHA-256 digests of the pinned cargo-deny and cargo-audit release archives before extracting their executables. To reproduce the dependency checks locally with cargo-deny 0.22.2 and cargo-audit 0.23.0 installed, run:

```bash
cargo deny --workspace --locked check -D index-failure -D index-cache-load-failure
cargo audit --file Cargo.lock
```

_Listing 2. Check the workspace dependency graph and audit the committed lockfile._

The policy includes development dependencies and all features. Yanked packages, unapproved licenses and unknown sources fail the check. Multiple versions of a crate generate warnings. The release guard continues to run its own lockfile audit.

`verify-contributor-container.yml` runs when a pull request changes `.devcontainer/` or the verification workflow itself. It starts the contributor container, installs the locked dependencies through its setup command and runs `cargo xtask preflight` inside it.

The Windows job runs NTFS artifact replacement and the [CLI output destination tests](../crates/wesley-bin/tests/cli/emit.rs). The destination tests exercise alias refusal and confirm that distinct hard-link names can receive separate outputs.

The Windows job also runs the [directive-definition suite](../crates/wesley-core/tests/directive_definitions.rs) and [enum-directive suite](../crates/wesley-core/tests/enum_directives.rs). These compare lowered JSON and registry hashes against the committed fixtures and check how ordered enum directives affect the wire format. The job also validates standalone SDL fixtures against the IR contract and replays the schema, operation, and project-manifest parser corpus. The Linux workspace test run includes all four suites.

Both required validation workflows run for every PR and every push to main. The product job discovers Bats suites by glob, so a new suite runs without editing the workflow. A glob that matches nothing fails the step.

The static-server HTTP tests start a loopback listener for each case. They pass `--port=0`, read the bound port from that process’s startup message, and stop the listener during teardown. Bats owns the site files and server logs in each test’s scratch directory.

Run `node scripts/serve-static.mjs --dir=PATH` to serve a directory locally. Tests can import its path and content-type helpers without opening a listener.

The IR fixture-generator suite runs the built Wesley CLI from a test-owned directory. It compares both generated L1 files with the reviewed small-schema fixture and checks that a mixed batch still writes the valid fixture when an invalid schema fails.

The Linux parser fuzz job runs three coverage-guided targets through the public GraphQL SDL, operation-selection and project-manifest APIs. The smoke run starts from temporary copies of the [parser replay corpus](../crates/wesley-core/tests/corpus/parser-cases.json). It uses AddressSanitizer, a fixed seed and 512 executions per target. The stable workspace runs the same checked-in corpus with expected parser results on Linux and Windows.

To run the smoke locally with a C++ compiler available, prepare the pinned toolchain and tool, then run the suite offline.

```bash
rustup toolchain install nightly-2026-12-03 --profile minimal
cargo install cargo-fuzz --version 0.13.2 --locked
cargo +nightly-2026-12-03 metadata --locked --format-version 1 --manifest-path fuzz/Cargo.toml >/dev/null
CARGO_NET_OFFLINE=true python3 fuzz/smoke.py
```

_Listing 3. Prepare fuzz dependencies and run the bounded parser smoke from the repository root._

The separate [fuzz workspace](../fuzz/Cargo.toml) keeps libFuzzer and its NCSA-licensed LLVM runtime out of the normal product build and release. A crash writes its input under `fuzz/artifacts/`. On smoke failure, download any saved inputs from the run’s `parser-fuzz-artifacts` artifact. If a target exceeds the 300-second limit, the smoke runner terminates its process group before removing the temporary corpus. Reduce new regression cases and add their expected behavior to the checked-in replay corpus.

The native CLI integration suite compiles the reviewed Rust model fixture with the workspace’s locked dependencies. The emitter test compares current output with that same file. After dependencies are cached, run `cargo test --offline --locked -p wesley-bin --test compiled_rust_fixture` to check the consumer locally.

`legacy-preflight` is `scripts/preflight.mjs`. It runs, and fails on any of:

- the Git identity guard, and the unit tests under `scripts/*.test.mjs`;
- ESLint;
- `actionlint` over every workflow;
- the Markdown link check;
- markdownlint over every tracked Markdown file except the vendored bats plugins under `test/vendor/`, which `.markdownlint-cli2.jsonc` excludes with its reason;
- the forbidden machine-local path check and the package manager policy;
- Prettier, over every tracked file that `.prettierignore` does not name. The file list comes from Git, so a tracked file under a git-ignored path is checked too; each exclusion in `.prettierignore` says why it is there;
- the Apache-2.0 license audit.

## On `main` only

The autotag workflow tags a merged release PR. Scorecard runs weekly or on manual dispatch. The release guard requires successful product and hygiene workflow runs from a push to main at the exact release commit.

`release-crates.yml` runs from a release tag. [RELEASE.md](../RELEASE.md) describes it and the autotag workflow.

## Tests

A test executes something and checks what happened. Tests do not search documentation, workflow files, or source code for strings.

- Rust file sizes and names: run `cargo xtask rust-file-limits` from the repository root. Product preflight runs the same check on tracked and untracked, nonignored Rust sources. See [the Rust standard](rust-standard.md#24-ci-gates) for thresholds and historical allowances.
- Rust: `cargo xtask preflight` runs the debug workspace tests. The hosted product job also runs `cargo test --release --workspace --all-features --locked` to exercise optimized code and Rust documentation examples. Run this command separately to reproduce that step locally or inside the contributor container. Its artifacts use the release profile.
- Packaged crate: `cargo xtask packaged-tests`, which preflight runs, packages `wesley-cli-canon`, unpacks the `.crate` archive into a scratch directory outside the workspace and runs `cargo test --locked --offline` there, with a build directory that is new on every run. It sets `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` for that run, so a target or build directory named in the environment or in a Cargo configuration file is not used. It unpacks the archive as deep below an empty directory as the crate lies below the workspace root, so a path that climbs out of the crate and stays in the workspace finds nothing, whatever surrounds the scratch directory. It fails when a test or documentation example among the targets plain `cargo test` builds reads a file outside the archive through a path that stays in the workspace, which the workspace tests cannot see, and when no test passed. A relative path that climbs above the workspace root or an absolute path is not caught by this layout. On success its last line reports the count, for example `xtask: packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`. It needs `tar` on the `PATH` and the dependencies already in Cargo's cache. The test in `crates/wesley-cli-canon/tests/repository_schema.rs` reads the JSON Schema at the repository root, so the crate's manifest excludes it from the package and only the workspace run executes it; Cargo reports that exclusion as a warning each time it packages the crate.
- Node: `pnpm test`.
- bats: the suites under `test/` run the CLI, the fixture generators, and the static file server, and check their output. To run them all:

  ```bash
  pnpm run setup:bats-plugins && BATS_LIB_PATH=test/vendor bats test/*.bats
  ```

  _Listing 4. Run the checked-in shell suites against the current workspace._

  `bats` itself is a prerequisite: `brew install bats-core`, or `apt install bats`. `setup:bats-plugins` only verifies the assertion plugins vendored under `test/vendor`; it does not install the runner.

The documentation is checked only by executing things:

- Links are followed and must resolve: `cargo xtask docs-check`.
- Repository hygiene also checks Markdown links to headings and explicit anchors. A leading slash resolves from the repository root. Start YAML frontmatter on the line after the opening `---` so the checker can distinguish metadata from a thematic break followed by a Setext heading.
- The sessions in `README.md` and `docs/getting-started.md` are replayed in a scratch directory against the built CLI: `cargo xtask docs-replay`, which preflight runs, and `test/docs-examples.bats` in CI. What the CLI prints, and the files it writes, are compared with what the page shows. Every `wesley` command a page names, and every option written directly after `wesley`, must be one that `wesley --help` lists: in a block that is run, in one that is not, and in an inline code span in the prose. Each page must contribute: a page with nothing run or nothing compared fails, and the replay prints how many commands it ran, outputs it compared, and names it checked.
- `docs/cli.md` must equal what the binary's help prints today, for every command family the root help lists; the same suite checks it.

The replay reads these annotations from the Markdown:

| Annotation                     | Before             | Meaning                                               |
| ------------------------------ | ------------------ | ----------------------------------------------------- |
| `<!-- file: NAME -->`          | any fenced block   | write the block to `NAME`                             |
| `<!-- exit: N -->`             | a `bash` block     | its commands exit `N`                                 |
| `<!-- norun: WHY -->`          | a `bash` block     | shown, not run; its command names are still checked   |
| `<!-- shows: NAME -->`         | a block not `bash` | a contiguous excerpt of `NAME`, which a command wrote |
| `<!-- stdout: json-subset -->` | a `json` block     | every key and value shown is in the real output       |

_Table 2. Replay annotations attach expected inputs and outputs to a command._

A block takes one annotation, so none can switch another's check off. `shows` accepts only a file that a replayed command created or changed: a fixture the page wrote itself with `file` proves nothing about a command. A `file` block is only a fixture: whatever its language, it is never run and never compared.

A `text` block directly after a `bash` block is that block's exact output. A stream the page does not show must be empty: a command that prints a warning the page omits fails the replay.

The replay fails closed. Each of these is a failure, not something it skips:

- an annotation it does not know, one written without its colon, one given twice, one not directly before a block, two on one block, or `norun` or `exit` on a block with no `wesley` command;
- a fence left open, or a `wesley` line that would not run: indented, behind a wrapper such as `env` or `FOO=1`, or in an `sh`, `shell` or `console` fence, since only `bash` fences are replayed;
- in a command that is run: a pipe, redirect, quote or other shell syntax, since no shell interprets it, and an argument that is an absolute path or climbs out with `..`;
- an output block with no command before it, a comparison that compares nothing, and a JSON block that repeats a key, since only the last would be compared;
- a `file` or `shows` path outside the scratch directory;
- a command that does not finish within ten seconds (`--timeout-ms` changes the wait).

`test/docs-replay-refusals.bats` gives it one broken page per rule and requires each to be refused with a message that names the problem.

The scratch directory is a working directory, not a sandbox. Refusing path arguments that leave it stops a documented command from writing into the checkout; it does not contain a command that finds a path some other way.

Prettier does not reformat code inside Markdown here, because an excerpt has to stay byte for byte what the tool printed.

## Git hooks

`scripts/install-hooks.sh` points Git at `.githooks/`.

The pre-commit hook runs `node scripts/check-forbidden-literals.mjs --staged` on every commit to reject machine-local path literals, and keeps `pnpm-lock.yaml` in step with resolution-affecting manifest changes (running `pnpm lint` after a lockfile update).

The pre-push hook (`scripts/pre-push-sanity.mjs`) runs fast local sanity checks only: when a push changes Rust sources, `Cargo.toml`, or `Cargo.lock`, it runs `cargo fmt --check` and `cargo check --workspace --all-targets`. Full product preflight (`cargo xtask preflight`), `cargo xtask legacy-preflight`, `cargo xtask repo-bats`, and the release test suite run in parallel in CI (`rust-native.yml` and `preflight.yml`), not inside the push hook.

## Development history

`cargo xtask preflight`, `test`, `legacy-preflight`, `repo-bats`, `lean-core-check`, `docs-replay`, and `check --id <id> -- <command>` stream child subprocess output live and record structured Parley-vous execution receipts and daily history segments in a shared repository-scoped store under `<git-common-dir>/parley-vous-dev/` (isolated from worktree `.parley-vous/` product receipts and shared across linked Git worktrees). Passing runs retain structured execution evidence (`inv`, Git `HEAD`, worktree, trigger, selected checks, duration, exit status) and discard raw output by default; failing or `SIGINT`/`SIGTERM`-interrupted streamed commands also emit a sibling `check.diagnostic` record with bounded observed diagnostics (stored as verified Parley-vous sidecars above 64 KiB; `history open <run>:<diag_seq>` surfaces the payload under `.record.output` with `.sidecar.state == "intact"`, while opening the sibling `sidecar` record surfaces `.held.output`), extracted failing test names, and a structured `error` record. Synchronous in-process steps inside `preflight` (`git-identity`, `rust-file-limits`, `manifest-lints`, `docs-check`, `packaged-tests`, `lean-core-tree`) record pass/fail outcomes and observe pending interruption at step boundaries. Any history-recording error prints a warning to stderr and never changes a check's exit status. Recording and `history query`/`history open` currently require a Unix host; on Windows, check execution degrades fail-open with a stderr warning and `history` subcommands report an unsupported-host error.

Inspect prior runs without conversational context (both `history query` and `history open` are pure read-only operations that never write to the store):

```bash
cargo xtask history query --view what-failed
cargo xtask history query --view everything --no-fold --records 100
cargo xtask history open <run>:<seq>
```

_Listing 5. Query the Parley-vous development history stream and open individual records or sidecar diagnostics._

Set `WESLEY_DEV_HISTORY_DIR` to relocate the store or `WESLEY_DEV_HISTORY=off` to disable recording (`history query` and `history open` still read the store when `WESLEY_DEV_HISTORY=off`). The unpublished `xtask` crate declares `rust-version = "1.100"` for its pinned Parley-vous dependency and is excluded from the `minimum-rust` workflow job; all published Wesley crates remain on the workspace 1.88 MSRV.

## Toolchain

The checkout pins Rust 1.100.1 in `rust-toolchain.toml`. Use Node `^22.13`, `^24`, or `>=26` and the pnpm version named in `package.json`. Follow the [contributor setup](../CONTRIBUTING.md) to install Corepack if necessary and activate pnpm.

`actionlint` is optional locally (`brew install actionlint`, or `go install github.com/rhysd/actionlint/cmd/actionlint@latest`). Without it, `legacy-preflight` says the workflows were not linted and carries on. In CI (`CI=true`) a missing `actionlint` fails the run, so a workflow is never merged unlinted.

The gate runs `actionlint -shellcheck= -pyflakes=`. Left alone, actionlint runs whatever `shellcheck` and `pyflakes` are on the machine, so the same workflow could pass on a laptop and fail on a runner, or start failing when the runner image upgrades. With them off the verdict is the same everywhere. The cost is that the shell inside `run:` blocks is not linted by this gate.
