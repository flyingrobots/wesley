# Decision check, case wesley-pr1130-r4 (round 2)

Plain voice. Checked edition `2bacab16c83dc66967af55635ecdb3444c7c91b819e60fe3bb2e62bd42736da9` (`papers/CASE_FILE.md`), head `9d739797cc3ad0f8ab603abc8055494f3a407575`.

## Basis

- Reviewer basis: FRESH_AGENT. New context. I did not author the target or the case, and had no prior exposure to this series before this check.
- Read: the checker packet; `papers/CASE_FILE.md`; `front/PROVISIONAL_ADJUDICATION.md`; `holmes/HOLMES.md`, `moriarty/MORIARTY.md`, `watson/WATSON_FIRST.md`, `watson/WATSON_REPAIRS.md` in full; `source/pr-1130-body.md`, issues 1120 and 1131 (body); round 1's `case.md` from `origin/baker-street/pr-1130`; the baker-street `SKILL.md` sections on the blind pass and `references/stateful-code-review.md` (head of file); a grep of `packets/moriarty.md`.
- Source read at the head (`tree-watson`): `xtask/src/packaged_tests.rs`, `xtask/tests/packaged_tests.rs`, `crates/wesley-cli-canon/Cargo.toml` and file list, root `Cargo.toml` members, `docs/testing-standard.md` rules 4 and 9, base..head diff of `CHANGELOG.md` and `docs/ci.md`, a grep of `RELEASE.md` and `xtask/src/package_archives.rs`, and a `git grep` for callers of the new command.
- Evidence reopened: Moriarty `gate-standin-doc-with-mu1.log`, `gate-standin-doc-at-head.log`, `gate-real-doc-mutant.log`, `xtask-tests-mu1-ignores-exit-status.log`, `xtask-tests-mu2-never-refuses.log`, bench, feature and example stand-in logs, `bench-from-archive.log`, `make-standin.sh`, `ci-preflight-excerpt.txt`; the SHA-256 of `packaged-tests-ignores-cargo-test-exit-status.patch` (recomputed: `2db96ab7…1244`, matches); Holmes `e11-result.txt`, `e11-preflight.log` (step timestamps), `e1-result.txt`, `e1-test.out`, `e6-…stdout`, `e4-…stdout/stderr`.
- Not done: no build, test or mutant run. No optional sampling. PR comments not read.

## Per-ID results

### Decision obligations

| ID | Result | Evidence |
| --- | --- | --- |
| F-4 | HOLDS | #1131 Acceptance 3 reads "measured and stated in the pull request, against the 10 minute preflight budget in docs/testing-standard.md rule 9". The body's only figure is "about 28 seconds on the author's machine" in the Stale build artifacts bullet; "budget" and "10 minute" do not appear. Rule 9 (testing-standard line 182) sets "`cargo xtask preflight` within 10 minutes". E11: preflight 174 s, gate 1796888514 to 1796888544 (30 s). Hosted: 07:15:45.87 to 07:16:16.23 (30.4 s). Clause (a) met. LOW is right. |
| F-5 | HOLDS | Mutant patch SHA-256 matches. With the exit-status check dropped, the six unit tests and two integration tests pass (`xtask-tests-mu1-…log`, exit 0), and the mutant gate prints `1 tests passed from the unpacked archive`, exit 0, over its own `couldn't read` and `test result: FAILED` (`gate-standin-doc-with-mu1.log` lines 31, 44, 53-54). Head: exit 1 (`gate-standin-doc-at-head.log`). On the real crate the doctest fails after result lines summing to 16 (`gate-real-doc-mutant.log` lines 19, 36, 45, 67). Moriarty's run was filtered to eight tests. A `git grep` shows nothing else in the workspace calls `packaged-tests` or `require_success`, so "every xtask test stays green" holds by source. The PR body records no documentation-example run, so clause (a) on #1131's Test plan edge is met. RUL-3 (LOW) holds; see below. |
| F-6 | HOLDS | Body line 27: "Every file that a packaged target … reads at compile time is inside the package, and preflight proves it". `packaged_tests.rs` L85-L90 runs plain `cargo test`. Bench stand-in: gate exit 0, consumer `cargo bench --no-run` exit 101. Feature stand-in: gate exit 0. The crate has no `benches/`, `examples/`, `[[bench]]` or `[features]` (file list and manifest at head). RUL-5's narrower basis is accurate. |

