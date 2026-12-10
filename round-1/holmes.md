# Holmes testimony: wesley-pr1130-r1

Role: Holmes (verification), initial inquiry, round 1, focused tier. Fresh agent context. This is testimony only: it gives no case decision and no repair menu.

Paths are relative to the case directory (`$CASE`) or to the repository root. `HEAD` means the sealed head `368222116b7b24a063089b1fa5df9f7753a4cd73`; `BASE` means `713a6cd0eee2cf7679d3d77de7baad80008f1822`.

## 1. Reading and execution basis

### Read

- The role packet (`packets/holmes.md`) and the binding rules (`packets/binding-rules.md`), in full.
- At `HEAD`, in `tree-holmes`: `AGENTS.md`, `docs/rust-standard.md`, `docs/testing-standard.md` and `.github/pull_request_template.md` in full; every file under `crates/wesley-cli-canon/` that the diff touches; the readers of `schemas/` and `test/fixtures/` in `crates/wesley-core/tests/`; `xtask/src/package_archives.rs`, `package_readme.rs`, `preflight.rs`, `release_crates.rs`, and the command dispatch and `run_command` in `xtask/src/main.rs`; `.prettierignore`, `.gitattributes`, `.cargo/config.toml`; the `cargo xtask` calls in `.github/workflows/`.
- At `BASE`, in `tree-base` (read only): the same crate and every tracked reference to `cli-canon/` and `qw.canon`.
- `evidence/source/`: the pull request body, metadata, diff, issue #1120, issue #1131 and the author's evidence comment. All seven digests in `evidence/source/SHA256SUMS` verified (`shasum -a 256 -c`, run from `$CASE`).
- Draft PR #1114 at `16c26867a032aa818b51ebda9988d26258ad2c03` (`origin/release-set/1112-wesley-cli-canon`), read only: its diff to `crates/wesley-cli-canon/Cargo.toml`, `xtask/src/release_crates.rs`, `xtask/src/release_crates/tests.rs`, `CHANGELOG.md`, and the two release configuration files.

### Executed in this case

Toolchain that actually ran: `rustc 1.100.1 (20ddd0171 2026-11-25) (Homebrew)`, `cargo 1.100.1 (3acc79c0c 2026-11-05) (Homebrew)`, macOS Darwin 25.6.0. `rust-toolchain.toml` at `HEAD` pins channel `1.100.1`, the same version. No sandbox. Network was available, but no transcript contains a `Downloaded` or `Downloading` line: every dependency came from the shared local registry cache. No CPU, memory or time limits were set. Nothing was cleaned up; build output and unpacked archives remain in `scratch/holmes/`.

I created one extra detached worktree, `tree-holmes-base`, at `BASE`, so that nothing was built in the shared `tree-base`. Each run ended with `git status --porcelain` printing nothing for the worktree it used.

| ID | Script and arguments (run from `$CASE` through `evidence/holmes/scripts/run.sh`) | Transcript (`evidence/holmes/transcripts/`) | Exit |
| --- | --- | --- | --- |
| P1 | `acceptance.sh head tree-holmes 3682221…` | `acceptance-head.txt` | probe 0; `cargo package` 0; `cargo test` 0; `cargo test --doc` 0 |
| P2 | `acceptance.sh base tree-holmes-base 713a6cd…` | `acceptance-base.txt` | probe 0; `cargo package` 0; `cargo test` 101; `cargo test --doc` 101 |
| P3 | `workspace-tests.sh` | `workspace-tests.txt` | probe 0; `cargo test -p wesley-cli-canon --locked` 0 at `BASE` and 0 at `HEAD` |
| P4 | `preflight.sh` | `preflight-head.txt` | probe 0; `cargo xtask preflight` 0, 76 s |
| P5 | `git merge-tree --write-tree --name-only 3682221… 16c2686…` in `tree-holmes` | `merge-tree-1114.txt` | 0, tree `a11e5c885c24e8bcbe4b1034969b8d1196ea478d`, no conflict lines |
| P6 | `cargo tree --offline --locked --prefix none` with `-e normal`, `-e normal,dev`, and `-e normal,dev --prune jsonschema`, in the unpacked `HEAD` archive | `packaged-dev-deps.txt` | 0 for all three |

