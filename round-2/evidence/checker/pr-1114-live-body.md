## Linked issue

Refs flyingrobots/wesley#1112

The release and the install-line switch remain after this change.

## Kind of change

- [ ] Refactoring: no test and no golden file changes
- [ ] New feature: adds tests, edits none
- [ ] Bug fix: adds a test that was observed red on the unfixed code
- [x] Behavior change: the only kind that edits an existing expectation

## Problem

`wesley-cli-canon` is a standalone crate that is not in the published release set, so a release publishes six crates and omits it.

## Invariant affected

The published set is defined once in `xtask/src/release_crates.rs` and mirrored in the publish workflow, `.continuum/release.yml` and `RELEASE.md`.

## Approach

Add `wesley-cli-canon` (no workspace dependencies) to the set in dependency order and to each mirror. No version bump, tag or publish.

## Alternatives rejected

Bumping versions in this change: the release is a separate PR.

## Failure modes

A crate missing `README.md`, `Cargo.toml` or `src/lib.rs` in its package fails `release-prep-guard`.

## Tests added

`xtask/src/release_crates/tests.rs` (commit `95cd8b3c`):

- The membership test asserts `wesley-cli-canon` is in the published set. It failed before the list change with "wesley-cli-canon is published" and passes after.
- The ordering test asserts every crate comes after its dependencies. It passed before and after: the old list was already in order, so this guards future edits rather than demonstrating this change.

The `.continuum/release.yml` fixes (`da6d213a`, `96ccff0c`) are configuration with no test: one adds `wesley-ir`, which was already missing, and the other keeps `wesley-core` first as `xtask/src/autotag.rs` documents.

## Format and API compatibility

None.

## Determinism implications

None.

## Security implications

None. No workflow permissions change.

## Checklist

- [ ] One purpose, and small enough to review rigorously
- [ ] `cargo xtask preflight` passes
- [ ] `cargo xtask legacy-preflight` passes, if Node tooling or the lockfile changed
- [ ] No file over a limit in `docs/rust-standard.md` grew, and no ledger count rose
- [ ] The page that describes changed behavior is updated, and `CHANGELOG.md` has an entry
- [ ] No widened permissions or secrets in workflows
- [ ] Follow-on work is filed as issues

Merged with a merge commit. No rebase, no squash.