### Reassurances and rulings

| ID | Result | Evidence and correction |
| --- | --- | --- |
| F-1 "repaired and verified" (RUL-2) | FAILS (scope only) | The gate exists, preflight runs it (`preflight.rs:29`), it fails on the unfixed crate (E12) and on the #1131 mutant (E3, M-A-2), and it passes at the head. But round 1's R-1 acceptance for F-1 was: "Exits 0 at the new head; exits non-zero with couldn't read …; **added time stated against the preflight budget**." The last clause is unmet; it is F-4. Correction: F-1's `acceptance_basis` and RUL-2 should say "repaired except round-1 R-1's cost clause, which is still open as F-4", and F-4 should cite that lineage. The decision does not change, because F-4 is already on the path to READY. |
| F-2 | HOLDS, with a wording erratum | FOLLOW_UP, disclosed in the body, tracked by #1136. The phrase "compile it for nothing (86 crates compiled in Holmes E9)" reads as if all 86 were caused by jsonschema. Round 1 (erratum E-1) counted 86 packages in total, 48 of them present only because of jsonschema. Say that, or drop the count. |
| F-3 | HOLDS | The CHANGELOG Fixed entry still says "The `qw` digest fixture moved" for two files. docs/ci.md L97 explains the warning. |
| F-7 | HOLDS | E10 (85 MB), M-A-14 (371128 KiB). FOLLOW_UP. |
| F-8 | HOLDS | The mu2 log shows all eight tests pass. Under the mutant, Cargo fails closed on a stand-in. The real workspace lists its members explicitly (root `Cargo.toml` L2-L12), so failing closed there is a sound inference. One point should be explicit. F-5 is required on #1131's Test plan "Edges" line, and #1131's "Known failure modes" line also names the scratch-inside-workspace case, which the PR neither tests nor shows. RUL-1 treats the known failure mode as satisfied because the gate handles it. That distinction is defensible (the refusal is backed by Cargo; the exit-status check is the only guard). Add one sentence to RUL-1 stating it, so the adverse-consequence rule is not applied unevenly. |
| F-9 | HOLDS (disposition), with a wording erratum | The qualifying text ("a path that climbs out of the crate and stays in the workspace finds nothing") is the sentence *before* the overbroad one in docs/ci.md L97, not "the next sentence" (the same slip is in Holmes H-C-18). Absolute paths are qualified nowhere; that is inference only, and no wrong action is identified. |
| F-10 / RUL-4 | HOLDS (disposition), with a wording correction | FOLLOW_UP on a HYPOTHESIS is permitted ("may need INVESTIGATE"). The trigger needs concurrent local runs sharing a target directory; hosted jobs do not share one, so the case is not decision-critical. But "gives at worst a verdict about another tree" understates the risk. In the two-tree form, run A can unpack B's clean archive and pass a defective tree: a false pass (Moriarty M-F-5). Holmes's "a false alarm, not a false pass" holds only for his same-process test form. Correction: state the false-pass conditional impact. LOW stays, consistent with F-5's ruling. |
| F-11 | HOLDS | L82 label is not a runnable command. W-E-1 is applied. |
| RUL-1 | HOLDS | #1120 met (E9: 0+12+4+1). #1131 Acceptance 1 and 2 met. See F-8 for the sentence to add. |
| RUL-3 (F-5 LOW) | HOLDS | #1120 Safe intermediate state: "only `cargo test` from the `.crate` tarball fails". Round 1 graded the same consequence LOW. Impact if triggered, not likelihood, was the basis. |
| RUL-5 | HOLDS | As F-6. |
| RUL-6 (blind pass not required) | HOLDS | Header separation: investigators received no prior-round findings, repairs or probes. A grep of `packets/moriarty.md` finds no round-1 finding. Their only exposure is the target's PR body (line 19), which the case discloses. The Agency made no code repair. Holmes and Moriarty examined every revision since round 1 at the sealed head. |
| RUL-7 | HOLDS | A grep of `RELEASE.md` and `package_archives.rs` for warning, deny or the crate name finds nothing. |
| RUL-8, RUL-9 | HOLDS | From Moriarty E-1 and the logs. The mtimes were not rechecked. |
| `stateful_code_review: N/A` | UNRESOLVED (decision-neutral) | The stated reason, "no … saved evidence, identity or readiness decisions", is not accurate. The gate is a pass/fail readiness verdict, and it reads a saved artifact by fixed path after its producer exits (L46-L49). That is exactly F-10's identity question. Correction: reword the reason, or add a one-row matrix: identity, NOT_EXERCISED (two-tree race), F-10. The coverage limit is already listed, so the decision is unaffected. |