_Table 1. Probes executed. P1 and P2 run the issue's acceptance command as the issue writes it (`cargo package -p wesley-cli-canon`, no flags), unpack the archive into an empty scratch directory with no `Cargo.toml` in any parent, and run `cargo test` and `cargo test --doc` there. The oracle is Cargo's exit status and its test result lines._

`run.sh` rewrites the case directory to `$CASE` and the home directory to `~` in every saved transcript. That is the only redaction. `preflight-head.txt` also drops `Compiling` and `Downloading` lines. P5 wrote unreferenced tree and blob objects to the shared Git object store; it changed no ref, index or working file.

Evidence digests (SHA-256, byte size):

| File under `evidence/holmes/` | SHA-256 | Bytes |
| --- | --- | --- |
| `scripts/acceptance.sh` | `a8a3afad512625edde8dc6c650e083908690316392e235bf586142e1a79c3108` | 3139 |
| `scripts/preflight.sh` | `b11c37920a477eb0607aa39834cc857c7bd4c8e7a621cddebcd39a4abbdee86a` | 1118 |
| `scripts/run.sh` | `7646837057f686eb487f8487dcb740433387cc514e32876e4d19d1d3932aabe2` | 1101 |
| `scripts/workspace-tests.sh` | `392a87fd6a0812ab8861f6135c2f9c5bbdbac1f204367118e07371ee04a1c92b` | 3568 |
| `transcripts/acceptance-base.txt` | `2bc50b26f59a0fec216371124e2fd106207c8516bd2938c0e9a084d8fb6a5577` | 6273 |
| `transcripts/acceptance-head.txt` | `0d42949dd51527877a6f596bc643bd9e391eecad21e69b00774650d8b05bc124` | 9088 |
| `transcripts/merge-tree-1114.txt` | `849d7e4b742da867ed3b92a40587a84e82b8a5c7794a70e5c96c105639f852e1` | 319 |
| `transcripts/packaged-dev-deps.txt` | `ced9fce78b8dc6e0d702eba033510c4124faa53a5630a9011d337828663791fd` | 1486 |
| `transcripts/preflight-head.txt` | `546125c73bc3f5b3aa53db34df11ac19bb89c35224908518b36be91ae8c51877` | 142259 |
| `transcripts/workspace-tests.txt` | `68b2a398e4f94361e79d3e3480a58362f2c1d56c6b2f6928e7966a8dc34b7cde` | 6400 |

_Table 2. Evidence files written by this role._

Archives built (kept in `scratch/holmes/`, not in evidence): `HEAD` archive SHA-256 `ecf95075c289b3a70a2691cff0b7f6474d51b7c4278048d6c074d1cdd1cc2c90`, 25752 bytes; `BASE` archive SHA-256 `962a9d9d1fdba436e219d1e7b0dfe99e88d4e616d6795762890c7250c2e4b7ee`, 25265 bytes.

### Not inspected, and prior knowledge

I did not read the author's worktree, the author's notes directory, the trial directory, or any other investigator's directory. I had no knowledge of this change before the packet. The author's evidence comment and the CI results in `pr-1130-meta.json` are REPORTED sources; I did not rerun CI and did not fetch the live pull request after the snapshot (retrieved `2026-12-10T05:48:41Z`). The snapshot records the pull request as a draft (`isDraft: true`).

## 2. Claims

Citations of repository bytes use `repo:path#Lstart-Lend@commit`.

### H-C-1. At `HEAD` the issue's acceptance command passes

- **Proposition:** `cargo package -p wesley-cli-canon` at `HEAD`, then `cargo test` in the unpacked archive outside any workspace, exits 0 and runs 12 + 4 integration tests and 1 documentation example, all passing.
- **Source:** PR body "Tests added"; author's evidence comment, Listing 3; issue #1120 Acceptance.
- **Assessment:** SUPPORTED.
- **Basis:** EXECUTED (P1). The author's run is REPORTED and agrees.
- **Evidence:** `transcripts/acceptance-head.txt`: `Packaged 18 files, 108.5KiB (25.1KiB compressed)`; `running 12 tests … 12 passed`; `running 4 tests … 4 passed`; `Doc-tests … 1 passed`; `exit=0`; `Cargo.lock unchanged`.
- **Reasoning:** The run happened in this case on the sealed head, in a directory with no enclosing `Cargo.toml`. The packaged `Cargo.lock` was not rewritten by the test run. The author's listing reports the same file count, the same package sizes and the same test names.
- **Limits:** One host, one toolchain (1.100.1), debug profile, one unpack location, dependencies already in the local registry cache. I ran the command without `--locked`, as the issue writes it; the author ran it with `--locked`. Not run: Linux, Windows, the declared minimum Rust version, `--release`, `cargo publish --dry-run`.

