> Public copy. One path on line 37 of the original reads `E/probes/cli/<scratch HOME>/.cargo` here; the original names the scratch directory literally, which the filer refuses as a home-like path. The original is retained in the case store (SHA-256 fc899420d7eb658c2c4f0ec4fcb1cabe74aa9cf4f84889920d69f4bd1a43cc85). The 76 MB cargo download and the source mirrors are withheld from the archive.

# Blind pass: bs-wesley-1107-r2-blind

This is one fresh blind code pass that applies both the Holmes brief and the Moriarty brief (combined Holmes and Moriarty). It contains claims, attempts, findings and limits. It gives no decision, no Repair Menu and no probe-graduation ruling.

- Case: `bs-wesley-1107-r2-blind`. Target: flyingrobots/wesley PR #1107.
- Base: `4a9b8a91c79142d504bec45305dccf5e326c4072`. Head: `cc534ef055ec2943859daf76975267b370be873e`.
- Written: 2026-12-10T03:13Z. Plain voice.
- `E` below means `CASE/evidence/blind_pass`.

## Reading and execution basis

I read these sources:

- Both packets (`blind-holmes.md`, `blind-moriarty.md`).
- `E/intended-behavior.md` and `E/full.diff`.
- `AGENTS.md`, all of `docs/testing-standard.md`, and the parts of `docs/rust-standard.md` that a grep found relevant (lints, unwrap/expect).
- At head: `crates/wesley-bin/src/target.rs`, the exit mapping in `crates/wesley-bin/src/parley/mod.rs`, `crates/wesley-bin/src/main.rs` (exit constants), `crates/wesley-bin/tests/cli/target.rs`, the helpers and descriptor tests in `crates/wesley-core/tests/generated_json_artifacts.rs`, both descriptor fixtures, the schema, the hello-target README and the CHANGELOG `[Unreleased]` section.
- Commit messages from `git log base..head`.
- The schema's history, from `git log 4a9b8a91… -- schemas/wesley-target-descriptor-v1.schema.json`. This log starts at the base commit, and its only earlier commit is `03534e38`.

I did not read any other file under CASE, any PR comment or body, any bot or review output, or any `baker-street/*` branch.

What I learned from commit messages: commits `76f339c1` and `cc534ef0` say that a Baker Street round 1 raised "F-1" (split the schema test by promise) and "F-2" (state compatibility in the CHANGELOG). The commit messages are part of the candidate, so this exposure is permitted. My judgments below rest on the code and on my own runs, not on those references.

### Identity checks (EXECUTED)

- `git archive` of the head, extracted to `E/head-archive`, is byte-identical to `CASE/blind-copy` (`diff -rq` printed nothing).
- `git diff base head` is byte-identical to `E/full.diff` (`cmp` succeeded). `full.diff` sha256: `e19f5ef0…94ca`.

### Execution controls

- Host: macOS, cargo 1.100.1 and rustc 1.100.1 (Homebrew).
- Isolation: scratch copies only (`E/tree-head`, `E/tree-clippy`, and the mutant fair copies under `E/mutant-runs/*/scratch`). There was no sandbox.
- Target directory: a private `CARGO_TARGET_DIR=E/target` with `CARGO_INCREMENTAL=0` and `--locked`. Before each run I touched the test file.
- Compiling lines: every recorded test run shows `Compiling wesley-core` or `Compiling wesley-bin` with the path of the tree that run used.
- Network: not blocked.
- Handling event: for the CLI probes I set `HOME` to a scratch directory. Cargo therefore used a fresh CARGO_HOME and downloaded crates.io index data and crates (76 MB) into `E/probes/cli/<scratch HOME>/.cargo`. These were read-only fetches from the public registry. Nothing was written outside the scratch directory, except parley receipts in `E/probes/cli/.parley-vous`, which is also scratch.
- Edits: no repository edits and no GitHub writes.
- Cleanup: none. All artifacts are retained.

