# Watson: first deposition

Case `wesley-pr1130-r6`, round 3, standard tier. Target: flyingrobots/wesley pull request #1130 at head `fe7807f09dfb15ae34a480688380563884142876`. Phase: blind first deposition, initial inquiry. Plain voice. This deposition is frozen when returned.

## Reviewer basis and exposure

- Basis: a fresh agent context. I ran no probes and built nothing. Everything below is SOURCE inspection or INFERENCE from what a reader would see.
- Read: the role packet; `evidence/case/source/pr-1130-body.md`, `pr-1130.diff`, `issue-1120.json`, `issue-1131.json`, `issue-1136.json`, `issue-1142.json`, `pr-1130-checks.txt`, `delta-9d739797-fe7807f0.stat`; in `tree-watson`: `docs/ci.md` (whole), `CHANGELOG.md` (section headings and the two new entries), `crates/wesley-cli-canon/README.md` changes, the `cargo xtask` help text in `xtask/src/main.rs` (from the diff), and grep results over the tree for the old fixture path, `lean-core-check`, `preflight` and `TMPDIR`. I read `docs/testing-standard.md` lines 250 to 269 (rule 19).
- Prior exposure: issue #1142, which I was told to read, summarises round 2 findings F-7, F-8, F-10 and F-11 of the prior case. I did not read `prior-round-2-case.md`, `pr-1130-case-comment-before-r3.md`, `pr-1130-author-comment-*.md`, the comment index, the pull request's review comments, the evidence branch, other roles' directories or earlier case directories. I saw those file names in a directory listing.
- Not read: `RELEASE.md` in full (grepped only), `xtask/src/package_archives.rs`, the workflows, and the crate's other sources.

## Audiences and answers

### Repository maintainer deciding the merge

- Do I need to change anything? No action outside the merge decision itself. The body states why scope grew from #1120 into #1131, which is the main thing I would otherwise ask.
- Can I tell from this? Mostly. The body is specific about what the gate does, what it does not cover (benches, non-default features, other crates, paths above the workspace root), what was shown red and how, and what is deferred to #1136 and #1142. Two gaps: the evidence is dated to `7dab12f6` and earlier, not the head (W-F-1), and the body does not say why the gate does not reuse `xtask/src/package_archives.rs` as #1131's Approach suggested (W-F-6).

### Contributor who runs `cargo xtask preflight` locally or in the hosted product job

- Do I need to change anything? No, provided `tar` is on the `PATH` and `TMPDIR` is outside the checkout. Preflight gets about 30 seconds slower and builds once more in the temporary directory on every run. The hosted job picks the step up through preflight with no workflow change.
- Can I tell from this? From `docs/ci.md`, yes: line 15 names the step in preflight's sequence and line 97 says what it does, what it needs and what success looks like. From `CONTRIBUTING.md`, no (W-F-3). Nothing in the maintained docs says that an interrupted run leaves its scratch build behind (W-F-2).

### Release operator who will package and publish `wesley-cli-canon`

