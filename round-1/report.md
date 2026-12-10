## What holds

The change does what issue #1120 asks. These were run in this review at `36822211`, on macOS with Rust 1.100.1:

- `cargo package -p wesley-cli-canon`, then `cargo test` in the unpacked archive outside any workspace: exit 0, 12 + 4 tests and 1 documentation example. Two investigators ran it separately and built the same archive (SHA-256 `ecf95075…2c90`, 18 files). At the base the same command fails with four `couldn't read` compile errors, and the documentation example fails the same way.
- The archive has the base's 16 files plus the two fixtures. No file is lost.
- The workspace runs the same 17 tests and 1 documentation example before and after. The moved schema test and the golden digest test each fail under a targeted mutant, so neither became vacuous.
- No other reader of the moved fixtures exists in the repository. `cargo xtask preflight` and `cargo publish --dry-run -p wesley-cli-canon` exit 0.
- A trial merge with draft #1114 at `16c26867` is clean; its four `release_crates` tests, `docs-check`, the three-crate `cargo package` command and the acceptance run pass on the merged tree.

## F-1 (LOW, confirmed, repair required): the bug fix ships no automated test

The body ticks "Bug fix: adds a test that was observed red on the unfixed code" and then says "it adds no automated test". `docs/testing-standard.md` rule 12 says every bug fix ships with a test observed red on the unfixed code, and names "hard to test" as no exemption; its one conversion is for a failure that cannot be reproduced, and this one reproduces on demand. Rule 3 says the test diff must match the declared kind. The reviewer checklist in the same standard says a "no" on either "needs a revision or a written risk decision".

The consequence was demonstrated. A mutant that adds one line to `tests/canon_vectors.rs`,

```rust
const _ESCAPES_THE_CRATE: &str = include_str!("../../../schemas/wesley-cli-canon-v1.schema.json");
```

passes `cargo test -p wesley-cli-canon --locked` in the workspace (exit 0) and fails only in the hand-run archive test (exit 101, `couldn't read`). No preflight step and no workflow builds tests from an archive (read from `xtask/src/preflight.rs` and the workflows; the mutant was run against the crate's test step, not a full preflight). So the defect can return with every gate green. If it does, `cargo test` from the archive fails to compile again; building, publishing and docs.rs are unaffected, which is why the severity is LOW.

Issue #1120's test plan asks only for the acceptance command run in the pull request evidence. That sets what the change must achieve; it does not waive rule 12, and neither the issue nor the pull request claims a waiver.

**Path to READY, one of two:**

- **Path A (revision).** R-1: add the gate of #1131 to this pull request: a `cargo xtask` step that packages `wesley-cli-canon` offline, unpacks the archive outside any workspace into a directory it owns, runs `cargo test` there with its own target directory, and reports the test counts, run where pull requests are gated. Show it red against the crate files of the unfixed tree and against the mutant above, in throwaway worktrees, and green at the new head. Then R-2: make "Kind of change" and "Tests added" name that check and its runs. #1131 lists #1120 as a prerequisite because the gate would fail on `main` before the fix; that does not stop both landing together.
- **Path B (written risk decision).** The repository owner states on this pull request that the fix merges without an automated test, as a departure from rules 3 and 12, with #1131 as the follow-up. Putting that in the body under "Kind of change" is the recommended form; an owner comment meets the same need. A reviewer cannot supply this decision.

## F-2 (LOW, confirmed, follow-up): the package keeps a development dependency no packaged target uses

`jsonschema` is used only by `tests/repository_schema.rs`, which the package excludes, but the packaged manifest still declares it. `cargo test` from the archive compiles 86 packages including the crate; 48 of them (`jsonschema` and 47 others) are there only because of `jsonschema`. Tests pass and library consumers are unaffected. The body's "Failure modes" does not mention it. Follow-ups: R-4 (add it to "Failure modes"), R-5 (file an issue deciding whether the schema test moves to an unpublished member so the package drops the dependency).

## F-3 (informational, accepted): small reader points

A comment in the packaged `tests/canon_vectors.rs` names `repository_schema.rs`, which is not in the package. The expected Cargo warning is explained in the pull request and commit message but not in the tree. `CHANGELOG.md` says "the `qw` digest fixture" for two files. The README links the schema on `main`. The body says the runs are "recorded in full" while the comment says `Compiling` lines were removed. None leads a reader to a wrong action. Optional wording is in Watson's Repair Menu (R-3, R-6).

## Checks and limits

- Decision check: a fresh reviewer checked every finding, ruling, repair, probe disposition and the decision, and recommended issuing `CHANGES_REQUIRED`. Its ten errata were applied, including the reconciled package counts in F-2.
- A fresh blind code pass was not required and was not run: this is the first round at one head, and each investigator began without findings.
- Not run: Linux, Windows, the declared minimum Rust version, a cold offline build, `legacy-preflight`, Prettier, markdownlint. GitHub reports all nine checks green; none of them builds tests from the archive.
- The #1114 result is bound to `16c26867`.
- No formal GitHub review was attempted, because GitHub does not accept one from the pull request's own author account. This comment carries the verdict.
- The pull request is marked draft.

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