### Evidence artifacts

| Artifact | sha256 (prefix) |
| --- | --- |
| `E/head-core.out`, `E/head-cli.out` (focused head runs) | `5d951ae2`, `d3896d54` |
| `E/full-core.out` (all 10 tests in `generated_json_artifacts`) | `7c01c67f` |
| `E/full-cli-target.out` (all 6 `target::` CLI tests) | `d945e3ed` |
| `E/clippy.out` (`cargo clippy --locked -p wesley-core -p wesley-bin --all-targets -- -D warnings`) | `99ad6a2e` |
| `E/probes/differential.out` (base and head schema differential) | `8f084335` |
| `E/probes/cli/runs.out` and `E/probes/cli/*.json` (human `target verify` probes) | `94787c39` |
| `E/mutants/*.json` and `*.patch` (mutant records) | see the attempts |
| `E/mutant-runs/<name>/{result.json,stdout.txt,stderr.txt}` (mutant results) | not hashed |
| `E/tree-head/crates/wesley-core/tests/blind_probe_schema_differential.rs` (probe source; not part of the candidate) | not hashed |

_Table 1. Evidence artifacts written by this pass, with SHA-256 prefixes where recorded._

### Head blob IDs cited

- `schemas/wesley-target-descriptor-v1.schema.json`: `68bc5d802c29216cc75e7498df18e5dbadf73520`
- `crates/wesley-bin/src/target.rs`: `6d04cfa0f79c00fd40dc05b3b577e89e5e8a5bc3`
- `crates/wesley-bin/src/parley/mod.rs`: `5e1b835a71eb5374c48466a8609b036cb0394828`
- `crates/wesley-bin/tests/cli/target.rs`: `266452db649926d15a70a2f022a58aba252f3b62`
- `crates/wesley-core/tests/generated_json_artifacts.rs`: `2d4b54a16f104d92524040c418b78d4e464304dd`
- `crates/wesley-bin/tests/fixtures/omitted_capabilities_target_descriptor.json`: `29449d8fe5822aee8e44bd217a886a3fc9c3dad4`
- `test/fixtures/external-targets/hello-wesley-target/README.md`: `399d53254278cda7073fd0d7092f6a81eb04d0d7`
- `CHANGELOG.md`: `711c4fcb84950de5baebce2b9fcbb3bfe952f035`

## Claims

**B-C-1.** At head, the descriptor schema and `target verify` agree that omitting `capabilities.requiresNetwork` or `capabilities.requiresAmbientFilesystem` means `false`.

- Source: issue #1052, the CHANGELOG and the README.
- Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
- Evidence:
  - The schema's `required` list is now `["inputs","outputs"]` (`repo:schemas/wesley-target-descriptor-v1.schema.json#L47@68bc5d80`).
  - The CLI fields carry `#[serde(default)]` on `bool` (`repo:crates/wesley-bin/src/target.rs#L368-L371@6d04cfa0`).
  - `target_descriptor_schema_accepts_omitted_capability_flags` and `target_verify_accepts_descriptor_with_omitted_capability_defaults` pass at head (`E/head-core.out`, `E/head-cli.out`).
  - A human probe on the omitted fixture printed `Target descriptor valid: hello-wesley-target` with exit 0 (`E/probes/cli/runs.out`).
- Limits: the schema's `default` is an annotation; acceptance comes from the removal from `required`. I checked one fixture shape plus the generated combinations in B-A-1.

**B-C-2.** The schema change only widens: no descriptor that was valid under the base schema is invalid under the head schema.