### H-C-2. At the unfixed revision the acceptance command fails for the stated reason

- **Proposition:** At the tree of `BASE` (which is also the tree of `f52c9b4d`), the archive has 16 files and no fixture; `cargo test` in the unpacked archive stops at four `couldn't read` compile errors; `cargo test --doc` fails on the documentation example with a fifth `couldn't read` error.
- **Source:** PR body "Tests added"; author's evidence comment, Listings 1 and 2.
- **Assessment:** SUPPORTED.
- **Basis:** EXECUTED (P2), plus SOURCE for the tree identity.
- **Evidence:** `transcripts/acceptance-base.txt`: `Packaged 16 files`; three errors in `tests/canon_vectors.rs` (lines 15, 16, 17) and one in `tests/canon_validation.rs` (line 9); `exit=101`; documentation example `FAILED` with `couldn't read src/../../../test/fixtures/cli-canon/qw.canon.json`; `exit=101`. `git rev-parse` gives tree `6df66e184834b22e6f4e5645087f5abb7e3c2621` for both `f52c9b4d^{tree}` and `713a6cd0^{tree}`.
- **Reasoning:** The failure is the defect itself (a packaged target that cannot compile because an included file is absent), not a setup failure: `cargo package` succeeded, the archive unpacked, and the error text names the missing files. I ran at `BASE`, not at `f52c9b4d`; the two commits have the same tree, so the result transfers.
- **Limits:** Same as H-C-1.

### H-C-3. What the package contains

- **Proposition:** The `HEAD` archive has the 16 files of the `BASE` archive plus `tests/fixtures/qw.canon.json` and `tests/fixtures/qw.canon.sha256`; it does not contain `tests/repository_schema.rs` or the JSON Schema; its manifest declares exactly two test targets.
- **Source:** PR body "Approach" and "Format and API compatibility" ("The package gains two fixture files and loses no file it had"); README; `CHANGELOG.md`.
- **Assessment:** SUPPORTED.
- **Basis:** EXECUTED (P1, P2).
- **Evidence:** Sorted file lists in both acceptance transcripts. A comparison of the two lists (run once, not saved as a separate transcript) showed no file present only at `BASE` and exactly the two fixtures present only at `HEAD`. The packaged `Cargo.toml` at `HEAD` has `autotests = false` and `[[test]]` entries for `canon_validation` and `canon_vectors` only (`acceptance-head.txt`, "packaged Cargo.toml: target sections"). The two fixtures in the archive have the same Git blob IDs as in the tree (`workspace-tests.txt`, last section).
- **Reasoning:** Cargo rewrote the manifest to name only included targets, so the excluded file is not a dangling target.
- **Limits:** Cargo 1.100.1 produced this archive. An archive built by a different Cargo version was not examined.

### H-C-4. The workspace still runs the same tests

- **Proposition:** `cargo test -p wesley-cli-canon` in the workspace runs the same 17 tests and 1 documentation example at `BASE` and at `HEAD` (12 + 5 at `BASE`; 12 + 4 + 1 at `HEAD`), all passing.
- **Source:** PR body "Tests added"; commit message of `36822211`.
- **Assessment:** SUPPORTED.
- **Basis:** EXECUTED (P3).
- **Evidence:** `transcripts/workspace-tests.txt`: 18 test lines at each revision, `identical test names` from a diff of the sorted names, exit 0 twice. At `HEAD` the moved test runs from `tests/repository_schema.rs`. P4 shows the same four test binaries of this crate running inside `cargo test --workspace`.
- **Reasoning:** Names and counts match and every test passed at both revisions.
- **Limits:** Identity of names and of the moved function's text; I did not compare compiled behaviour beyond pass or fail.

### H-C-5. The move changes no content and breaks no other reader

