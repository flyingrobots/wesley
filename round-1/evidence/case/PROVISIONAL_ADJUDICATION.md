# Provisional adjudication (front office), case wesley-pr1130-r1

Written after Holmes, Moriarty and Watson's first deposition were frozen (digests in `reports/FROZEN_TESTIMONY.sha256`). Provisional: the decision check has not run.

## ID mapping

| Global | Local IDs | Raised by |
| --- | --- | --- |
| F-1 | H-F-1, M-F-1, W-F-1, W-F-3 | Holmes, Moriarty and Watson, each separately |
| F-2 | H-F-2, M-F-2, W-F-2 | Holmes, Moriarty and Watson, each separately |
| F-3 | W-F-4, W-F-5, W-F-6 | Watson |

## What is established about the issue's own criteria

- Acceptance and Outcome of issue #1120: met at the sealed head. Two separate executions in this case (Holmes P1, Moriarty M-A-1) ran `cargo package -p wesley-cli-canon` and `cargo test` in the unpacked archive outside any workspace: exit 0, 12 + 4 tests and 1 documentation example. Both ran the base as a control: exit 101 with four `couldn't read` errors, and the documentation example fails the same way. Both builds gave the same archive SHA-256 at the head.
- Package contents: 18 files, the base's 16 plus the two fixtures; no file lost.
- Workspace: the same 17 tests and 1 documentation example before and after (two executions). The moved schema test and the golden digest test each fail under a targeted mutant (Moriarty M-A-4), so neither is vacuous after the move.
- No other reader of the moved fixtures (source search by two investigators; whole-workspace test run by Holmes).
- `cargo xtask preflight` exits 0 at the head (Holmes P4). `cargo publish --dry-run` exits 0 (Moriarty M-A-6).
- Draft #1114 at `16c26867`: trial merge clean, its four `release_crates` tests pass, the three-crate package command succeeds, acceptance passes on the merged tree (Moriarty M-A-5).
- No copy of the schema or the fixtures exists, so the issue's "fixture drift between copies" failure mode has nothing to act on.

## F-1. The bug fix ships no automated test; the defect returns with every gate green

- Status CONFIRMED. Basis SOURCE and EXECUTED. Severity LOW (if triggered: `cargo test` from the archive fails to compile again; building, publishing and docs.rs are unaffected).
- Facts: the diff adds no test (one test moves unchanged). The pull request body ticks "Bug fix: adds a test that was observed red on the unfixed code" and then says "it adds no automated test" and "Tests added: None". Moriarty's mutant `packaged-test-includes-repository-schema` (one `include_str!` of the repository schema added to `tests/canon_vectors.rs`) passes `cargo test -p wesley-cli-canon --locked` in the workspace (exit 0) and fails only in the hand-run archive test (exit 101, `couldn't read`). No preflight step or workflow builds tests from an archive (source, Holmes H-C-9).
- Contract: `docs/testing-standard.md` rule 12 ("Every bug fix ships with a test observed red on the unfixed code ... \"Too trivial\", \"hard to test\", and \"the patch is obvious\" are not exemptions"; its only conversion is for an irreproducible failure, and this one reproduces on demand) and rule 3 Table 3.1 ("Bug fix: Adds a test, observed red first (rule 12)", "the test diff must match"). AGENTS.md makes the standard binding and says new code complies from its first commit. The case header lists the standards and the template's declarations as acceptance criteria.
- Front-office reading: issue #1120's Test plan and Definition of Done ask only for the acceptance command run in the PR evidence. An issue can set what a change must achieve; it is not the place the repository gives for waiving a rule of the binding standard, and neither the issue nor the pull request claims a waiver. A run recorded in a comment is not held by the suite, which is the state rule 12 names under "Prevents". Issue #1131 defers the gate and lists #1120 as its prerequisite because the gate would fail on the default branch before the fix; that reason does not stop the gate and the fix landing in one pull request.
- Provisional disposition: REQUIRED_REPAIR under clause (a) of the adverse-consequence rule (violation of a recorded contract). The alternative the records allow is ACCEPTED with an explicit basis from the repository owner; a reviewer cannot supply it.
- Also folded in (same mechanism, different audience): a contributor learns the "packaged tests read only in-crate files" convention only from two test-file headers and a manifest comment, and no check fails when it is broken (W-F-3).
- Disclosure: DISCLOSED to the maintainer (PR body, #1131). The ticked box contradicts the sentence under it.

## F-2. The packaged crate keeps the `jsonschema` dev-dependency, which no packaged target uses

- Status CONFIRMED. Basis EXECUTED and SOURCE. Severity LOW. Origin INTRODUCED. Disclosure UNDISCLOSED in the PR body, README and CHANGELOG.
- `cargo test` from the archive resolves and compiles `jsonschema` and the packages reached only through it for a test that is not in the archive. Holmes counted 84 packages with dev edges and 37 with `jsonschema` pruned; Moriarty counted 86 and 38. The two counts differ by two and were not reconciled; both put the surplus at 47 or 48 packages. Tests pass; library consumers are unaffected.
- Provisional disposition: FOLLOW_UP. No contract violated, no wrong action, nothing essential lost.

## F-3. Small reader points

- Status CONFIRMED (SOURCE). Severity INFORMATIONAL. Provisional disposition ACCEPTED: no wrong action identified.
- A packaged comment in `tests/canon_vectors.rs` names `repository_schema.rs`, which is not in the package. The packaging warning is explained in the PR and the commit message but not in the tree. CHANGELOG says "the `qw` digest fixture" for two files. The README links the schema on `main`, not at a fixed revision. The PR body says the runs are "recorded in full" while the comment says `Compiling` lines were removed. The PR body's command has `--locked`; the issue's does not (both forms were executed in this case and pass).

## Provisional decision

CHANGES_REQUIRED, on F-1 alone. Path to READY: a repair for F-1 in this pull request (an automated check that fails on the unfixed code and on the mutant, with the kind-of-change declaration then true), or the owner's explicit recorded acceptance of the departure from rule 12 with #1131 as the follow-up.
