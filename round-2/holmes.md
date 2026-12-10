# HOLMES — bs-wesley-1107-r2 (round 2, delta 7d7e6ad3..cc534ef0)

Role: Holmes, initial inquiry, round 2, plain voice. Fresh subagent context. I read the round-1 case record (prior-case/case.json, case-papers/CASE_FILE.md excerpts for findings and the repair menu). I did not read MORIARTY.md, WATSON*.md, BLIND_PASS.md or other roles' round-2 evidence. Prior knowledge: none of this repository beyond the round-1 record.

## Reading and execution basis

Read (SOURCE): evidence/front_office/delta.diff, pr-body.r1-to-r2.diff, pr-1107-snapshot.json (full PR body at cc534ef0), author-r1-response.json, issue-1052/1116/1117.json; at the candidate: crates/wesley-core/tests/generated_json_artifacts.rs (helpers L16-L171, tests L685-L791), schemas/wesley-target-descriptor-v1.schema.json, the omitted-capabilities fixture, crates/wesley-bin/tests/cli/target.rs, the hello target README and descriptor, CHANGELOG.md L7 and L66-L70, AGENTS.md L50-L60, docs/testing-standard.md L98 and L385-L415, scripts/wesley-result-schemas.mjs (Ajv use).

Git (read-only, commit IDs only, ~/git/wesley): `git log`, `git diff`, `git rev-parse <commit>:<path>`, `git show 4a9b8a91…:schemas/…` (piped into a scratch tree), `git ls-tree`, `git hash-object` on case-copy files.

Executed (EXECUTED), all under evidence/holmes/:

- Environment: macOS host, no sandbox beyond scratch directories; network not used. cargo/rustc 1.100.1 (matches rust-toolchain.toml). `CARGO_TARGET_DIR=evidence/holmes/target`, `CARGO_INCREMENTAL=0`, `cargo test --locked`. Each tree is a `cp -R` of CASE/copy. Before every run the relevant test source was touched, and every run's stderr contains a `Compiling wesley-core … (<that tree>/crates/wesley-core)` line (wesley-bin for the CLI run); the count is recorded per run. No cleanup performed; trees and target retained.
- Scripts: `verify_copies.sh` (sha256 757ccfaf…), `mutate.py` (22cfe05f…), `run_matrix.sh` (534840e5…), `ajv_defaults.cjs` (68e0eea9…). Per-run stdout/stderr/exit/schema diff in `runs/`.

| Run | Tree | Command | Exit | Result |
| --- | --- | --- | --- | --- |
| copy identity | — | verify_copies.sh | 0 | copy = cc534ef0 tree, 493/493 blobs; prior-copy = 7d7e6ad3, 493/493 (verify_copies.out) |
| head | tree-head | filter `target_descriptor_schema` | 0 | accepts ok, refuses ok |
| head-full | tree-head | whole `generated_json_artifacts` | 0 | 10 passed |
| fmt | tree-head | `rustfmt --edition 2024 --check` on the test file | 0 | clean (edition 2021 run is a setup error: workspace is 2024) |
| clippy | tree-head | `cargo clippy --locked -p wesley-core --tests -- -D warnings` | 0 | clean |
| cli-target | tree-head | `cargo test -p wesley-bin --test cli target_verify` | 0 | 6 passed, including omitted-defaults, explicit-false valid fixture, both-true denial |
| mainschema | tree-mainschema (schema = blob 5aa2a7ca from 4a9b8a91) | filter | 101 | accepts FAILED: `"requiresNetwork" is a required property`, `"requiresAmbientFilesystem" is a required property`; refuses ok |
| mainschema-hello | tree-mainschema | `hello_external_target_fixture_satisfies_protocol_schemas` | 0 | explicit-false hello descriptor valid under the old schema |
| req-network | tree-req-network | filter | 101 | accepts FAILED with only `"requiresNetwork" is a required property`; refuses ok |
| req-ambient | tree-req-ambient | filter | 101 | accepts FAILED with only `"requiresAmbientFilesystem" is a required property`; refuses ok |
| noconst-network | tree-noconst-network | filter | 101 | refuses FAILED: `target descriptor requesting network capability unexpectedly satisfied …`; accepts ok |
| noconst-ambient | tree-noconst-ambient | filter | 101 | refuses FAILED: `… ambient filesystem capability unexpectedly satisfied …`; accepts ok |
| default-true-network | tree-default-true-network | filter, then whole file | 0, 0 | 2 passed; 10 passed |
| nodefault | tree-nodefault | filter | 0 | 2 passed |
| ajv | — | `node ajv_defaults.cjs <head schema> <omitted fixture>` with Ajv 8.20.0 from the checkout's pnpm store | 0 | `{}`: valid, no keys added; `{useDefaults:true}`: valid, `requiresNetwork:false` and `requiresAmbientFilesystem:false` inserted (runs/ajv_defaults.out) |
| ajv default-true | — | same, schema from tree-default-true-network | 0 | `{useDefaults:true}`: `requiresNetwork:true` inserted and the descriptor becomes invalid (runs/ajv_defaults_default-true.out) |

