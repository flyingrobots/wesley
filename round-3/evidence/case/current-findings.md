## Current findings at `fe7807f0`

Round 3 examined the whole pull request range again (FULL basis, standard tier): Holmes, Watson, Moriarty, a fresh blind code pass, Watson's recall and a fresh decision check with one recheck. The change does what #1120 and #1131 ask: the crate's tests pass from the unpacked archive (12 + 4 + 1 doc test), the gate passes at the head with 17 tests, and it fails on #1131's schema mutant, on the reverted #1120 fix and on a documentation example that reads outside the crate. Round 2's required repairs F-4, F-5 and F-6 are verified at this head; F-5's new test kills the exit-status mutant. All nine hosted checks pass at this head.

Four LOW findings require repair. Each concerns this pull request's own new code or docs and can be fixed inside it.

### Repairs required

| Finding | What is wrong | Repair |
| --- | --- | --- |
| F-9 | `docs/ci.md` L97 says the step fails whenever a test reads a file the archive does not hold. A path that climbs above the workspace root, or an absolute path, can still reach a file outside the archive. Round 2 accepted this case because an earlier sentence was taken to qualify the claim; it does not. | R-5: say the gate catches such reads among the targets plain `cargo test` builds, through paths that stay in the workspace, and name the remaining gap; also "when no test passed" instead of "when no test ran". |
| F-12 | The gate removes its scratch directory only through `TempDir`'s `Drop`, which ignores a removal error. `docs/rust-standard.md` §13: "`Drop` is not relied on for anything that can fail." A failed removal leaves about 0.5 GB in `$TMPDIR` with no message. | R-1: close the directory explicitly and report the error, naming the path; a unit test shown red first. |
| F-13 | The new integration tests depend on `tar` and `cargo` without checking that they are present (`docs/testing-standard.md` rule 8). A missing `tar` gives a false alarm with the cause buried in a transcript; it cannot give a false pass. | R-2: check both tools first and name the missing one; a test with a `PATH` that lacks the tool, shown red first. |
| F-18 | `xtask/src/packaged_tests.rs` turns io and JSON errors into strings where they occur, at five places (L52, L65, L151, L176, L191; `docs/rust-standard.md` §9.4, "Never stringify an error early"). `crate::Error` has no variant that can hold a source. | R-4: one new `crate::Error` variant that carries the source, used at those five places; a unit test, shown red first, that finds the source on the returned error. |

F-15, also required: once any of these repairs lands, the body's commits and test counts become false. R-3 brings them to the repaired head and mentions the merge of `main`.

The investigators who raised F-12 and F-13 proposed follow-ups. The front office ruled them required because `AGENTS.md` binds new code to both standards from its first commit and neither ledger lists these rules as inherited debt. The checker accepted that ruling and asked that it be applied consistently, which added F-18 and reopened F-9. The checker's two rechecks corrected the wording of R-4, R-5 and F-18 and made F-15 required.

### The planted file above the workspace root

The author left this case unclosed. The checker agreed that no unpack depth can close it, and noted that a dep-info check or a sandboxed build might, which is unverified. Leaving the gate as it is and filing nothing is sound for this decision: #1131 covers paths that stay in the workspace, and the body discloses the limit. Only the documentation overclaim (F-9) needs repair.

### Follow-ups, not blocking

F-2 (#1136), F-7, F-8, F-10, F-11 (#1142) are unchanged. F-14 is new: the gate cannot notice a test dropped from the package with `exclude`. F-16 is preflight steps missing from `CONTRIBUTING.md` and `docs/architecture.md`, whose lists were already incomplete. F-17 is informational.

### Checks

- **Passed:** mutants killed at this head: exit status ignored, build directory not set, unpacked at the scratch root, #1131's schema read, #1120 fix reverted, doc example reading outside the crate. Also passed: `cargo xtask preflight`, scratch inside the workspace refused, `CARGO_TERM_COLOR=always`.
- **Survived:** `packaged-tests-drops-crate-depth` survived, as predicted: for this layout it behaves like the real code.
- **Not examined:** Windows, rustup hosts, older Cargo, the two-tree form of F-10, and #1114's tests on a merged tree.
- **Withheld from the evidence branch:** build directories, the mutant runs' source copies (`scratch/`, which are copies of the repository at the head), and one binary archive of round 2's patches, which are already filed under `round-2/`. They stay in the case store.
