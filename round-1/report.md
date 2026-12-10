## Current findings (round 1, head 96ccff0c)

Seven crates are published in dependency order with `wesley-cli-canon` included, and every release check and workflow reads the one list in `xtask/src/release_crates.rs` or names all seven. Two documentation repairs are required before this can be ready.

### Required repairs

**F-1 (MODERATE, confirmed): the RELEASE.md token guidance is wrong for the next release.** Corroborated by Holmes (H-F-1), Moriarty (M-F-2) and Watson (W-F-1). Line 68 says only the first run publishing `wesley-ir` needs a token that can create a crate, and that later releases need update permission for all seven. `wesley-ir` and `wesley-core` are already on crates.io. `wesley-cli-canon` and `wesley-bin` return 404 there, so the next release must create both. A token that can only update crates would let the job upload `wesley-ir` and then be refused at `wesley-cli-canon`, leaving the release half published. That is bounded, because the doc already says to fix the token and re-run, but the upload is irreversible. The previous release hit the same kind of failure: attempt 1 of run 47142408031 got a 403 "token does not have the required permissions" when `wesley-ir` was new. Proposed repair R-1 (RELEASE.md line 68): say that a crate's first publication creates it, so the token must be allowed to publish new crates; that the next release creates `wesley-cli-canon` and `wesley-bin`; that existing crates need update permission only; and that publication is irreversible and in order, so a refused creation leaves earlier crates published. If the token is limited to crate names, those two names must be included (the checker's note from general knowledge, not verified here).

**F-5 (LOW, confirmed, required by acceptance criterion 2): `docs/README.md` line 17 omits the new crate.** The list of crate READMEs there matches the six previously published crates exactly. Criterion 2 names docs. Proposed repair R-5: add `wesley-cli-canon` (link `../crates/wesley-cli-canon/README.md`) to that list. The README.md statement that 0.4.0-alpha.2 published six crates is a statement about a past release and is correct.

### Follow-ups (do not change the decision)

- F-2 (LOW): the tarball for `wesley-cli-canon` is first built in the publish job, after `wesley-ir` is uploaded, because `VERIFIED_PACKAGE_ARGS` lists only ir and core. It builds today. Adding `-p wesley-cli-canon` would check it before the tag, and RELEASE.md line 39 should then say so.
- F-3 (LOW): the crate's tests and the `lib.rs` doc example `include_str!` files outside the crate, so `cargo test` and the doctest do not compile from the packaged source. Publishing, `cargo package` verification and `cargo doc` succeed. Five other published crates read repository fixtures in their tests too. The crate README names paths that are not in the package.
- F-4 (LOW): `.continuum/release.yml` lists `wesley-cli-canon` before `wesley-ir`. That is a valid order but differs from the other lists. Its verify line has no `--registry crates-io` (pre-existing). Nothing in the repository reads the file.
- F-6 (LOW): the new ordering test compares the list with the hand-written `dependencies` table, not with the Cargo manifests. Two mutants (drop an edge; add an undeclared manifest dependency) survived. The table matches `cargo metadata` today.

### Checked and passed

- All seven crates appear in `PUBLISH_CRATES`, the workflow visibility loop, `.continuum/release.yml`, RELEASE.md and `docs/architecture.md`. Every xtask check iterates `PUBLISH_CRATES`.
- The order matches every real dependency including dev and build dependencies (`cargo metadata`, run by Holmes, Moriarty and the checker).
- `wesley-cli-canon` packages and builds from its tarball; its metadata is valid; the name is free on crates.io (404).
- The PR description's claims reproduce: the membership test fails on the base list with "wesley-cli-canon is published", and the ordering test passes before and after. Both tests assert over data, not file text.
- The 30-minute publish job limit is not at risk (past publish jobs took 6 to 7 minutes).

### Not examined

`cargo xtask preflight`, `release-check` and `release-prep-guard` end to end, `cargo publish --dry-run`, workflow execution, external Continuum tooling, and the token's scopes. Withheld from the evidence branch: Moriarty's and the checker's `cargo metadata` output (machine paths) and the checker's copy of a GitHub Actions log (runner paths). The log's key line is quoted above.

### Reviewer basis

Holmes, Moriarty and Watson ran in separate fresh contexts. The decision check was a fresh context. Watson's recall was the same context as his first deposition. The checker's recheck of the revised edition was a sequential self-check of its own proposed edits.