- **Proposition:** (a) The two fixtures moved byte for byte. (b) The moved test function is unchanged. (c) No other tracked file read the two moved fixtures. (d) `test/fixtures/cli-canon/qw.graphql` stays, and `wesley-bin` reads it. (e) The JSON Schema file is unchanged.
- **Source:** PR body "Approach"; commit message.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE and EXECUTED (P3, P4).
- **Evidence:** (a) Blob `ed84fdcca1643e93d71f758b434bb0e50e210581` for `qw.canon.json` and `6c64a6e2f896ec14e65352151a89fd25c172912d` for `qw.canon.sha256` at both paths (`workspace-tests.txt`). (b) The 15-line function extracted from `BASE:crates/wesley-cli-canon/tests/canon_vectors.rs` and from `HEAD:crates/wesley-cli-canon/tests/repository_schema.rs` compares byte-identical (`workspace-tests.txt`). (c) `git grep` at `BASE` for `cli-canon/` and `qw\.canon` outside `CHANGELOG.md` finds only files in `crates/wesley-cli-canon/` and the two `qw.graphql` lines below. The directory sweeps in `wesley-core` read `schemas/*.schema.json`, `test/fixtures/ir-parity/` and `*.graphql` files only (`repo:crates/wesley-core/tests/generated_json_artifacts.rs#L44-L56@HEAD`, `repo:crates/wesley-core/tests/ir_json_contract.rs#L52-L70@HEAD`). (d) `repo:crates/wesley-bin/tests/cli/cli_canon.rs#L51-L51@HEAD` and `#L247-L247`. (e) Schema blob `73b3e4d5c9291fbb4ae555f91f8020240ccc7f77` at both revisions. P4 ran the whole workspace suite at `HEAD` with 78 `test result: ok` lines and no `FAILED` line.
- **Reasoning:** Identical blob IDs establish byte identity. The search covers tracked text; the workspace suite passing is a second, independent check that no reader was left behind.
- **Limits:** Readers outside this repository (another repository that fetches the old raw path) were not examined and cannot be from here. Node and bats suites were not run; the search found no reference in them.

### H-C-6. The stated invariant holds at `HEAD`

- **Proposition:** Every file that a packaged target of `wesley-cli-canon` reads at compile time is inside the package.
- **Source:** PR body "Invariant affected".
- **Assessment:** SUPPORTED, for the tree at `HEAD` only.
- **Basis:** SOURCE and EXECUTED (P1).
- **Evidence:** `git grep` for `include_str!`, `include_bytes!`, `CARGO_MANIFEST_DIR` and `../../` in the crate finds five in-crate paths (`repo:crates/wesley-cli-canon/src/lib.rs#L11-L11@HEAD`, `repo:crates/wesley-cli-canon/tests/canon_validation.rs#L9-L9@HEAD`, `repo:crates/wesley-cli-canon/tests/canon_vectors.rs#L17-L18@HEAD`, `repo:crates/wesley-cli-canon/tests/repository_schema.rs#L14-L14@HEAD`) and one path that leaves the crate, in the excluded file (`repo:crates/wesley-cli-canon/tests/repository_schema.rs#L15-L15@HEAD`, excluded by `repo:crates/wesley-cli-canon/Cargo.toml#L9-L10@HEAD`). A search for `std::fs`, `fs::`, `File::`, `env!` and `std::env` in the crate finds nothing, so no packaged target reads a file at run time either. The crate has no `build.rs`, `benches/` or `examples/`.
- **Reasoning:** Source inspection lists every compile-time include; execution confirms that all packaged targets compile from the archive.
- **Limits:** Nothing enforces the invariant after this change. See H-C-9 and H-F-1.

### H-C-7. The schema is not duplicated, and the reasons given for leaving it in `schemas/` match the repository

- **Proposition:** (a) There is one copy of `wesley-cli-canon-v1.schema.json`. (b) `docs/rust-standard.md` rule 14.2 names `schemas/` as the definition. (c) A sweep in `crates/wesley-core/tests/generated_json_artifacts.rs` reads that directory. (d) Testing standard rule 4 says a test stranded after an early return proves nothing.
- **Source:** PR body "Alternatives rejected".
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** (a) `git ls-files` at `HEAD` lists the schema only under `schemas/`; the crate directory has no schema file. (b) `repo:docs/rust-standard.md#L211-L211@HEAD`. (c) `repo:crates/wesley-core/tests/generated_json_artifacts.rs#L44-L56@HEAD`. (d) `repo:docs/testing-standard.md#L124-L124@HEAD`.
- **Reasoning:** Each cited statement is in the cited file. With one copy, the issue's "fixture drift between copies" failure mode has no second copy to act on; the two `qw` fixtures also exist once.
- **Limits:** I checked that the cited rules say what the PR says. Whether the rejected alternatives were the right ones to reject is a judgment I do not give.