- Source: the acceptance criterion.
- Assessment: SUPPORTED within the tested space. Basis: SOURCE, EXECUTED, INFERENCE.
- Evidence and reasoning: the diff only removes two names from `required` and replaces `{ "const": false }` with `{ "type": "boolean", "const": false, "default": false }`. Under draft-07, `const: false` admits only JSON `false`, so adding `type: boolean` changes nothing and `default` does not affect validation.
- B-A-1 checked 121 combinations of the two flags (absent, false, true, 0, 1, 0.0, null, "false", [], {}, [false]) on the omitted fixture, using the `jsonschema` crate pinned in the lockfile. No combination was narrowed. Exactly three combinations were widened: both absent, network absent, and filesystem absent.
- Limits: this is one fixture body and one validator implementation. Other fields of the schema did not change (see the diff).

**B-C-3.** Explicit refusal is preserved: the schema rejects either flag set to `true`, and `target verify` reports `target.capability.network_denied` and/or `target.capability.ambient_filesystem_denied` and exits with status 2.

- Source: the acceptance criterion and the README line 5.
- Assessment: SUPPORTED. Basis: SOURCE, EXECUTED.
- Evidence:
  - The schema keeps `"const": false` (`#L59-L68@68bc5d80`).
  - `check_capabilities` pushes the two codes (`target.rs#L245-L261@6d04cfa0`).
  - Any nonzero status other than from `schema diff` is mapped to exit 2 (`repo:crates/wesley-bin/src/parley/mod.rs#L184-L201@5e1b835a`).
  - Probes: `both-true` reported both codes and exit 2; `net-true` reported only network and exit 2; `fs-true` reported only ambient-filesystem and exit 2 (`E/probes/cli/runs.out`).
  - `target_descriptor_schema_refuses_requested_capabilities` passes at head.

**B-C-4.** The schema and CLI also agree on non-boolean flag values.

- Source: my inference about the "consistent" requirement.
- Assessment: SUPPORTED for the values tried. Basis: EXECUTED.
- Evidence: `null`, `0` and `"false"` make the CLI fail with `failed to parse target descriptor …: invalid type …` and exit 2 (`E/probes/cli/runs.out`). The head schema rejects the same values (B-A-1).

**B-C-5.** The new schema tests are calibrated: each one fails when its promise is broken.

- Source: commit `76f339c1` message, which is REPORTED.
- Assessment: SUPPORTED. Basis: EXECUTED.
- Evidence: mutants `schema-at-base`, `schema-requires-capability-flags`, `schema-network-allows-true` and `schema-ambient-fs-allows-true` were all KILLED, each by the intended test with the intended message (B-A-2 to B-A-5).

**B-C-6.** The bug-fix test was observed red on the unfixed schema (testing standard rule 12).

- Source: commit `76f339c1`, REPORTED as "red against the schema on main".
- Assessment: SUPPORTED. Basis: EXECUTED, REPORTED.
- Evidence: with the head test files and the base schema bytes (mutant `schema-at-base`), `target_descriptor_schema_accepts_omitted_capability_flags` failed with `omitted-capability target descriptor fixture failed schemas/wesley-target-descriptor-v1.schema.json`. `refuses_requested_capabilities` passed.
- Limits: this is a reconstruction from the head test plus the base schema. It does not replay the author's historical run.

**B-C-7.** The new CLI test is calibrated against the CLI default.

- Assessment: SUPPORTED. Basis: EXECUTED.
- Evidence: mutant `cli-requires-network-flag` failed with `missing field requiresNetwork`. Mutant `cli-ambient-fs-defaults-true` failed through `assert_success`, and its output showed an `ambient_filesystem_denied` diagnostic (B-A-6 and B-A-7).
- Limits: the CLI test is green on base, because the CLI already defaulted the flags. It is a positive control for existing CLI behavior, not a bug-fix red. The issue's test plan asks for positive controls, so this is consistent.

**B-C-8.** The new tests follow AGENTS.md: they execute the CLI or a JSON Schema validator and assert on the result, and none searches documentation or source text.

- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: `E/full.diff` test hunks. The schema tests read fixture JSON and the schema as data to validate, not as text to search.