Ajv note: `ajv_defaults.cjs` deletes `$schema` before compiling because Ajv 8's default class does not register the draft-07 meta-schema; the keywords involved (`required`, `type`, `const`, `default`, `properties`) behave the same. The Ajv module was loaded by absolute path from the read-only checkout's `node_modules` (read, not modified). Ajv 8.20.0 is the version pinned in the repository's package.json.

Not run: full workspace `cargo xtask preflight`; CI status at cc534ef0 (not in my evidence; the author reports preflight and pre-push passed, REPORTED); the CLI `#[serde(default)]` mutation (unchanged code; round-1 record).

## Delta and byte identity

- H-C-1. 7d7e6ad3 is an ancestor of cc534ef0; the range is two commits, 76f339c1 (test split) and cc534ef0 (CHANGELOG only; `git diff --stat 76f339c1 cc534ef0` lists CHANGELOG.md alone). SUPPORTED, SOURCE.
- H-C-2. `git diff 7d7e6ad3 cc534ef0` equals evidence/front_office/delta.diff byte for byte, and touches only CHANGELOG.md and crates/wesley-core/tests/generated_json_artifacts.rs. SUPPORTED, SOURCE.
- H-C-3. Unchanged files are byte-identical between the heads: schema 68bc5d80, target.rs 6d04cfa0, cli/target.rs 266452db, omitted fixture 29449d8f, hello README 399d5325 at both commits; and since the whole-tree diff names only two files, every other path is identical too. CASE/copy and CASE/prior-copy match their commits blob for blob. SUPPORTED, SOURCE + EXECUTED.

## Prior findings re-checked at cc534ef0

### F-1 (LOW, REQUIRED_REPAIR) — repaired

- H-C-4. The old test `target_descriptor_omitted_capability_flags_default_to_false_in_schema` no longer exists anywhere in the tree; it is replaced by `target_descriptor_schema_accepts_omitted_capability_flags` (L759-L769) and `target_descriptor_schema_refuses_requested_capabilities` (L771-L791), using the same fixture and helpers, as R-1 specified. SUPPORTED, SOURCE.
- H-C-5. Neither new name claims the `default` keyword, and neither needs "and" (testing-standard L98). The refuses test holds two assertions that together establish one promise (requesting a capability is refused). SUPPORTED, SOURCE.
- H-C-6. R-1 acceptance: each split test goes red under a mutation that changes only what it reads, in a tree whose Compiling line names that tree. Required-flag mutants kill only the accepts test, each with only that flag's error; const-removal mutants kill only the refuses test, each with the message naming that flag. Default removal and the default:true flip stay green, as R-1 predicted. SUPPORTED, EXECUTED (table above).
- H-C-7. The bug-fix test is red on the unfixed schema (base blob 5aa2a7ca) with the two "is a required property" errors, and the preservation control passes there. SUPPORTED, EXECUTED.
- H-C-8. The author's REPORTED six-row R-1 table (author-r1-response.json) matches my runs row for row, including which test is red and the message. SUPPORTED, EXECUTED (independent run; same fixture, test code and validator, so this is replication of their method, not a different oracle).
- H-C-9. R-1's PR-body part is done: "Tests added" now gives per-test evidence (red-first for accepts; preservation control with const mutations for refuses). SUPPORTED, SOURCE.