### H-C-8. Cargo warns on every package of this crate, and the release tooling reads only the exit status

- **Proposition:** (a) `cargo package` prints ``warning: ignoring test `repository_schema` as `tests/repository_schema.rs` is not included in the published package`` and exits 0. (b) `cargo xtask` release commands decide on Cargo's exit status, not on its warnings.
- **Source:** PR body "Failure modes"; author's evidence comment.
- **Assessment:** SUPPORTED.
- **Basis:** (a) EXECUTED (P1). (b) SOURCE.
- **Evidence:** (a) `acceptance-head.txt`, the `cargo package` section, `exit=0`. (b) `repo:xtask/src/main.rs#L144-L165@HEAD` (`run_command` uses `.status()` and checks `success()`); `repo:xtask/src/package_archives.rs#L33-L61@HEAD` (`cargo package --list` is captured, the status is checked, only standard output is parsed); `repo:xtask/src/publish.rs#L154-L164@HEAD` (publish steps go through `run_command`). `.cargo/config.toml` at `HEAD` holds only two aliases.
- **Reasoning:** No code path reads Cargo's standard error or turns a Cargo warning into a failure.
- **Limits:** At `HEAD` the crate is not in `PUBLISH_CRATES` or `VERIFIED_PACKAGE_ARGS` (`repo:xtask/src/release_crates.rs#L3-L50@HEAD`), so the release tooling does not package it at all until #1114 lands. I did not execute any release command.

### H-C-9. Nothing in CI or preflight builds tests from a packaged crate

- **Proposition:** No workflow and no `cargo xtask` command unpacks an archive and runs `cargo test` in it, so a later `include_str!` that leaves the crate directory would pass every existing gate.
- **Source:** PR body "Failure modes"; author's evidence comment "What is not covered"; issue #1131 Background.
- **Assessment:** SUPPORTED.
- **Basis:** SOURCE.
- **Evidence:** `git grep` for `cargo package`, `cargo publish`, `unpack` and `.crate` in `.github/`, `docs/ci.md` and `xtask/src/main.rs` finds no unpack-and-test step. `repo:xtask/src/preflight.rs#L8-L31@HEAD` lists what preflight runs; it packages nothing. `run_release_artifact_check` runs `cargo package`, whose verification builds the library only (`repo:xtask/src/package_archives.rs#L7-L14@HEAD`).
- **Reasoning:** The only run that exercises the fixed property is the manual acceptance command.
- **Limits:** Search of tracked files at `HEAD`. Branch protection settings and workflows outside the repository were not examined.

### H-C-10. The README statements are true of the package

- **Proposition:** (a) The input fixture is `tests/fixtures/qw.canon.json` with its digest in `tests/fixtures/qw.canon.sha256`, and both are in the packaged crate. (b) The JSON Schema is `schemas/wesley-cli-canon-v1.schema.json` in the repository and is not part of the packaged crate.
- **Source:** `repo:crates/wesley-cli-canon/README.md#L7-L7@HEAD` and `#L18-L18`.
- **Assessment:** SUPPORTED.
- **Basis:** EXECUTED (P1) and SOURCE.
- **Evidence:** File list in `acceptance-head.txt`; the schema is tracked at `schemas/wesley-cli-canon-v1.schema.json` at `BASE` and `HEAD`.
- **Reasoning:** The archive list contains both fixtures and no schema. The README's only Markdown link is an `https://` link, which `package_readme::check` skips (`repo:xtask/src/package_readme.rs#L32-L48@HEAD`), so the published-README link check will not fail on it when #1114 adds this crate to the published set.
- **Limits:** I did not fetch the linked URL. It points at `blob/main/…`, a moving target; the file exists at that path at `BASE`, which is on `main`.

### H-C-11. `CHANGELOG.md` has an Unreleased entry under Fixed

