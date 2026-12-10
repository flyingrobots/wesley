# HOLMES — case wesley-pr1130-r6 (round 3), initial inquiry

Role: Holmes, initial investigator (fresh context). Plain voice.
Target: flyingrobots/wesley#1130 at fe7807f09dfb15ae34a480688380563884142876 (tree ce45afe276f6f85c514d52784b43435de3146378), range origin/main...head, origin/main = merge base = 4a5d81b4fd49a9199438485771264d830443542e.
Tree: case/tree-holmes (detached at the head, clean: evidence/e1/git-status.txt is empty).

## Reading and execution basis

Read: the packet; RULES.txt; source snapshots (PR body sha256 d07cfaaa…53d9, issues 1120, 1131, 1136, 1142, author comment 7579551381, checks, meta); the prior case (prior-round-2-case.md, sha256 cb8b86b6…dddd); four Moriarty patches from origin/baker-street/pr-1130 round-2/ (extracted with git archive into evidence/prior/). Source: the full PR diff at the head; xtask/src/packaged_tests.rs, xtask/tests/packaged_tests.rs, preflight.rs and main.rs hunks, crate manifest, README, tests, CHANGELOG, docs/ci.md, docs/testing-standard.md rule 9, docs/rust-standard.md rules 3, 9, 13, 19, 25 and ledger.
Not read: other roles' directories, cases r1 to r5, PR review comments beyond the saved author comment.
Already knew: nothing about this target beyond the packet and the prior case.

Toolchain: see evidence/e4/toolchain.txt. Host macOS Darwin 25.6.0, unsandboxed, network available, shared Cargo registry cache. Free disk 212 GiB before building.

Executed in this case (artifacts under holmes/evidence/):

