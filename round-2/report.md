## Current findings (round 2, head eb3bc1be)

Repairs from round 1 are in place and verified: F-1 (RELEASE.md token wording), F-2 (`wesley-cli-canon` now in the pre-upload package verification) and F-5 (docs/README.md link). The pipeline publishes seven crates in dependency order with `wesley-cli-canon` included, and nothing in the release machinery lists six. Two documentation items still do not match the head.

### Required repairs

**F-7 (LOW, confirmed): RELEASE.md line 39 is out of date.** Reported independently by Holmes, Moriarty, Watson and the blind pass. It says `release-check` packages and builds `wesley-ir` and `wesley-core` together. `VERIFIED_PACKAGE_ARGS` now packages `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one command. A release operator would conclude that `wesley-cli-canon` is not verified before the first upload. This is a mismatch with acceptance criterion 5. Repair R-6 (DOC): name `wesley-cli-canon` in that sentence, for example "packages and builds `wesley-ir`, `wesley-cli-canon` and `wesley-core` in one `cargo package` command. Cargo verifies the core package against the packaged IR from a temporary registry before the new `wesley-ir` version is available on crates.io." Cargo does unpack the packaged IR from a temporary registry when verifying core (the checker ran it).

**F-8 (LOW, confirmed): the PR description does not describe the head.** Corroborated by Holmes, the blind pass and the checker, who read the live body (unchanged since round 1). It lists two tests and says the ordering test "passed before and after". The head has four tests, the ordering test was renamed and now reads the manifests, and the body does not mention the `VERIFIED_PACKAGE_ARGS` change, the RELEASE.md token rewrite, the docs/README.md link, the `.continuum` package reorder, CHANGELOG.md, the `documentation` field, or #1120. A maintainer would merge on a description of an earlier state. This mismatches acceptance criterion 7. Repair R-7 (PR_BODY): list the four tests by name and what each guards; say that the new tests were checked by mutation calibration, and let the author record which mutants they ran (the reviewers' mutants are not historical RED); add the changes above and link #1120. Proposed text is in the archived Watson report (WATSON_REPAIRS.md, W-R-2), with the corrections in the case errata.

### Follow-ups (do not change the decision)

- F-6 (MODERATE by impact if triggered, conditional): the manifest reader in the new tests scans only top-level dependency tables by key. A sibling dependency in a `[target.*]` table or under a renamed key (`package = "..."`) passes all tests; two mutants confirm it. None exists today, and `release_manifests.rs` already has a reader that handles both. Holmes and Moriarty rated it LOW and the blind pass MODERATE; it is a follow-up either way because the order is correct today.
- F-9 (LOW): the "verified before any upload" test covers only crates without dependencies. Removing `wesley-core` from the arguments, or adding `--no-verify`, still passes.
- F-10 (LOW, pre-existing): nothing ties `PUBLISH_CRATES` to the workspace's publishable members, the defect class behind #1112.
- F-3 (LOW): packaged tests and the doc example of `wesley-cli-canon` read files outside the crate. Unchanged, tracked in #1120. Publishing and `cargo doc` are unaffected.
- F-4 (LOW, pre-existing): the `.continuum/release.yml` verify command lacks `--registry crates-io`. Its package order now matches.

### Checked and passed

- `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` (the exact verification arguments) exits 0 for all three crates.
- `cargo test -p xtask` passes (73 tests), plus fmt and clippy. Both round 1 surviving mutants are now killed by the intended assertions.
- The publish order matches every real dependency (`cargo metadata`, three runs). `wesley-cli-canon` and `wesley-bin` are still absent from crates.io (404); the other five exist, so RELEASE.md line 68 is accurate for the next release.
- The tests are behavioral. They read manifests as TOML and assert over data, not text.
- A fresh blind pass, given no earlier findings, found the same two required items and nothing new that blocks.

### Not examined

`cargo xtask preflight` and `release-check` end to end, `cargo publish --dry-run`, workflow execution, packaging at the MSRV and on Linux, token scopes, and external Continuum tools. Evidence copies of source trees and build directories are not archived.

### Reviewer basis

Review basis DELTA_ANCESTOR from 96ccff0c to eb3bc1be, with every prior finding rechecked. Holmes, Moriarty and Watson (finding-aware), the blind pass (given no findings) and the checker each ran in separate fresh contexts. Watson's recall continued his own round 2 context. The blind pass was a single combined Holmes and Moriarty pass.
