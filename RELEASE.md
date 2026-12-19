# Releasing

A release is a version bump merged through a pull request, a tag made by a workflow, and a publish job started by a maintainer. This page is the whole procedure.

Tags are immutable. A release that turns out to be wrong is fixed by releasing the next version, never by moving a tag.

## What gets released

Seven crates are published to crates.io in dependency order. `wesley-ir` comes first, followed by `wesley-cli-canon`, `wesley-core`, `wesley-emit-codec`, `wesley-emit-rust`, `wesley-emit-typescript`, `wesley-bin`. They share one version and pin each other exactly (`=X.Y.Z`). The root `package.json` carries the same version but is not published.

A version with a hyphen (`0.3.0-alpha.2`) is a pre-release. It is published to crates.io, where it must be asked for by exact version, and its GitHub Release is marked as a pre-release and not as `latest`.

## 1. Prepare

Before cutting a release that introduces a crate not yet published on crates.io (such as `wesley-bin` and `wesley-cli-canon` prior to their first release), reserve each unclaimed crate namespace on crates.io under an authorized Wesley owner (`flyingrobots`). Do not tag the release while any crate in the published set is unclaimed, so an external account cannot squat the name ahead of the publish workflow.

On a branch named `release/vX.Y.Z`:

1. Set the version in each workspace crate manifest and in `package.json`. Set every sibling requirement to `=X.Y.Z`. Then run `cargo check`, which rewrites the workspace entries in `Cargo.lock`.
2. Refresh the pages that quote the version. `wesley doctor` prints it, and CI replays the documented sessions, so a bump that skips this fails the build:

   ```bash
   node scripts/generate-cli-reference.mjs --wesley "$(cargo xtask built-cli)"
   cargo xtask docs-replay
   ```

   _Listing 1.1. Refresh the CLI reference for this release._

   The last command reports each place `docs/getting-started.md` or the README disagrees with the binary; correct the page to match. Update the checkout version shown in the tutorial and the release version in the crate READMEs. Keep the tutorial’s registry install example pinned to a published version.

3. In `CHANGELOG.md`, move the entries under `## [Unreleased]` into a new `## [X.Y.Z] - YYYY-MM-DD` section. Use the UTC date. The publish workflow copies this section into the GitHub Release, so it is the release notes.
4. Run the checks:

   ```bash
   cargo xtask release-prep-guard --version X.Y.Z
   cargo xtask release-check
   ```

   _Listing 1.2. Check the proposed release version against the workspace._

   `release-prep-guard` checks the versions, the sibling pins, the changelog section, that no open GitHub issue mentions the version, and, for each of the seven published crates, that the package would include `Cargo.toml`, `README.md`, and `src/lib.rs` or `src/main.rs`. That is a minimum: it does not reject a file that should not be there, so read `cargo package --list` yourself if a crate's contents changed. `release-check` runs the full preflight, builds the optimized CLI and runs it, and packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command. Cargo verifies the core package against the packaged IR from a temporary registry before the new `wesley-ir` version is on crates.io. The publish job packages the emitters and CLI against their released dependencies.

5. Open a pull request whose title names the tag, for example `chore(release): prepare vX.Y.Z`. The autotag workflow requires the branch name, the title, and the manifest version to agree.

## 2. Merge

Merging the pull request is the decision to release. It starts `release-autotag.yml` on the merge commit, which:

1. requires successful main-push product and hygiene runs for the tagged commit,
2. runs `release-prep-guard` and `release-check`,
3. creates the annotated tag `vX.Y.Z` locally and runs `cargo xtask release-guard --tag vX.Y.Z` against it,
4. pushes the tag, unless `main` had already moved past the release commit.

The tag is unsigned. Its provenance is the workflow run that created it.

If the run fails, inspect the annotated tag and the commit it identifies with `git ls-remote --tags origin refs/tags/vX.Y.Z 'refs/tags/vX.Y.Z^{}'`. Compare the SHA on the `^{}` line with the merged release-preparation commit. A run that is cancelled after the push reports failure although the tag was made. If the tag exists and points at the release commit, continue. If it does not, nothing was released: fix the cause through a new pull request. If `main` moved before the push, do not tag either commit by hand; prepare the release again.

## 3. Publish

A tag pushed by a workflow does not start other workflows, so start the publish job yourself:

```bash
gh workflow run release-crates.yml --ref vX.Y.Z
```

_Listing 3.1. Dispatch publication for an existing release tag._

It runs `release-guard` again, creates a draft GitHub Release from the changelog section, publishes the seven crates, and then finalizes the Release. It refuses to run from anything but a tag.

The job uses one crates.io token from the `CARGO_REGISTRY_TOKEN` secret. A crate's first publication creates it on crates.io, so that run needs a token allowed to publish new crates. The next release creates `wesley-cli-canon` and `wesley-bin`, which are not on crates.io yet, and updates the other five, so its token needs both permissions. Once every crate exists, a release needs update permission only. If crates.io rejects an upload, correct the credential and re-run the failed job. The tag stays fixed, and the job skips an already-indexed version only after verifying that it is not yanked, is owned by an authorized Wesley crates.io owner (`flyingrobots`), and its sparse-index SHA-256 matches the locally packaged `.crate` archive for the tag. Any owner mismatch, checksum mismatch, or verification error fails closed.

```bash
gh secret set CARGO_REGISTRY_TOKEN --repo flyingrobots/wesley
```

_Listing 3.2. Set the registry token for the publishing workflow._

Run that in a terminal, where it prompts for the value. Without a terminal it reads standard input, and an empty standard input stores an empty secret.

## 4. Verify

Ask the registry, not a checkout. Run `verify-published-crates` against the checked-out release tag so crates.io ownership and `.crate` SHA-256 checksums are verified for all seven published crates, and confirm the GitHub Release is published:

```bash
(
  set -e
  cargo xtask verify-published-crates --tag vX.Y.Z
  gh release view vX.Y.Z
)
```

_Listing 4.1. Verify crates.io ownership, archive checksums, and the matching release._

Confirm that all seven crates pass ownership and archive SHA-256 verification against crates.io and that the GitHub Release is published.

## Appendix A. If autotag cannot run

Only when the workflow itself is unavailable, and never to get around a check that failed: on `main`, synced with `origin/main`, at the release commit,

```bash
(
  set -e
  cargo install cargo-audit --locked
  cargo xtask release-prep-guard --version X.Y.Z
  cargo xtask release-check
  cargo xtask wait-release-ci
  git tag -s vX.Y.Z -m "release: vX.Y.Z"
  cargo xtask release-guard --tag vX.Y.Z
  git push origin vX.Y.Z
)
```

_Listing A.1. Run the release guards before pushing a signed tag._

`release-guard` runs `cargo audit`, which is not part of a Rust installation; the workflow installs it, and by hand you must. Install it first, so that the guard cannot fail for that reason after the tag already exists. If the guard does fail, delete the local tag (`git tag -d vX.Y.Z`) before anything else: it has not been pushed.

A tag pushed by a person starts `release-crates.yml` by itself. Do not dispatch it as well.