### Required repairs and new claims in their wording

| ID | Result | Evidence and correction |
| --- | --- | --- |
| R-1 (F-4) | HOLDS, with one correction | Numbers check out: 174 s / 30 s (E11), 30.4 s hosted, integration tests 1.11 s at the head (`e1-test.out` L96) and 5.67 s at `a25df6f0` (E6), so "about 1 to 6 s" and "a few seconds" hold. Rule 9's 10-minute budget is confirmed. Correction: once R-2 lands, `9d739797` is no longer the head. The acceptance text "a passing gate run at the head" should name the repaired head, and the example "(hosted product job at 9d739797)" should say "or the repaired head's hosted job". #1131's Definition of Done asks for the runs in the PR. |
| R-2 (F-5) | UNRESOLVED (form of repair) | Factual content holds. The doctest compile error is on stdout (`e4-…stdout` L43; `gate-standin-doc-at-head.log` L31), so the stderr-only helper cannot be reused. `include_str!("../../../outside.txt")` from `src/lib.rs` resolves to the workspace root. The helpers `workspace`, `put`, `packaged_tests`, `transcript` and `CRATE_DIRECTORY` exist with the shapes assumed. The expected red (exit 0, "1 tests passed") matches the binary-level probe. Unresolved: the cited basis is #1131's Test plan edge, "neither tested nor shown", and Watson adds rule 4. Both are satisfied by a recorded red run of the documentation-example edge in the PR body, which shows the gate failing after other tests passed. Rule 4 asks that the red be "demonstrated … and the pull request says how". It does not ask for a maintained test. A maintained test is the stronger repair, and the only one that guards against the future regression in F-5's impact chain. But the records require the minimal repair set. Correction: either cite the criterion that requires a maintained guard, or list a PR_BODY alternative (a recorded doc-example red run at the repaired head) as satisfying F-5, as R-3 already lists an alternative. F-5 stays on the path to READY either way. |
| R-3 (F-6) | HOLDS, optional tightening | Claims verified: plain `cargo test` builds examples (M-A-5, exit 1), not benches (M-A-4) or non-default features (M-A-6). The crate has none of the three today. Optional: "the examples" → "any examples (none today)". The retained "preflight proves it" is covered for climbing paths by the body's Failure modes; absolute paths remain uncovered (F-9, inference). |
| R-4 to R-8 | HOLDS | FOLLOW_UP. Facts are from E10, M-A-14 and M-A-9. R-7 is an investigation first, which fits F-10's HYPOTHESIS status. |

### Probe dispositions

| ID | Result | Note |
| --- | --- | --- |
| P-1 | HOLDS | MINIMIZE_THEN_PROMOTE, PROPOSED. The oracle follows from #1131, independent of the implementation. Calibration is named (mutant SHA verified). Validation is still owed and is on the path to READY. If R-2 takes the PR_BODY form, P-1 becomes a recorded run instead. |
| P-2 | HOLDS | FOLLOW_UP, PROPOSED. Oracle: `require_outside_workspace`'s message and exit 2. |
| P-3 | HOLDS | PROMOTE is right. The preflight step and the two integration tests already express the contracts; E6 and M-A-10/11 show they go red. |
| P-4, P-5, P-6 | HOLDS | Archived controls, timings (single samples, not a benchmark), out-of-scope stand-ins and faulty/failed-setup runs (E8, M-A-14 first attempt, E-1 runs). All 21 W-P IDs are mapped exactly once. |