Limit: the refuses test builds each `true` copy from the omitted fixture, so the other flag is absent; the oracle is "any validation error", not the `const` error. If a later edit both restored the other flag to `required` and removed `const`, the refuses assertion could pass for the wrong reason, but the accepts test would then fail. Not a finding.

F-1 status at the candidate: repaired. R-1 is complete as specified.

### F-2 (LOW, FOLLOW_UP) — mostly repaired; one new inaccuracy (H-F-1)

New CHANGELOG sentences (CHANGELOG.md L70, under `## [Unreleased]` / `### Fixed`):

- H-C-10. "The schema's `$id` is unchanged": `$id` is `https://wesley.dev/schemas/wesley-target-descriptor-v1.schema.json` at 03534e38 (first publication), 4a9b8a91 and cc534ef0. SUPPORTED, SOURCE.
- H-C-11. "a validator holding an older copy still rejects a descriptor that omits either flag": the schema has exactly one earlier version (blob 5aa2a7ca, unchanged from 03534e38 to 4a9b8a91; shipped in tags v0.3.0-alpha.1 through v0.4.0-alpha.2), and it rejects the omitted fixture with both required-property errors. SUPPORTED, SOURCE + EXECUTED (jsonschema-rs only).
- H-C-12. "writing both as `false` is valid under every copy": the explicit-false hello descriptor is valid under 5aa2a7ca (mainschema-hello) and under the head schema (head-full). SUPPORTED, EXECUTED (jsonschema-rs only).
- H-C-13. "The `default` keyword is an annotation": true for draft-07 validation. SUPPORTED, SOURCE.
- H-C-14. "JSON Schema validators do not insert it into the descriptor": REFUTED as a general statement. Ajv 8.20.0, the repository's own pinned JS validator, inserts both defaults when `useDefaults: true`. It holds for jsonschema-rs (validation takes `&Value`, L152/L168) and for Ajv with default options. EXECUTED + SOURCE. See H-F-1.
- H-C-15. R-2's last clause (a reader of a validated descriptor treats a missing flag as false) is not in the CHANGELOG. The README (L5) says the flags default to `false` in both the schema and `target verify`, which covers most of this. SOURCE. Residual, FOLLOW_UP-grade; no consumer that reads presence was identified (round-1 record).

### F-3 (INFORMATIONAL, FOLLOW_UP) — repaired

- H-C-16. "Invariant affected" is now limited to the two flags and states that the schema and verifier can still disagree elsewhere, e.g. `timeoutMs`. Each part holds: omitted accepted (schema: accepts test; CLI: `target_verify_accepts_descriptor_with_omitted_capability_defaults`), explicit `false` accepted (schema: hello fixture; CLI: `valid_target_descriptor.json` with both false, `target_verify_accepts_descriptor_without_execution`), `true` refused (schema: refuses test, per flag; CLI: unsafe-descriptor test with both true asserts both denial codes). SUPPORTED, EXECUTED + SOURCE. Limit: my CLI run sets both flags true together; refusal of each flag alone on the CLI side rests on target.rs (unchanged) and the round-1 matrix.

### F-4 (LOW, FOLLOW_UP, PRE_EXISTING) — unchanged, tracked