- Do I need to change anything? No. The crate is not yet in the published set (the body says #1114, a draft, adds it). The package gains the two fixture files. `cargo package` now prints `warning: ignoring test repository_schema ...`, which is expected.
- Can I tell from this? Yes if I read `docs/ci.md` line 97 or the body's Failure modes. `RELEASE.md` does not mention the crate or the warning, but the warning text itself says the file is not in the published package, so I would not expect an operator to stall on it. No finding.

### Downstream consumer or packager building or testing from the `.crate` archive

- Do I need to change anything? Only if something outside this repository referred to `test/fixtures/cli-canon/qw.canon.json` or `qw.canon.sha256`; the CHANGELOG Fixed entry names the move. Otherwise no: `cargo test` from the archive is the thing being fixed.
- Can I tell from this? Yes. The README says the fixtures are in the package and the schema is not, with an absolute link to it. The link points at `main`, not at the version I hold (W-F-5). The README and CHANGELOG do not say that the packaged manifest still declares `jsonschema`, which only the excluded test uses; the body and #1136 do (noted under W-F-6, informational).

### Contributor adding tests or `include_str!` reads to `crates/wesley-cli-canon`

- Do I need to change anything? Yes, a new habit: files a packaged target reads must be inside the crate directory, and a test that must read the repository's `schemas/` goes in a file the manifest excludes.
- Can I tell from this? Partly. The rule is stated in four places a contributor might or might not open: the module comment of `tests/canon_vectors.rs` ("Every input is inside the crate directory, so these tests also build from the packaged crate"), the comment on `exclude` in `Cargo.toml`, the module comment of `tests/repository_schema.rs`, and `docs/ci.md` line 97. The crate README does not say it, and the gate's failure is Cargo's bare `couldn't read` with no remedy (W-F-4).

## Findings

All findings are reader findings with basis SOURCE plus INFERENCE about reader behaviour. Severities are my proposals for the front office.

### W-F-1. The pull request body's evidence describes `7dab12f6`, not the head

- Reader: the maintainer deciding the merge.
- Observation: the body's commit list for the gate ends at `7dab12f6`; Table 1's timings are "at `7dab12f6`"; the #1114 merge-tree check is "At `7dab12f6`". The body does not mention the merge of `main` (#1104) at `bcaf2735` or the comment-only head commit `fe7807f0`, which per `delta-9d739797-fe7807f0.stat` touches `xtask/tests/packaged_tests.rs` (46 lines) among 19 files. The checklist box "`cargo xtask preflight` passes" carries no commit. In the checks snapshot, "Rust product preflight" at the head is `pending`.
- Wrong action it could cause: merging on the belief, from the body, that preflight and the gate passed at the head, when the body only evidences an earlier commit and the hosted run had not finished.
- Proposed severity: LOW. The hosted check at the head is visible to the maintainer separately and will settle it.
- Origin: INTRODUCED (by the head moving past the body). Disclosure: UNDISCLOSED to the maintainer.

### W-F-2. The maintained docs do not say an interrupted run leaves a scratch build in `$TMPDIR`

- Reader: a contributor who interrupts preflight (Ctrl-C) during or after this step.
- Observation: the body's Failure modes and issue #1142 (85 MB to about 0.5 GB per run, from round 2) say an interrupted run leaves its scratch build in the temporary directory. `docs/ci.md` line 97 says the build directory is new on every run and does not say where it is or that it can be left behind.
- Wrong action it could cause: repeated interrupted preflights fill `$TMPDIR` with builds the contributor does not know to delete.
- Proposed severity: LOW. Disclosure: DISCLOSED to the maintainer (body, #1142); UNDISCLOSED to contributors reading `docs/ci.md`. Tracked by #1142, whose acceptance allows documenting it.

### W-F-3. `CONTRIBUTING.md` and `docs/architecture.md` do not know the step exists

- Reader: a new contributor.
- Observation: `CONTRIBUTING.md` line 51 says preflight is "formatting, clippy with warnings denied, the documentation checks, the workspace tests, the lean-core check, and a CLI smoke run", then points to `docs/ci.md`. `docs/architecture.md` line 121 lists the `cargo xtask` commands without `packaged-tests` (it says to run `cargo xtask help` for the list, which does include it). Both lists were already incomplete before this change (neither names `rust-file-limits`; CONTRIBUTING omits `docs-replay`).
- Wrong action it could cause: small. A contributor whose `TMPDIR` is inside the checkout, or who lacks `tar`, meets a failing preflight step they were not told about. The refusal message ("set TMPDIR to a directory outside it") names the fix; a missing `tar` fails with a spawn error.
- Proposed severity: LOW. Origin: PRE_EXISTING incompleteness, extended by this change.

### W-F-4. A contributor who breaks the packaged build is not told the remedy where they will look

- Reader: a contributor adding a test or `include_str!` read to `crates/wesley-cli-canon`.
- Observation: the rule (keep what packaged targets read inside the crate; put a repository-reading test in an excluded file) is spread over two module comments, a manifest comment and one long bullet in `docs/ci.md`. The crate README does not state it. The gate's failure output is Cargo's `couldn't read` from inside a scratch directory, with no line saying what to do; #1142 (F-11 of round 2) tracks adding one.
- Wrong action it could cause: the visible precedent is an `exclude` entry. A contributor could fix a failing gate by excluding the new test file instead of moving its fixture into the crate, so a test that could have run from the package silently stops doing so. This is a plausible reading path, not an observed one.
- Proposed severity: LOW. Disclosure: the missing remedy line is DISCLOSED to the maintainer through #1142.

### W-F-5. The README's schema link points at `main`

- Reader: a downstream consumer reading the README on crates.io or docs.rs for a published version.
- Observation: `crates/wesley-cli-canon/README.md` now links the schema as `https://github.com/flyingrobots/wesley/blob/main/schemas/wesley-cli-canon-v1.schema.json` and says it is not part of the packaged crate.
- Wrong action it could cause: validating against the schema on `main` rather than the one that matched the version they hold, if the file changes after a release. The file name carries `v1`, which suggests it is meant to stay stable, so the practical risk is small.
- Proposed severity: INFORMATIONAL to LOW.

### W-F-6. Unexplained departures from the issues' suggested approach, and the unused development dependency

- Reader: the maintainer.
- Observation: issue #1131's Approach says "Reuse the packaging code in `xtask/src/package_archives.rs`". The new `xtask/src/packaged_tests.rs` runs its own `cargo package -p wesley-cli-canon --locked --offline --allow-dirty` and reads the archive from `<target>/package/`. The body's Alternatives table discusses build-directory reuse and Rust `tar`, but not this. Separately, the packaged manifest still declares `jsonschema`; the body and #1136 disclose that, but a packager reading only the README or CHANGELOG would not know it is unused from the archive.
- Wrong action it could cause: none I can name beyond the maintainer being unable to tell whether the duplication of packaging logic was deliberate. An Approach section is a suggestion, not acceptance.
- Proposed severity: INFORMATIONAL.

### W-F-7. Testing standard rule 19 does not name the new gate

- Reader: the maintainer, checking the gate against the binding testing standard.
- Observation: `docs/testing-standard.md` line 261 ("May gate") lists `lean-core-check` by name but not `packaged-tests`; ledger row 19 (line 345) says "Linux preflight runs workspace tests and lean-core tests". The gate is offline and builds in a fresh directory, so it reads to me as a hermetic Rust suite that the list already admits, but the standard does not say so.
- Wrong action it could cause: none likely; at most a reviewer questions whether the gate is admissible.
- Proposed severity: INFORMATIONAL.

## What reads clearly

- `docs/ci.md` line 97 is long but accurate to the code as I read it in the diff: it names the command, where it unpacks, both environment variables, the depth mirroring and its limit ("stays in the workspace"), the two failure conditions, the success line, the prerequisites, and the expected Cargo warning.
- The `cargo xtask help` line, "Run the wesley-cli-canon tests from its packaged crate, outside the workspace", is enough to find the command.
- The two CHANGELOG entries sit under `[Unreleased]` in Added and Fixed, say what changed and name the fixture move. The Added entry's second sentence ("builds in a directory of its own whatever target or build directory ... names") is awkward but parses.
- The body is candid about what was not shown: the gate was written after the fix, two unit tests were never shown red, and the environment-variable form of one integration test could not be made to fail on the stand-in.
- No stale reference to `test/fixtures/cli-canon/qw.canon.*` remains in the tree (grep, excluding `target/`, `.git/`, `node_modules/`). `test/fixtures/cli-canon/qw.graphql` stays and is still read by `crates/wesley-bin/tests/cli/cli_canon.rs`, as the body says.

## Limits

- I did not check any behavioural claim by execution (the count of 17 tests, the timings, the red runs, the mutant). Where I say a doc matches the code, I mean it matches the diff as I read it.
- I did not read the workflows, so "the hosted product job runs it without a workflow change" rests on `docs/ci.md` Table 1 and the preflight wiring in the diff.
- I did not check whether any release or package-check path treats Cargo warnings as errors.
- I assessed reader impact by simulation, not with real readers.