- **Assessment:** SUPPORTED. **Basis:** SOURCE.
- **Evidence:** `repo:CHANGELOG.md#L73-L73@HEAD`, under `### Fixed` at `#L68-L68`, inside `## [Unreleased]` at `#L7-L7`.
- **Reasoning and limits:** The entry states the fixture move and the excluded test file, both verified in H-C-3 and H-C-5. It says "the `qw` digest fixture"; two files moved. I do not treat that wording as material.

### H-C-12. `cargo xtask preflight` passes at `HEAD`; `legacy-preflight` is not required

- **Proposition:** (a) `cargo xtask preflight` exits 0 at `HEAD`. (b) The diff changes no Node package and no lockfile, so the checklist's `legacy-preflight` condition does not apply. (c) No file over a limit grew and no ledger count rose.
- **Source:** PR body "Checklist"; author's evidence comment (last paragraph).
- **Assessment:** SUPPORTED.
- **Basis:** (a) EXECUTED (P4) locally; REPORTED for CI. (b), (c) SOURCE and EXECUTED.
- **Evidence:** `preflight-head.txt`: `xtask: checked 181 Rust source files` (the file-limit gate), Clippy over the workspace including `wesley-cli-canon`, the documentation checks, `cargo test --workspace` with 78 `test result: ok` lines and none `FAILED`, the lean-core checks, the documentation replay, `exit=0`, `elapsed_seconds=76`. `pr-1130-meta.json` reports nine check runs, all `SUCCESS`, including `Rust product preflight` and `Repository hygiene preflight`. The nine changed paths include no lockfile and no file under a Node package. The three test files of the crate have 284, 170 and 31 lines.
- **Reasoning:** The local run and the reported CI run agree. The new file is far below every limit in rule 6.1.
- **Limits:** I did not run `legacy-preflight`, Prettier or markdownlint; for those I have only the reported `Repository hygiene preflight` success. The 76 s figure is a warm-cache run on this host and says nothing about the 10 minute budget on a cold machine.

### H-C-13. Relation to draft PR #1114

- **Proposition:** (a) #1114's head `16c26867` and `HEAD` merge without conflict. (b) #1114's four `release_crates` tests pass on the merged tree. (c) `cargo package -p wesley-ir -p wesley-cli-canon -p wesley-core --allow-dirty` succeeds on the merged tree.
- **Source:** PR body "Relation to #1114".
- **Assessment:** (a) SUPPORTED. (b) and (c) UNRESOLVED in this case.
- **Basis:** (a) EXECUTED (P5). (b), (c) REPORTED only, with a supporting INFERENCE.
- **Evidence:** `merge-tree-1114.txt`: exit 0, one tree ID, no conflict section. In the merged tree, `crates/wesley-cli-canon/Cargo.toml` carries both the `exclude` line from this change and the `documentation` line from #1114.
- **Reasoning:** A three-way merge that is clean in one direction is clean in the other. For (b) and (c): #1114's four tests read `PUBLISH_CRATES`, `VERIFIED_PACKAGE_ARGS` and each manifest's dependency tables; this change touches none of those, and P1 shows the crate packages and verifies on its own. That makes the author's report plausible; it is not a run.
- **Limits:** I did not build or test the merged tree, because that needs a merge commit and I was not to commit. #1114 is a draft and may change.

### H-C-14. The pull request's declared kind of change

- **Proposition:** The pull request ticks "Bug fix: adds a test that was observed red on the unfixed code".
- **Source:** PR body "Kind of change".
- **Assessment:** REFUTED as ticked. The body's next sentence says so itself: "This is a bug fix, but it adds no automated test."
- **Basis:** SOURCE.
- **Evidence:** `evidence/source/pr-1130-body.md` ("Kind of change" and "Tests added: None"); the diff adds no test function: the one `#[test]` in the new file is the function moved unchanged from `canon_vectors.rs` (H-C-5 b).
- **Reasoning:** The change is a bug fix and no existing expectation is edited, so no other box fits better. The half of the box that says a test was added is not true of this diff. The consequence is recorded as H-F-1.
- **Limits:** None beyond the diff.

### H-C-15. No library code or public interface changes