- H-C-17. Schema (68bc5d80) and target.rs (6d04cfa0) are byte-identical to round 1, so the divergence stands as recorded. SUPPORTED, SOURCE (not re-executed).
- H-C-18. Issue #1116 covers both F-4 cases (`"timeoutMs": 30000.0` and a repeated `requiresNetwork` key), requires a test that runs both the schema and `target verify` for each, and is OPEN. This satisfies R-6 ("file an issue … with the archived reproductions and base controls") except that the issue points to the evidence branch rather than embedding the reproductions; that is adequate. SUPPORTED, SOURCE (issue snapshot retrieved 2026-12-10T03:07:03Z).

### F-5 (LOW, FOLLOW_UP) — still open, now disclosed, tracked; impact chain now executed

- H-C-19. No test reads the `default` value: with `requiresNetwork` default flipped to `true`, all 10 tests in the only Rust test file that reads this schema pass, and the filtered pair passes with both defaults removed. Source search found no other test or script naming the descriptor schema (matches only in generated_json_artifacts.rs, cli/target.rs (which runs the CLI, not the schema), fixtures and target.rs). SUPPORTED, EXECUTED + SOURCE. The new PR-body bullet saying exactly this is accurate.
- H-C-20. Round 1 recorded F-5's consumer impact as INFERENCE (Ajv useDefaults). It is now EXECUTED: with the flipped default, Ajv 8.20.0 `useDefaults` inserts `requiresNetwork: true` into the omitted-flag descriptor and then rejects it. At head the value is `false`, so there is no present harm. Severity stays LOW (latent; no in-repo consumer uses useDefaults on this schema: scripts/wesley-result-schemas.mjs uses Ajv2020 without useDefaults on other schemas).
- H-C-21. Issue #1117 covers R-4: its acceptance is a mutation run in which flipping `requiresNetwork`'s default to `true` fails the new test. It omits R-4's "witness count" (a guard against a walker that finds no defaults); its test plan's "Golden: every current schema passes" does not prevent a vacuous walker. Minor. SOURCE.
- H-C-22. Issue #1117 includes R-3 (README sentence on earlier copies) in Scope, but its Acceptance has no item for it, so the issue can be closed without the sentence. Minor. SOURCE.

## New PR-body claims (pr-body.r1-to-r2.diff)

- H-C-23. "Red against the schema from `main` (`76f339c1` with main's schema copied …)": the test file at 76f339c1 equals cc534ef0's (only CHANGELOG differs), and my run at cc534ef0 with main's schema reproduces the two errors. SUPPORTED, SOURCE + EXECUTED.
- H-C-24. "Mutation: putting either flag back in `capabilities.required` turns it red with that flag's 'is a required property' error": SUPPORTED, EXECUTED.
- H-C-25. Refuses test "passes on main's schema as well", and the two const mutations' messages: SUPPORTED, EXECUTED. Note that on main's schema it passes partly because the other flag is required and missing; it would also pass there without `const`. That is consistent with it being labeled a preservation control and is not an error in the body.
- H-C-26. "each run printed a `Compiling wesley-core` line naming that scratch tree": REPORTED; I cannot see the author's logs. My own runs satisfy the same condition.
- H-C-27. "The keyword is an annotation that the repository's validator ignores": SUPPORTED for jsonschema-rs, the Rust tests' validator. (Ajv is also a repository dependency but is not used on this schema.)
- H-C-28. Checklist line "Follow-on work is filed as issues (none identified)" (unchanged since round 1) is now stale: #1116 and #1117 are follow-on work filed for this PR, and the body links neither. SOURCE. See H-F-2.

## Findings

### H-F-1 — CHANGELOG states that JSON Schema validators do not insert `default`; Ajv with `useDefaults` does