| ID | What | Result |
| --- | --- | --- |
| E1 | `cargo test -p xtask --locked --offline` at the head (e1-xtask-tests.sh) | exit 0; 75 unit (6 packaged_tests), 3 packaged_tests integration (4.07 s), others pass; 82.85 s real |
| M1 | run_mutant.py, `packaged-tests-ignores-cargo-test-exit-status` (patch sha256 2db96ab7…1244, same bytes as round 2), command `cargo test -p xtask --locked --offline --test packaged_tests` | FAILED, exit 101: only `a_documentation_example_that_reads_outside_the_crate_fails_the_run_after_other_tests_passed` fails, with `exit status: Some(0)`, rustdoc `couldn't read src/../../../outside.txt`, and `1 tests passed from the unpacked archive`; the other two pass. Matches expected_red: KILLED |
| M2 | run_mutant.py, `canon-vectors-reads-repository-schema` (sha256 7c96f1fb…cf09), `cargo xtask packaged-tests` | FAULTY PROBE, ARCHIVE: Cargo reused M1's mutant xtask binary from the shared target dir as fresh (`Finished … in 0.18s`, no `Compiling xtask`), so this ran the mutant gate. It failed through the zero-tests refusal (`cargo test passed without running a test`). Establishes nothing about the head's gate |
| M2b | M2 rerun with a fresh CARGO_TARGET_DIR (holmes/target-m2) | FAILED, exit 1; `Compiling xtask` from the fair copy; `couldn't read tests/../../../schemas/wesley-cli-canon-v1.schema.json`; `xtask: cargo test --locked --offline (in the unpacked wesley-cli-canon-0.4.0-alpha.2) failed with exit code 101`. KILLED (#1131 Acceptance 2) |
| E4 | One full `cargo xtask preflight` at the head, fresh target dir holmes/target-e4 (cold build), /usr/bin/time -p (e4-preflight.sh) | exit 0, 337.12 s real (cold; includes compiling the whole workspace from nothing). Steps fmt, clippy -D warnings, test --workspace (incl. the three packaged_tests integration tests), lean-core, `packaged wesley-cli-canon-0.4.0-alpha.2: 17 tests passed from the unpacked archive`, CLI smoke, docs replay and CLI reference check all ran. Tree clean after. Toolchain: cargo/rustc 1.100.1 (Homebrew), node v26.13.1. No per-step timestamps locally |
| E5 | Hosted "Rust product preflight" at the head, read with gh | pass; run 48504181016 headSha fe7807f0; gate step 31.1 s; `17 tests passed from the unpacked archive`; three integration tests pass in debug and release |
| E6 | `cargo package --list`, rename summary, fixture-path grep, #1114 overlap and legacy `git merge-tree` | see e6-package-and-merge-checks.txt |

Probe erratum H-E-1 (M2): the stale reuse is the same Cargo behaviour the PR's Failure modes describe (extracted files carry old modification times, and Cargo hashes workspace members by relative path), here acting on the `cargo xtask` alias across two fair copies sharing one target dir. It is a hazard of my setup, not of the gate. E4 was therefore given a new target dir as well. E1 ran before M1 and is unaffected.

## Claims

| ID | Proposition (scope) | Source | Assessment | Basis | Evidence / reasoning |
| --- | --- | --- | --- | --- | --- |
| H-C-1 | #1120 Acceptance: package then `cargo test` in the unpacked archive passes | issue 1120 | SUPPORTED | EXECUTED, REPORTED | E4 gate step at the head; E5 hosted at the head: 17 tests passed. The gate is that command with `--locked --offline` and a mirrored unpack location |
| H-C-2 | #1131 Acc. 1: gate passes and names the count | issue 1131 | SUPPORTED at the head; on the default branch PLANNED | EXECUTED, REPORTED | E4, E5 |
| H-C-3 | #1131 Acc. 2: the named mutant fails the gate with `couldn't read` | issue 1131 | SUPPORTED | EXECUTED | M2b |
| H-C-4 | #1131 Acc. 3: added time measured and stated against the 10-minute budget | issue 1131, body "Cost" | SUPPORTED | SOURCE, REPORTED, EXECUTED | Body Table 1 states 26.0 s local, 30.4 s hosted, 4 to 5 s integration tests, 233 s preflight, against rule 9. At the head: hosted gate 31.1 s (E5); local preflight 337 s cold (E4, no per-step time) |
| H-C-5 | #1131 Test plan edge "documentation example that includes a file outside the crate" is tested | issue 1131, body | SUPPORTED | EXECUTED | E1 green; M1 red only on that test |
| H-C-6 | Integration-test header: one test runs the command twice, the other two once (fe7807f0) | xtask/tests/packaged_tests.rs#L5-L7 | SUPPORTED | SOURCE | L155 and L158; L173; L189 |
| H-C-7 | Body "Invariant affected": what plain `cargo test` builds, default features, benches and non-default features not covered | body | SUPPORTED | SOURCE, INFERENCE | Rewording matches the gate's `cargo test --locked --offline` (packaged_tests.rs#L85-L90); the crate has no benches, examples or features (E6a list) |
| H-C-8 | The package gains two fixtures and loses none; the fixtures are 100% renames | body | SUPPORTED | EXECUTED, SOURCE | E6a to E6c |
| H-C-9 | The schema test moved unchanged | body | SUPPORTED | SOURCE | Function body identical in the diff |
| H-C-10 | "No library code changes" | body | SUPPORTED | SOURCE | Only the doc-example path in src/lib.rs changed |
| H-C-11 | docs/ci.md: preflight order lists packaged-tests after lean-core-check and before the CLI smoke run | docs/ci.md#L15 | SUPPORTED | SOURCE | preflight.rs#L28-L30 |
| H-C-12 | docs/ci.md and CHANGELOG describe the step (target and build dir set, mirrored unpack, needs tar and cache, Cargo warning) | docs/ci.md#L97, CHANGELOG#L23 | SUPPORTED, with F-9 qualification unchanged | SOURCE, EXECUTED | packaged_tests.rs#L56-L90; warning seen in M2b and E5 |
| H-C-13 | README: both fixtures are in the packaged crate; schema not in the package | crate README#L7, L18 | SUPPORTED | EXECUTED | E6a |
| H-C-14 | #1114 relation: overlap only CHANGELOG.md and the crate Cargo.toml; clean textual merge | body | SUPPORTED (checked at the head, stronger than the body's 7dab12f6 claim); tests on merged tree not run | SOURCE | E6e |
| H-C-15 | Checklist: `cargo xtask preflight` passes | body | SUPPORTED at the head | EXECUTED | E4 exit 0 (337 s cold, under the 10-minute rule 9 budget even cold); hosted job at the head passes (E5) |
| H-C-16 | Test size class declared: large, 60 s per test | xtask/tests/packaged_tests.rs#L5-L7 | SUPPORTED (observed 4.07 s for all three) | EXECUTED | E1 |

## Prior findings F-1 to F-11 at this head

| ID | Round-2 state | At fe7807f0 | Basis |
| --- | --- | --- | --- |
| F-1 | LOW, ACCEPTED (repaired except cost clause) | Repaired, cost clause now met (H-C-4). No active obligation | EXECUTED, SOURCE |
| F-2 | LOW FOLLOW_UP: unused jsonschema dev-dep in package | Unchanged: Cargo.toml still declares `jsonschema`; M2b recompiles it (`Compiling jsonschema v0.64.0`). Disclosed in body; #1136 OPEN. Stays FOLLOW_UP | SOURCE, EXECUTED |
| F-3 | INFORMATIONAL ACCEPTED | Unchanged ("The `qw` digest fixture moved" for two files; README links the schema on main). Stays ACCEPTED | SOURCE |
| F-4 | LOW REQUIRED_REPAIR: cost not stated | REPAIRED: body section "Cost against the preflight budget" with gate time, integration-test time, preflight total, rule 9 budget; passing runs recorded at 7dab12f6 (gate code identical at the head: `git diff 7dab12f6 bcaf2735 -- xtask crates/wesley-cli-canon docs/ci.md` empty) and hosted at the head (E5). Residue: the body's measurements are at 7dab12f6 and 9d739797, not at fe7807f0; the hosted job at the head (31.1 s) agrees | SOURCE, REPORTED |
| F-5 | LOW REQUIRED_REPAIR: no test for doc-example edge; exit-status mutant survived | REPAIRED (Form A): new integration test; green at head (E1, E5); red only under the named mutant with the same patch bytes (M1, KILLED) | EXECUTED |
| F-6 | LOW REQUIRED_REPAIR: invariant over-claims | REPAIRED: body names plain `cargo test`'s targets and excludes benches and non-default features; Failure modes repeats it (H-C-7) | SOURCE |
| F-7 | LOW FOLLOW_UP: interrupted run leaves scratch | Unchanged in code; now disclosed in body Failure modes; #1142 Acceptance 1 tracks. Stays FOLLOW_UP. Not re-executed | SOURCE |
| F-8 | LOW FOLLOW_UP: two refusals lack calibrated tests | Unchanged; disclosed; #1142 Acceptance 2. Stays FOLLOW_UP | SOURCE |
| F-9 | INFORMATIONAL ACCEPTED | docs/ci.md sentence unchanged and still qualified by the preceding sentence. Stays ACCEPTED | SOURCE |
| F-10 | LOW HYPOTHESIS FOLLOW_UP: shared target, fixed `.crate` path | Unchanged: archive still read from `<target>/package/<name>-<ver>.crate` (packaged_tests.rs#L46-L49); #1142 Acceptance 3 tracks. Not re-attempted. Stays HYPOTHESIS, FOLLOW_UP. H-E-1 shows a neighbouring shared-target hazard (stale `cargo xtask` binary), outside the gate itself | SOURCE |
| F-11 | LOW FOLLOW_UP: console behaviour | Unchanged; #1142 Acceptance 4. Stays FOLLOW_UP | SOURCE |

## Findings

### H-F-1 — Scratch cleanup relies on `Drop` (rule 13)

- Related: docs/rust-standard.md §13 ("`Drop` is not relied on for anything that can fail"); repo:xtask/src/packaged_tests.rs#L51-L96@fe7807f09dfb15ae34a480688380563884142876.
- Status: CONFIRMED (the code relies on `tempfile::TempDir`'s `Drop`, which ignores a removal error). Basis: SOURCE.
- Impact: a completed run whose scratch removal fails → the contributor's `$TMPDIR` → about 0.5 GB stays behind silently, as in F-7. The verdict is unaffected.
- Severity: LOW. Prevalence: UNKNOWN (removal failures are rare; not provoked). Origin: INTRODUCED (precedent exists in xtask/src/bench_ir.rs#L158). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED as a rule-13 departure; the leftover-scratch effect for interruption is disclosed.
- Disposition: FOLLOW_UP (no wrong verdict or action; same remedy family as F-7 / #1142 Acceptance 1, which could call `TempDir::close()` and report its error).
- Decision relevance: none for this scoped decision.

No other new finding. Zero further findings is the result, not an omission.

## Coverage limits

- One macOS host, one cargo; Linux only via the hosted log (E5). Windows and rustup hosts not tested.
- F-7, F-8, F-10 and F-11 were not re-executed; their code is unchanged since 9d739797 (`git diff --stat 9d739797 HEAD -- xtask/src` empty).
- `cargo package --allow-dirty` with untracked files in the crate not attempted (late CI failure at worst).
- #1114's tests on a merged tree not run; legacy merge-tree only.
- legacy-preflight not run (no Node package or lockfile change in the range).
- rust-standard compliance checked through preflight's clippy and rust-file-limits steps and by reading, not rule by rule.

## Cleanup

`cargo package --list` (E6a) ran without CARGO_TARGET_DIR and created an empty `tree-holmes/target` (CACHEDIR.TAG only); removed with `cargo clean --manifest-path …/tree-holmes/Cargo.toml` (2 files, 542 B). Build output remains in holmes/target, holmes/target-m2, holmes/target-e4 and the run_mutant output directories (not for filing).

## Next checks (optional)

None required for the decision. F-10's two-tree form remains the one untried experiment (#1142).