**B-C-9.** The change adds tests and edits no existing test or expectation, which matches the "bug fix" kind of testing standard rule 3.

- Assessment: SUPPORTED for the diff. Basis: SOURCE.
- Limits: the PR's declared kind is in the PR body, which I did not read. That part is UNRESOLVED.

**B-C-10.** The CHANGELOG statements hold:

- (a) the `$id` is unchanged;
- (b) an older copy of the schema rejects a descriptor that omits either flag;
- (c) writing both flags as `false` is valid under every copy;
- (d) `default` is an annotation that validators do not insert.

Assessment and evidence:

- (a) SUPPORTED by SOURCE: the diff does not touch `$id`.
- (b) SUPPORTED by EXECUTED: the base schema rejects the three omission combinations (B-A-1).
- (c) SUPPORTED by EXECUTED and SOURCE. The base schema accepts `false/false` (B-A-1). The schema has exactly one earlier version, `03534e38`, and its flag rules match base: `required` includes both flags and both are `{ "const": false }`. "Every copy" therefore covers both published versions.
- (d) SUPPORTED by INFERENCE from JSON Schema draft-07 semantics. `assert_schema_valid` uses `iter_errors` and never mutates the instance.

The entry sits under `## [Unreleased]` / `### Fixed`.

**B-C-11.** The hello-target README paragraph matches the behavior: both flags are optional with a `false` default in the schema and in `target verify`; the schema rejects `true`; verify reports the named codes and exits with status 2; and the schema link resolves.

- Assessment: SUPPORTED. Basis: EXECUTED, SOURCE.
- Evidence: B-C-1 and B-C-3 probes, the parley exit mapping, and a `test -f` of the relative link.
- Limits: "default to `false` … in the descriptor schema" is true as an annotation. The CHANGELOG, not the README, explains that validators do not insert it.

**B-C-12.** The touched crates pass `cargo clippy --all-targets -- -D warnings`, and the full affected suites pass at head.

- Assessment: SUPPORTED for `-p wesley-core -p wesley-bin`. Basis: EXECUTED.
- Evidence: `E/clippy.out` (exit 0); `E/full-core.out` (10 of 10 passed, including the draft-boundary and reference tests); `E/full-cli-target.out` (6 of 6 passed).
- Limits: I did not run `cargo xtask preflight`, the workspace-wide clippy, the other workspaces' tests, `legacy-preflight` or the docs checks.

**B-C-13.** No other documentation or code in the tree states that the two flags are required.

- Assessment: SUPPORTED. Basis: SOURCE.
- Evidence: a grep of the head tree for `requiresNetwork`, `requires_network`, `requiresAmbientFilesystem`, the two denial codes and `target-descriptor` finds only the schema, the CLI, tests, fixtures, the README and the CHANGELOG. `docs/cli.md` and `help.rs` do not mention the flags. No other copy of the schema exists in the tree.

## Attempts

Each attempt below lists its hypothesis, method and oracle, outcome, the findings it supports, and its artifacts and limits.

**B-A-1.** The head schema narrows some previously valid descriptor through the added `type: boolean`, or a non-boolean value slips through either schema.

- Method: a probe test, not part of the candidate. It compiles the base schema (from `git show base:…`) and the head schema with the locked `jsonschema` crate. It then validates the omitted fixture over the 11×11 value grid for the two flags.
- Oracle: base-valid implies head-valid.
- Outcome: NOT_REPRODUCED. There were 0 narrowed combinations out of 121, and the widened set was exactly the three omission combinations.
- Findings: none.
- Artifacts: `E/probes/differential.out` and the probe source.
- Limits: one fixture body and one validator implementation.

**B-A-2.** Mutant `schema-at-base`: the omitted-flags schema test does not detect the original bug.

