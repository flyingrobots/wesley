# Decision check, case wesley-pr1130-r6 (round 3)

Plain voice. Head `fe7807f09dfb15ae34a480688380563884142876`.

## Reviewer basis

- Basis: FRESH_AGENT. This is a new context. It saw no investigator work in progress, no front-office reasoning beyond the draft case, and no checks from earlier rounds.
- Prior exposure: none to this pull request before this check. Author overlap: none.
- Read: the packet; `front/PROVISIONAL_ADJUDICATION.md`; `front/case.json`; `papers/CASE_FILE.md` (decision, path to READY, batched follow-ups, repairs); all of HOLMES.md, BLIND_PASS.md and WATSON_REPAIRS.md; MORIARTY.md (headings, M-A-9, M-F-1 and the observations); WATSON_FIRST.md (grep only); the author comment 7579551381; the PR body (grep); issues 1120 and 1131; the F-9 entry of the prior round-2 case. In tree-holmes: `xtask/src/packaged_tests.rs` (all of it), `xtask/tests/packaged_tests.rs` (all of it), the `Error` enum in `xtask/src/main.rs`, rust-standard §9, §13 and its ledger and ratchet, testing-standard lines 54 to 58, 124 and 164 and ledger row 8, docs/ci.md#L97, CHANGELOG.md headings and line 23, and CONTRIBUTING.md#L51.
- Executed: nothing. Every result below comes from inspecting the source (SOURCE) or from another role's report (REPORTED).
- Sampling: not used.

## Draft decision as checked

CHANGES_REQUIRED. Path to READY: F-12 and F-13 (both LOW, REQUIRED_REPAIR under RUL-2), through repairs R-1 and R-2. R-3 is listed but not on the path.

## Per-ID results

| ID | Result | Evidence and reasoning |
| --- | --- | --- |
| RUL-1 (acceptance) | HOLDS, with one wording point | #1120: the acceptance command passes at the head (Holmes E4/E5, blind B-C-1, Moriarty M-A-12, all REPORTED). #1131 Acceptance 2 was killed by three roles; Acceptance 3 is in the body's Cost section (Holmes H-C-4; the blind pass could not read the body). The wording point: #1131 Acceptance 1 says "on the default branch". At the head it holds only as a proxy, which is why Holmes H-C-2 labels the default-branch part PLANNED. RUL-1's "met at the head" should keep that label. |
| RUL-2 / F-12 | HOLDS, judged alone | The source matches the finding. `packaged_tests.rs#L51-L53` creates a `TempDir`, and no `close()` follows on any path. Rust-standard §13 L202 says "`Drop` is not relied on for anything that can fail", and its scope (L5 and L197) covers xtask. Ledger row 13 (L377) lists only atomic writes, so this is not an inherited debt. L365 says the standard "binds all new and materially changed code". The code is new, so adverse-consequence rule (a) is met against acceptance criterion 3. The bench_ir.rs precedent excuses nothing (L365: "none of it is exempt"). |
| RUL-2 / F-13 | HOLDS, judged alone | `xtask/tests/packaged_tests.rs#L86-L100` runs the xtask binary, which spawns `tar` (L75) and `cargo` from `PATH` without any check that they are present. Testing-standard L164 forbids that, and L58 binds new assertions. The impact statement is correct: every assertion needs "couldn't read" with "outside.txt", or exit 0 with ": 1 tests passed", so a missing `tar` gives a false alarm, never a false pass. Rule (a) is met. |
| RUL-2 as a principle | FAILS (consistency) | RUL-2 rules that any literal departure from a binding rule by new code meets rule (a), and that precedent does not excuse it. The draft does not apply that principle to two other places where it reaches the same result. (1) Rust-standard §9.4 L173 says "Never stringify an error early." The new code does exactly that in `packaged_tests.rs` L51-53, L64-66, L150-151, L175-177 and L189-191 (`Error::Usage(format!(..{source}))`). The xtask `Error` enum (main.rs L223-233) has no variant that keeps a source. The blind pass ("Not raised", 9.2/9.4) and Moriarty O-3 set these aside because of convention, which is the reasoning RUL-2 rejected for F-12. (2) F-9 (below). The front office needs to rule on both, either by applying RUL-2 to them or by narrowing RUL-2 with a stated basis. The answer changes the path to READY, and could change the decision. |
| RUL-3 / F-9 (planted file above the root) | FAILS (record) | RUL-3 says no investigator raised this case this round. Round 2 recorded this exact case as F-9: "absolute paths and paths climbing above the workspace root are not caught" (prior case L265, INFORMATIONAL, ACCEPTED). The draft's F-9 reads only "Unchanged from round 2". RUL-3 should cite F-9. F-9's acceptance basis was that the sentence is "qualified in the preceding sentence". That basis does not hold. docs/ci.md#L97 says "It fails when a test or documentation example reads a file that the archive does not hold". The preceding sentence scopes a different claim: where a path that stays in the workspace ends. The body (L79) admits the exception, and docs/ci.md does not. Under acceptance criterion 4, and under RUL-2's own standard, this is a claim in docs/ci.md that is false at the head. See the separate judgement below. |
| RUL-4 | HOLDS | Moriarty M-A-9: the mutant survived, with a near-equivalence reading for depth-2 crates. Recording it as a coverage note is sound. |
| F-14, F-15, F-16 (FOLLOW_UP) | HOLDS | No contract names F-14. F-16 has a sound basis: AGENTS.md designates docs/ci.md as the page for CI, and docs/ci.md#L97 was updated. CONTRIBUTING.md#L51 was already incomplete. |
| F-17 (ACCEPTED, INFORMATIONAL) | HOLDS | "fails ... when no test ran" is true but incomplete (Moriarty O-4). |
| F-2, F-7, F-8, F-10, F-11 | HOLDS | Holmes rechecked them at the head. They are tracked in #1136 and #1142. F-8 fails closed (Moriarty M-A-11). |
| ID mapping | FAILS (record) | The provisional adjudication and Watson's recall use F-16 = W-F-2, F-17 = W-F-3 and F-18 = the INFORMATIONAL bundle. case.json folds W-F-2 into F-7 and renumbers: F-16 = W-F-3, F-17 = the bundle. Watson's recall text about "F-17" (W-R-4) and "F-18" therefore points at case.json F-16 and F-17. No erratum records this mapping. |
| R-1 | HOLDS, with scope notes | §13 and the `CheckFailed` variant exist. The file is 319 lines. The CHANGELOG entry at L23 sits under `[Unreleased]`. Two notes. (a) Failing an otherwise passing gate when cleanup fails goes beyond what §13 asks: reporting the removal error would satisfy it. This is a design choice the author may take or soften, and the docs/ci.md line must then describe the choice made. (b) The helper split must also cover the early `?` returns: the refusal, `tar` and `cargo test` errors. W-R-1 does cover them. Validation: PROPOSED. |
| R-2 | HOLDS | It checks the same `PATH` the child inherits (the helper removes only three Cargo variables, L88-94). The claim that `--version` works on bsdtar and GNU tar is unverified here (Watson admits this). Validation: PROPOSED. |
| R-3 | FAILS (decision path) | R-2 adds a test, which makes the body's "Three integration tests" (body L108) false. R-1 changes the unit-test count and the commit list. Under acceptance criterion 4, R-3 is therefore required as soon as R-1 or R-2 lands, which Watson's recall also says. The path to READY names only F-12 and F-13, and F-15 is still listed as a batched FOLLOW_UP. The path should name R-1, R-2 and R-3, with R-3 depending on the other two. |
| P-1 PROMOTE | HOLDS | Existing tests killed each mutant for the expected reason (Holmes M1, Moriarty M-A-7 and M-A-8, blind B-A-3 to B-A-5, all REPORTED). The oracles follow from the contract. |
| P-2 ARCHIVE | HOLDS | This archive includes Holmes's faulty M2, corrected by H-E-1. |
| P-3 MINIMIZE_THEN_PROMOTE | HOLDS as PROPOSED | It is FOLLOW_UP and fails closed, so it is not decision-critical. |
| P-4 MINIMIZE_THEN_PROMOTE | HOLDS as PROPOSED | It rests on a HYPOTHESIS (that CACHEDIR.TAG is written in time), with ARCHIVE as the fallback. "Under #1142" needs a human to add it there (W-R-6). |
| P-5 RETAIN_IN_SPECIALIZED_SUITE | HOLDS as PROPOSED | The probe detected nothing in 11 of 11 runs, so it is not validated. Watson's "ARCHIVE now" would be the more exact label. |
| Decision CHANGES_REQUIRED | UNRESOLVED | F-12 and F-13 each support CHANGES_REQUIRED. The path to READY is incomplete: R-3, plus the outcome of the consistency rulings on §9.4 and F-9. Coverage limits are stated. No finding is CRITICAL or HIGH. |