### Decision

| Item | Result | Evidence |
| --- | --- | --- |
| Counts (LOW 9, INFORMATIONAL 2) | HOLDS | Recounted from the findings list. |
| CHANGES_REQUIRED | HOLDS | No CRITICAL or HIGH finding. No disqualifier. No decision-critical uncertainty: F-10 is not critical, and the rustup-host, Windows and `--allow-dirty` limits are listed and do not bear on a false pass of the #1120 class. Three CONFIRMED findings meet clause (a). |
| Path to READY F-4, F-5, F-6 | HOLDS | Minimal set by finding. The form of R-2 is open (above). |

## Proposed errata (for the front office; testimony is not edited)

- CE-1: F-1 `acceptance_basis` and RUL-2: "repaired except round-1 R-1's cost clause, open as F-4". F-4 gains a note on its round-1 lineage.
- CE-2: F-2 mechanism: replace "86 crates compiled" with "86 packages compiled in total, 48 of them only because of jsonschema (round 1 E-1)", or drop the count.
- CE-3: F-9 `acceptance_basis`: "qualified by the preceding sentence" instead of "the next sentence".
- CE-4: RUL-4 and F-10: state that the two-tree trigger can give a false pass of one tree. Disposition is unchanged.
- CE-5: R-1: name the repaired head, not `9d739797`, as the head whose passing run is recorded.
- CE-6: R-2: cite the criterion requiring a maintained test, or add the PR_BODY alternative.
- CE-7: RUL-1: one sentence on why #1131's known failure mode (scratch inside the workspace) is satisfied by handling while the Edges item needs showing.
- CE-8: `stateful_code_review`: correct the N/A reason or add the identity row (NOT_EXERCISED, F-10).

## Recommendation

Revise and recheck. None of the failed or unresolved items changes the decision. CHANGES_REQUIRED with path to READY F-4, F-5, F-6 stands. CE-1 and CE-6 change material conclusions (a reassurance, and a required repair's form), so recheck those two after amendment. The others are wording.

## Recheck of edition d8ea1294

Edition `d8ea12940a1025beed44be78769c0723fb182356195acf4364f136fda2823dc7`, read from `papers/CASE_FILE.md` by grep and bounded reads. The front office renumbered my proposed errata. Results are by content.

- **F-1 wording and lineage (CE-1): HOLDS.** F-1's `acceptance_basis` (line 91) says "Repaired … except one clause of round 1's R-1 acceptance (the added time stated against the preflight budget), which stays open as F-4". F-4 has a `lineage` field (line 153). RUL-2 (line 335) says the same.
- **R-2 form (CE-2): HOLDS.** Form A (the maintained test, recommended) and Form B (a recorded red run of the documentation-example edge in the PR body) are both listed. The stated basis (#1131 asks that the edge be exercised and shown) matches the issue text. Two notes, neither blocking:
  - Form B says "at the head". It should mean the head that carries the repairs, as R-1 now says.
  - P-1 still names only the Form A destination. If Form B is chosen, P-1 becomes a recorded run, and the surviving mutant needs a FOLLOW_UP entry, as the Form B text says.
- **The remaining errata: HOLD.**
  - Stateful review is now "partly applicable", with an identity row in the coverage matrix tied to F-10.
  - RUL-4 now states the false-pass conditional impact.
  - R-1 names the head that carries the repairs.
  - F-9 now says "the preceding sentence".
  - F-2 now says "86 packages in total; round 1 counted 48 … not recounted".
  - RUL-1 now has the sentence on edges versus known failure modes.

Recommendation: issue CHANGES_REQUIRED as amended. Path to READY: F-4 (R-1), F-5 (R-2, Form A or Form B), F-6 (R-3).