- Patch: `E/mutants/schema-at-base.patch` (sha256 `d882cab7…fa42`), which reverts the schema file to its base bytes.
- Command: `touch …/generated_json_artifacts.rs && cargo test --locked -p wesley-core --test generated_json_artifacts target_descriptor_schema`.
- Expected red: the `accepts_omitted` test fails.
- Outcome: FAILED; I recorded it as KILLED. The intended test failed with "omitted-capability target descriptor fixture failed …". The `refuses` test passed. Compiling named the mutant scratch tree.
- Findings: none.

**B-A-3.** Mutant `schema-requires-capability-flags` (sha256 `ad9f4952…1aa8`): restoring only the `required` entries goes undetected.

- Outcome: FAILED; I recorded it as KILLED by `accepts_omitted_capability_flags`.
- Findings: none.

**B-A-4.** Mutant `schema-network-allows-true` (sha256 `01e08a81…4d92`): dropping `"const": false` from `requiresNetwork` goes undetected.

- Outcome: FAILED; I recorded it as KILLED by `refuses_requested_capabilities` with "target descriptor requesting network capability unexpectedly satisfied …". The `accepts` test passed.
- Findings: none.

**B-A-5.** Mutant `schema-ambient-fs-allows-true` (sha256 `4d2fe0a2…aa5`): the same as B-A-4 for `requiresAmbientFilesystem`.

- Outcome: FAILED; I recorded it as KILLED with "…requesting ambient filesystem capability unexpectedly satisfied …". The second assertion is therefore reached and is effective independently of the first.
- Findings: none.

**B-A-6.** Mutant `cli-requires-network-flag` (sha256 `329887b2…c66f`): removing the CLI default for `requiresNetwork` goes undetected.

- Outcome: FAILED; I recorded it as KILLED by `target_verify_accepts_descriptor_with_omitted_capability_defaults`, with "missing field `requiresNetwork`". The other 5 target tests passed.
- Findings: none.

**B-A-7.** Mutant `cli-ambient-fs-defaults-true` (sha256 `1384de54…c1c4`): a CLI default of `true` for `requiresAmbientFilesystem` goes undetected.

- Outcome: FAILED; I recorded it as KILLED. The same test failed at `assert_success`, and its output included the denial diagnostic.
- Findings: none.

**B-A-8.** README and CHANGELOG claims about exit status and codes do not match real CLI output.

- Method: I ran `cargo run -p wesley-bin --bin wesley -- --human target verify <file>` from `tree-head` on seven variants (omitted, both-true, net-true, fs-true, net-null, net-zero, net-string).
- Oracle: the README line 5 and the code paths.
- Control: the omitted variant succeeds. Head behavior is distinguishable from the B-A-6 and B-A-7 mutant builds, which shared the target directory, because the omitted variant would fail under either mutant.
- Outcome: NOT_REPRODUCED. All the claims held.
- Findings: none.
- Artifacts: `E/probes/cli/`.

**B-A-9.** A schema consumer that previously relied on the flags being present now misbehaves.

- Method: SOURCE and INFERENCE. No in-tree consumer reads the flags except the CLI, which defaults them. For external readers:
  - a reader that grants on a truthy flag sees `undefined` and grants nothing;
  - a reader that requires `=== false` refuses an omitted flag, which fails closed;
  - a consumer that generates types from the schema would see `bool` become optional, which is a source-level change for that consumer.
- The CHANGELOG discloses that `default` is not inserted and that the `$id` is unchanged.
- Outcome: NOT_REPRODUCED as a defect, with an INFORMATIONAL note only.
- Findings: none.
- Limits: external consumers are unknown and none was exercised.

**B-A-10.** Clippy rejects new test code, for example the `.unwrap()` in the CLI test under workspace `unwrap_used`.

- Method: `cargo clippy --locked -p wesley-core -p wesley-bin --all-targets -- -D warnings` in `tree-clippy`.
- Outcome: NOT_REPRODUCED (exit 0).
- Findings: none.
- Artifacts: `E/clippy.out`.
- Limits: two packages, not the whole workspace.