- **Assessment:** SUPPORTED. **Basis:** SOURCE.
- **Evidence:** `git diff --stat BASE HEAD` shows one changed line under `src/`: the `include_str!` path inside the crate-level documentation example (`repo:crates/wesley-cli-canon/src/lib.rs#L11-L11@HEAD`).
- **Reasoning and limits:** A documentation comment changed; no item, signature or behaviour did. The rendered example on docs.rs will show the new path.

### H-C-16. Issue #1120 Definition of Done: the acceptance command run is in the pull request evidence

- **Assessment:** SUPPORTED for "the run is in the PR evidence"; the "merged" half is PLANNED (the pull request is an open draft in the snapshot).
- **Basis:** REPORTED (the comment), corroborated by EXECUTED (P1, P2).
- **Evidence:** `evidence/source/pr-1130-author-evidence-comment.md`, Listings 1 to 3. My runs reproduce its file counts (16 and 18), package sizes (`104.3KiB (24.7KiB compressed)` and `108.5KiB (25.1KiB compressed)`), error locations and test counts.
- **Reasoning:** The comment's content matches what the same command does on the same trees here. That supports its accuracy; it does not prove when or where the author ran it.
- **Limits:** The comment is the author's account.

## 3. Findings and material omissions

### H-F-1. A declared bug fix ships with no automated test, against testing standard rules 3 and 12