- Related: H-C-14; prior F-2/R-2; acceptance criteria "Docs and CHANGELOG match the behavior" and AGENTS.md "taking every claim from the code or from real command output".
- Status: CONFIRMED. Basis: EXECUTED, SOURCE.
- Evidence: CHANGELOG.md L70 @ cc534ef0 (`git diff 7d7e6ad3 cc534ef0 -- CHANGELOG.md`); evidence/holmes/ajv_defaults.cjs; runs/ajv_defaults.out (sha256 a8f131cd…).
- Impact: a schema consumer who validates with Ajv and `useDefaults` (a common option) reads the CHANGELOG → expects a validated descriptor that omitted the flags to still lack them → finds them present as `false`. The inserted value is the correct one, so there is no wrong verdict today; the consequence is a false statement in shipped release notes, contrary to the repository's rule that doc claims come from code or real output.
- Severity: LOW. A factual error in a shipped document with no identified harmful action at the current value.
- Prevalence: UNKNOWN (no external consumers examined).
- Origin: INTRODUCED (cc534ef0). The wording traces to the round-1 agency's own proposed R-2 text ("validators do not insert default"), which was PROPOSED, not validated. The author copied it faithfully.
- Intentionality: NO. Disclosure: UNDISCLOSED.
- Disposition (proposed; the front office adjudicates): REQUIRED_REPAIR if the front office reads the recorded criterion "Docs and CHANGELOG match the behavior" with AGENTS.md's claim rule as covering this sentence (adverse-consequence clause a); otherwise FOLLOW_UP. My reading: the clause (a) case is clear, since the sentence contradicts real command output, and the fix is one sentence.
- Proposed repair (CHANGELOG, THIS_CHANGE): replace the last sentence with, for example: "The `default` keyword is an annotation: validation does not insert it, and Wesley's validator does not; a validator option such as Ajv's `useDefaults` does insert it, as `false`." Acceptance check: rerun `ajv_defaults.cjs` and confirm the sentence matches both lines.
- Decision relevance: bears on "Docs and CHANGELOG match the behavior". It does not affect schema or CLI behavior.
- Next check: none beyond the wording check.

### H-F-2 — PR body checklist says no follow-on work, but two follow-up issues exist and are not linked

- Related: H-C-28; H-C-18, H-C-21.
- Status: CONFIRMED. Basis: SOURCE.
- Evidence: pr-1107-snapshot.json (Checklist: "Follow-on work is filed as issues (none identified)"); issue-1116.json, issue-1117.json.
- Impact: a maintainer deciding merge reads the PR body → may believe nothing remains → the follow-ups are visible only in the author's comment. #1117 is `blocked_by` #1052, which surfaces it in the DAG after merge, limiting the harm.
- Severity: INFORMATIONAL (the PR body does not ship; the follow-ups exist and are discoverable). Origin: INTRODUCED (stale since the issues were filed). Intentionality: NO. Disclosure: DISCLOSED in the author's PR comment.
- Disposition: FOLLOW_UP. Proposed repair (PR_BODY): change the line to "Follow-on work is filed as issues: #1116 (F-4), #1117 (F-5, R-3)".
- Decision relevance: none for the merge gate.

No other findings in the delta.

## Coverage limits

- One Rust JSON Schema implementation (jsonschema-rs 0.64, draft-07) for the matrix; Ajv 8.20.0 only for the default-insertion question.
- No full workspace preflight or CI observation at cc534ef0; the author's gate claims are REPORTED.
- CLI per-flag refusal and the `#[serde(default)]` mutation not re-executed (unchanged code; round-1 evidence).
- External consumers of the `$id` and any copy published at that URL not examined.
- Issue contents judged from the front-office snapshots, not live GitHub.

## Next checks

- Front office: adjudicate H-F-1's disposition; if REQUIRED_REPAIR, check the replacement sentence against runs/ajv_defaults.out.
- Optional: add R-3's README sentence and R-4's witness-count guard to #1117's Acceptance (H-C-21, H-C-22).

## Local ID map

H-C-1…H-C-28 claims; H-F-1 (CHANGELOG default-insertion statement), H-F-2 (stale follow-on checklist line). Prior findings F-1…F-5 keep their global IDs.