**B-A-11.** The PR body states each new assertion's oracle (testing standard rule 6) and its change kind (rule 3).

- Outcome: NOT_ATTEMPTED. The blindness rules exclude the PR body.
- Findings: B-F-1.

## Findings

**B-F-1.** The new assertions do not state their oracle in the test code.

- Related: testing standard rule 6 ("Every assertion names its oracle"), which binds new assertions. The acceptance criterion requires `docs/testing-standard.md` to hold.
- Status: HYPOTHESIS. Basis: SOURCE.
- Evidence: the three new tests in `E/full.diff` carry no oracle statement. In the repository, `crates/wesley-bin/tests/cli/cli_canon.rs` line 3 shows the in-code form (`//! Oracle (Testing Standard rule 6): …`). Rule 6 does not say the statement must live in code, and the PR body, where it may be, was outside my view.
- Impact: if the statement is absent everywhere, a reviewer cannot tell from the suite that a red in these tests means the specified contract (issue #1052 and the published schema) was broken, rather than a change detection.
- Severity: LOW, because the oracle is easy to infer (a specified oracle from #1052 and the schema text).
- Prevalence: the 3 new tests. Most inherited tests in the same files also lack an oracle statement, according to the ledger.
- Origin: INTRODUCED, for the new tests.
- Intentionality: UNKNOWN. Disclosure: UNKNOWN (the PR body was not seen).
- Disposition: INVESTIGATE (read the PR body).
- Decision relevance: this concerns the "repository rules hold" criterion. It does not establish a defect until the PR body is checked.
- Next check: look for an oracle sentence for each new test in the PR body or commit messages. The commit messages for `e010b423` and `c306d9b5` are empty, and `76f339c1` describes the red and green results but not the oracle class.

**B-F-2.** The omitted-capability fixture is not a minimal pair with `valid_target_descriptor.json`.

- Related: testing standard rule 4 ("Prefer a mutation that changes only what the assertion reads") and rule 18 (a failure investigation starts from the name).
- Status: CONFIRMED. Basis: SOURCE, EXECUTED (a normalized JSON diff of the two fixtures).
- Evidence: besides omitting both flags, the fixture also omits `command.args` and drops the `wesley.schema-operations/v1` input. If the CLI default for `args` were removed, `target_verify_accepts_descriptor_with_omitted_capability_defaults` would fail too, under a name that points at capability flags.
- Impact: such a regression would be misattributed for a moment. Detection is not lost: the B-A-6 and B-A-7 mutants were killed with clear messages.
- Severity: INFORMATIONAL. No contract is violated and no audience would act wrongly.
- Prevalence: one fixture and the two tests that use it.
- Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNKNOWN.
- Disposition: FOLLOW_UP (optional), or ACCEPTED on the ground that the fixture mirrors the hello target minus its optional fields.
- Decision relevance: none. This does not prevent the scoped decision.
- Next check: none needed.

I found no CONFIRMED finding with an adverse consequence against the acceptance criteria.

## Coverage limits and untried vectors

- I did not run `cargo xtask preflight` (workspace clippy, every workspace test), `legacy-preflight`, `docs-check`, `docs-replay` or link checks. My only link check was one `test -f`.
- I did not read the PR body or comments, so the declared change kind and the author's rule-4 and rule-12 statements remain REPORTED only through commit messages.
- I checked schema validation with one implementation, the locked Rust `jsonschema` crate, not with Ajv or Python `jsonschema`.
- I did not exercise external consumers of the schema or tools that generate types from it.
- Mutant runs shared `E/target` with the head runs. Each run's Compiling line named its own scratch tree, and every behavior I observed matched the code that tree contained, so I see no stale-binary effect.
- I did not review `docs/rust-standard.md` in full: I grepped it and checked lint compliance by running clippy.
- The `HOME` override in the CLI probes caused unplanned public registry downloads into scratch. It did not affect validity.
