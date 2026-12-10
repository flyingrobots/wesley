<!-- markdownlint-disable MD041 -->

## Linked issue

Closes flyingrobots/wesley#1120

## Kind of change

- [ ] Refactoring: no test and no golden file changes
- [ ] New feature: adds tests, edits none
- [x] Bug fix: adds a test that was observed red on the unfixed code
- [ ] Behavior change: the only kind that edits an existing expectation

This is a bug fix, but it adds no automated test. The red observation is the issue's acceptance command, run by hand at the unfixed revision; see Tests added. No existing expectation is edited: one test moves to another file unchanged.

## Problem

`cargo test` fails to compile when it is run from the packaged `wesley-cli-canon` crate (the `.crate` archive that `cargo package` builds and crates.io serves). The integration tests and the documentation example in `src/lib.rs` use `include_str!` paths that leave the crate directory: two `qw` fixtures under `test/fixtures/cli-canon/` and the JSON Schema under `schemas/`. Those files are not in the archive.

## Invariant affected

Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package.

## Approach

- The two fixtures that only this crate reads, `qw.canon.json` and `qw.canon.sha256`, move to `crates/wesley-cli-canon/tests/fixtures/`. Git records both as renames with no content change. `test/fixtures/cli-canon/qw.graphql` stays, because `wesley-bin` reads it.
- The tests and the documentation example include the fixtures from their new place.
- The JSON Schema stays in `schemas/`. The one test that reads it, `qw_canon_fixture_validates_against_draft_2020_12_schema`, moves unchanged from `tests/canon_vectors.rs` to the new `tests/repository_schema.rs`, and `Cargo.toml` excludes that file from the package. It still runs in the workspace.
- `crates/wesley-cli-canon/README.md` names the new fixture path and says the schema is in the repository, not in the package. `CHANGELOG.md` has an Unreleased entry under Fixed.

## Alternatives rejected

| Alternative | Why not |
| --- | --- |
| Copy the schema into the crate | Two copies of a wire contract can drift, which is the risk the issue names. A check that the copies match would itself read a file outside the package. |
| Move the schema into the crate | `docs/rust-standard.md` rule 14.2 makes `schemas/` the definition, and the schema sweep in `crates/wesley-core/tests/generated_json_artifacts.rs` reads that directory. Moving the file would take it out of the sweep. |
| A symbolic link from the crate to the schema | A Windows checkout without symbolic-link support gets a text file holding the path, and the test would fail there. |
| Read the schema at run time and skip when it is missing | A test that returns early without asserting proves nothing (`docs/testing-standard.md`, rule 4). |

_Table 1. Alternatives for the schema test. Each one either duplicates the schema or weakens a test._

## Failure modes

- Cargo prints `warning: ignoring test repository_schema as tests/repository_schema.rs is not included in the published package` each time it packages this crate. That is the exclusion working. `cargo xtask` release commands read only Cargo's exit status.
- Nothing in CI builds tests from a packaged crate. A later `include_str!` that leaves the crate directory would compile in the workspace and fail only from the archive. flyingrobots/wesley#1131 tracks a gate for it.
- The packaged crate no longer runs the schema test. It runs only in the repository.

## Tests added

None. The evidence is the acceptance command from the issue, `cargo package -p wesley-cli-canon --locked` followed by `cargo test` in the unpacked archive, outside any workspace:

- Red at `f52c9b4d` (the tree of `main` at `713a6cd0`): the archive has 16 files, and `cargo test` stops at four `couldn't read` compile errors. `cargo test --doc` fails the same way on the documentation example.
- Green at `36822211`: the archive has 18 files, and 12 + 4 integration tests and 1 documentation example pass.

Both runs are author-time observations, recorded in full in the first pull request comment. In the workspace, `cargo test -p wesley-cli-canon` runs the same 17 tests and 1 documentation example as before (12 + 4 + 1 moved).

## Format and API compatibility

None. No library code changes. The package gains two fixture files and loses no file it had.

## Determinism implications

None.

## Security implications

None. No workflow changes.

## Relation to #1114

flyingrobots/wesley#1114 (draft, for flyingrobots/wesley#1112) adds this crate to the published set. The two pull requests can merge in either order. A trial merge of its head `16c26867` into `36822211` was clean, its four `release_crates` tests passed on the merged tree, and its `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` command succeeded there.

## Checklist

- [x] One purpose, and small enough to review rigorously
- [x] `cargo xtask preflight` passes
- [ ] `cargo xtask legacy-preflight` passes, if Node tooling or the lockfile changed
- [x] No file over a limit in `docs/rust-standard.md` grew, and no ledger count rose
- [x] The page that describes changed behavior is updated, and `CHANGELOG.md` has an entry
- [x] No widened permissions or secrets in workflows
- [x] Follow-on work is filed as issues: flyingrobots/wesley#1131 (a gate that repeats the acceptance run)

Merged with a merge commit. No rebase, no squash.