## The above-the-root case

- The author's argument is correct about unpack depth. A relative path's `..` stops at `/`, so a path that climbs past the workspace root can climb past any finite unpack depth. An absolute path (`include_str!("/etc/hosts")`) escapes in the same way.
- The conclusion that the case cannot be closed does not follow. Other mechanisms could close it, for example checking rustc's dep-info for input files outside the unpack directory and Cargo's registry, or running the unpacked build in a sandbox. Whether dep-info lists `include_str!` inputs is a HYPOTHESIS that this case has not verified.
- Leaving the gate's mechanism unclosed is sound for this decision. #1131's Outcome and Acceptance concern paths that stay in the workspace. A read above the root depends on the host in the workspace too, and the body discloses it (L79).
- The author's "fails in CI" holds only for files that are absent above the CI checkout. It is false for absolute or system paths that exist on the runner.
- Ruling: this is not a new finding. It is the existing F-9. The part that can be acted on is docs/ci.md#L97's unqualified "fails when ... reads a file that the archive does not hold". Under RUL-2's standard and criterion 4, that sentence is LOW and REQUIRED_REPAIR. The repair is to append a qualifying clause to that sentence, for example: ", through a path that stays inside the workspace; an absolute path, or one that climbs above the workspace root, is not caught". The gate mechanism itself (the dep-info idea) should be at most an optional FOLLOW_UP or cool-idea issue. It should not be required.

## Proposed errata

- CE-1: RUL-3 should cite F-9, and F-9's mechanism and acceptance basis should be restated at this head. The basis "qualified in the preceding sentence" does not hold.
- CE-2: Record the mapping between the provisional IDs F-16 to F-18 and the case.json IDs F-16 and F-17, including where W-F-2 went (into F-7), and how Watson's recall references map.
- CE-3: RUL-1 should keep "#1131 Acceptance 1 on the default branch: PLANNED".
- CE-4: The path to READY should name repair IDs R-1, R-2 and R-3 (R-3 dependent on the others), and F-15 should be restated as becoming required once R-1 or R-2 lands.

## Recommendation

Return for adjudication. The front office should rule on RUL-2's consistency (§9.4 stringification in the new code, and F-9 against docs/ci.md#L97), then revise the path to READY (CE-4) and recheck any material change.