- **Related claims and contracts:** H-C-9, H-C-14. `repo:docs/testing-standard.md#L100-L107@HEAD` (rule 3: a bug fix "adds a test, observed red first"); `#L198-L202` (rule 12: "Every bug fix ships with a test observed red on the unfixed code … 'Too trivial', 'hard to test', and 'the patch is obvious' are not exemptions"); `repo:.github/pull_request_template.md#L11-L16@HEAD` ("Exactly one. The test diff must match it"); `repo:AGENTS.md` "Working" ("Write the test first and watch it fail"). The case header lists the standards and the template's declarations among the acceptance criteria.
- **Status:** CONFIRMED.
- **Basis:** SOURCE (diff, PR body, standards). EXECUTED for the supporting fact that the manual red and green runs are real (P1, P2).
- **Evidence:** PR body: "Tests added: None"; issue #1131 Background: "No automated check repeats that run." H-C-9 shows no gate covers the property.
- **Impact:** A later change adds an `include_str!` path that leaves the crate directory, or drops the `exclude` line → preflight and CI stay green, because the workspace build can read the file → the next published archive has tests that do not compile, and a downstream packager's `cargo test` fails as it did before this change. Separately, the pull request's ticked box tells a maintainer that a red-first test exists, which the diff does not contain.
- **Severity:** LOW. If triggered, the consequence is the original defect returning: `cargo test` from the archive fails; building, publishing and docs.rs are not affected (issue #1120 "Safe intermediate state"). Likelihood is a separate question, recorded under prevalence.
- **Prevalence:** UNKNOWN. No evidence on how often such paths are added. The five other crates the issue leaves out of scope read repository fixtures from tests, which shows the pattern is common in this workspace.
- **Origin:** PRE_EXISTING for the missing gate; INTRODUCED for the declaration that does not match the diff.
- **Intentionality:** YES. The PR body states the choice and files #1131 for the gate.
- **Disclosure:** DISCLOSED to the maintainer (PR body "Kind of change", "Failure modes", "Tests added"; issue #1131). UNDISCLOSED to a contributor reading only the crate: the comments in `Cargo.toml` and in the test files explain the layout but do not say that nothing checks it.
- **Disposition:** REQUIRED_REPAIR under the adverse-consequence rule, clause (a): a recorded acceptance criterion (the binding testing standard, rule 12, which names no exemption that fits a reproducible failure) is not met. The alternative the records allow is ACCEPTED with an explicit basis, and that acceptance has to come from the repository owner, not from a reviewer. Two facts bear on that choice and I record them without weighing them: issue #1120's own test plan names "the acceptance command" as the golden and its Definition of Done asks only for that command "run in the PR evidence"; and #1131 is filed, blocked by #1120, with a mutant-based acceptance test for the gate.
- **Decision relevance:** Bears on the acceptance criterion "Repository binding rules … and the pull request template's own declarations". It does not bear on the issue's Acceptance, Outcome or Test plan lines, which H-C-1 to H-C-6 support.
- **Next check:** Whether the owner accepts the manual run plus #1131 as satisfying rule 12 for this change, or requires the gate (or the corrected declaration) in this pull request.

### H-F-2. The packaged crate keeps a dev-dependency that no packaged target uses

- **Related claims and contracts:** H-C-3. Audience: downstream consumer or packager who tests the crate from its archive. No recorded contract is violated.
- **Status:** CONFIRMED.
- **Basis:** EXECUTED (P6) and SOURCE.
- **Evidence:** `jsonschema` is used only in `tests/repository_schema.rs` (`repo:crates/wesley-cli-canon/tests/repository_schema.rs#L20-L20@HEAD`), which the package excludes, but `[dev-dependencies.jsonschema]` remains in the packaged manifest (`acceptance-head.txt`, manifest sections). `packaged-dev-deps.txt`: `grep -rn jsonschema src tests` in the unpacked archive finds nothing; the archive's dependency graph has 84 packages with dev edges (the crate itself included), 37 with `jsonschema` pruned, and 26 with normal edges only. 47 packages are reached only through `jsonschema`.
- **Impact:** A packager runs `cargo test` from the archive → Cargo resolves, fetches and compiles 47 packages that no packaged target uses → a longer build, and for an offline or distribution build, 47 crates to supply for no test. The tests still pass (P1).
- **Severity:** LOW. A bounded cost in time and dependency supply; no failure.
- **Prevalence:** Every `cargo test` from the archive.
- **Origin:** INTRODUCED. At `BASE` a packaged test target used `jsonschema` (that target did not compile from the archive, for the reason this change fixes).
- **Intentionality:** UNKNOWN. The PR body does not mention it.
- **Disclosure:** UNDISCLOSED to the maintainer and to packagers. Issue #1131 mentions that the unpacked build "compiles `jsonschema` and `proptest` again", which is about build time of the future gate, not about the dependency being unused.
- **Disposition:** FOLLOW_UP. It fails the adverse-consequence rule for a required repair: no contract is violated, no audience is led to a wrong action, and nothing essential is lost.
- **Decision relevance:** Does not prevent the scoped decision. It qualifies the PR body's statement that the change has no compatibility effect only in the sense of build cost.
- **Next check:** None needed for this decision.

### Material omissions

None beyond H-F-1. The PR body covers every field that `docs/rust-standard.md` rule 22 lists (`repo:docs/rust-standard.md#L278-L291@HEAD`), names its issue with `Closes`, and files its follow-on work as #1131.

## 4. Coverage limits

- **Platforms and toolchains.** Everything ran on one macOS host with Rust 1.100.1. Linux, Windows and the declared minimum Rust version are covered only by the REPORTED CI results, and CI does not build tests from the archive on any platform.
- **Profiles and flags.** Debug profile only. `--release`, `--all-features` and `--offline` in the unpacked archive were not run. `cargo publish --dry-run` was not run; `cargo package` performs the same verification build.
- **Merged tree with #1114.** Only the merge itself was executed. The tests and the three-crate `cargo package` on the merged tree remain REPORTED (H-C-13).
- **Non-Rust gates.** `legacy-preflight`, Prettier and markdownlint were not run here.
- **External readers.** Consumers outside this repository of the old fixture path `test/fixtures/cli-canon/qw.canon.*` cannot be found from here.
- **Isolation.** No sandbox, shared registry cache and shared Git object store with the other investigators. This does not affect the validity of the results: the probes read sealed commits in clean detached worktrees and wrote only to `scratch/holmes/` and `evidence/holmes/`.
- **Live state.** The pull request, its checks and the issues were read from the snapshot of `2026-12-10T05:48:41Z`, not live. The snapshot shows the pull request as a draft.
- **Out of scope by the header.** The five other crates whose tests read repository fixtures; library behaviour of `wesley-cli-canon`; any real publication.
- **Not examined.** Whether the comments and README are enough for a contributor to keep new tests buildable from the archive (a comprehension question, outside this role's method).

## 5. Next checks

1. The owner's position on H-F-1: accept the manual acceptance run with #1131 as the follow-on, or require the gate or a corrected kind-of-change declaration in this pull request.
2. If the order of merging with #1114 matters to the decision: build the merged tree in a throwaway worktree and run `cargo test -p xtask release_crates` and #1114's three-crate `cargo package` command there (H-C-13 b and c).
3. Optional, for the packager audience: the acceptance command on Linux at the minimum supported Rust version.
