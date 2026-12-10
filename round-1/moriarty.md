# Moriarty testimony: bs-wesley-1107-r1

Role: Moriarty (initial inquiry). Plain voice. Case `bs-wesley-1107-r1`, pull request flyingrobots/wesley#1107, base `4a9b8a91c79142d504bec45305dccf5e326c4072`, head `7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3`.

This testimony contains attempts, findings and limits only. It gives no case verdict, no Repair Menu and no probe-graduation decisions.

## What I read, ran and already knew

- Read: the role packet; `CASE/evidence/front_office/pr.diff`; the PR snapshot (`pr-1107-snapshot.json`) and issue (`issue-1052.json`); at head (`CASE/copy`), `crates/wesley-bin/src/target.rs`, `crates/wesley-bin/tests/cli/target.rs`, the schema, the test helpers and the existing descriptor tests in `crates/wesley-core/tests/generated_json_artifacts.rs`, `CHANGELOG.md` around the entry, the hello target README, and grep results for every reference to the two flags and to the descriptor schema; parts of `docs/testing-standard.md`.
- Not read: `CASE/HOLMES.md`, `CASE/WATSON*.md`, and the `evidence/holmes` and `evidence/watson` directories. One exception is set out under "Handling event H-1": a `strings` call on a shared test binary showed the path of a Holmes tree. I did not open that tree.
- Already knew: general JSON Schema draft-07 semantics (`default` is an annotation only, and `const` compares by JSON equality).

## Execution and isolation basis

- Host: macOS. No sandbox beyond scratch directories. Network: none used. Credentials were not otherwise protected.
- Toolchain: cargo 1.100.1 (3acc79c0c 2026-11-05) and rustc 1.100.1 (20ddd0171 2026-11-25), both Homebrew. Python ~/.local/bin/python3.13 was used only for corpus generation and summaries. No Python `jsonschema` is installed under 3.13 or 3.9, so schema validation used the repository's locked Rust `jsonschema` 0.64.0 in draft-07 mode.
- Private copy: `CASE/evidence/moriarty/tree-diff`, a copy of `CASE/copy` with one added test file, `crates/wesley-core/tests/moriarty_probe.rs`. `CASE/copy`, `CASE/base-copy` and the repository checkout were not modified. I ran `cargo build` with the working directory inside `CASE/copy`; the outputs went to `CASE/target`.
- Shared target `CASE/target`, with `CARGO_INCREMENTAL=0` and `--locked`.
- Mutant records sit at the case root as `CASE/mutant-moriarty-*.json`, because the runner treats the record's directory as the case directory. Their outputs are in `CASE/evidence/moriarty/mutant-run-*` and `mutant-rerun-*`.
- Nothing was deleted. Digests are in `CASE/evidence/moriarty/SHA256SUMS`.
- Repository objects at head (git blob IDs):
  - `schemas/wesley-target-descriptor-v1.schema.json`: `68bc5d802c29216cc75e7498df18e5dbadf73520` (base: `5aa2a7ca9bb6daa7436d9f4092a45e0716b0ade3`)
  - `crates/wesley-bin/src/target.rs`: `6d04cfa0f79c00fd40dc05b3b577e89e5e8a5bc3`
  - `crates/wesley-core/tests/generated_json_artifacts.rs`: `52616faec014ad8f621ea21883ba7ce84830884e`
  - `crates/wesley-bin/tests/cli/target.rs`: `266452db649926d15a70a2f022a58aba252f3b62`
  - `test/fixtures/external-targets/hello-wesley-target/README.md`: `399d53254278cda7073fd0d7092f6a81eb04d0d7`
- Schema inputs were checked byte-for-byte against `git show` of base and head: both matched (`cmp`).

## Handling event H-1: stale shared test binary (process hazard for the case)

My first runs of the schema mutants (`evidence/moriarty/mutant-run-schema-*`) are faulty probes, and I have archived them. Cargo did not rebuild the `generated_json_artifacts` test binary in the runner's fair copy. The output says "Finished ... in 0.05s", with no `Compiling wesley-core` line.

`strings` on the reused binary (`CASE/target/debug/build/wesley-core/0328c50e7d175318/out/generated_json_artifacts-0328c50e7d175318`) showed that its compiled-in `CARGO_MANIFEST_DIR` was `CASE/evidence/holmes/tree-noconst/crates/wesley-core`. That test reads schema files through `env!("CARGO_MANIFEST_DIR")`, so those runs read another tree's schemas, not the mutated ones. All three schema mutants "PASSED" in that state.

My inferred mechanism: workspace members are hashed by relative path, and `git archive` exports carry old commit mtimes, so cargo's freshness check treats an existing binary as fresh.

Effect on the case:

- Any schema-file probe in `CASE/target` that does not force a rebuild may be testing a different tree.
- This applies to every role, including the front office's pilot log.
- Runtime-read inputs are exposed. Inputs compiled in with `include_str!` were rebuilt correctly in my CLI mutant: its log shows `Compiling wesley-bin (.../scratch/...)`.

I reran every schema mutant with `touch crates/wesley-core/tests/generated_json_artifacts.rs` before `cargo test`. Each rerun log shows `Compiling wesley-core v0.4.0-alpha.2 (.../mutant-rerun-<name>/scratch/crates/wesley-core)`.

A residual race remains: another role's build could overwrite the binary between compile and run. This is not product evidence.

## Attempts

### M-A-1: Does the head schema reject any descriptor the base schema accepted?

- **Hypothesis:** The head schema rejects some descriptor that the base schema accepted. This would break the acceptance criterion "No previously valid descriptor becomes invalid".
- **Method:** I generated an 18-case corpus (`make_corpus.py`) from the new omitted-capabilities fixture:
  - both flags omitted, or one of them omitted
  - both flags `false`
  - each flag `true`
  - `null`, `0`, `"false"`, `{}` and `[false]` values
  - `inputs` omitted, and empty `capabilities`
  - a float `timeoutMs`
  - duplicate `requiresNetwork` keys, in both orders

  `moriarty_probe.rs` validates each case with `jsonschema::draft7` against the base schema (`base-descriptor.schema.json`, equal to `git show base:...`) and against the head schema.
- **Oracle:** valid(base) must be a subset of valid(head). Removing members from `required` and adding `type: boolean` beside `const: false` should only widen the valid set.
- **Outcome: NOT_REPRODUCED.**
  - Every base-valid case (04) is head-valid.
  - Head newly accepts 01, 02 and 03 (omitted flags), plus 16 and 17. Cases 16 and 17 fail at base only because the flags are missing; see M-A-3.
  - Every non-boolean value (07–09, 11–13) fails at both base and head. Base already reported "false was expected", which confirms the PR body's statement that `type: boolean` adds no restriction.
- **Artifacts:** `evidence/moriarty/schema-differential.tsv` and `schema-differential.cargo.log`. The first compile failed under `-D missing-docs` and was preserved as `schema-differential.cargo.setup-fail-1.log`; I fixed it by turning the leading comment into a `//!` doc comment.
- **Limits:**
  - This is a finite corpus with one validator, jsonschema-rs 0.64, in draft-07 mode.
  - Other validators were not tried: Ajv, and Python `jsonschema`, which is unavailable here.
  - I relied on the source argument that removing entries from `required` cannot narrow validity under any conforming validator.

### M-A-2: Do the schema and `target verify` agree on the capability flags?

- **Hypothesis:** The head schema and `wesley target verify` still disagree on the capability flags, for example on omission, explicit `true`, or non-boolean values.
- **Method:**
  - I built the head binary from `CASE/copy` (`cargo build --locked -p wesley-bin --bin wesley`; the log shows `Compiling wesley-bin (.../copy/...)`).
  - I copied it to `evidence/moriarty/wesley-head`, SHA-256 `321303024db945c04e704346f89770996cbb3f02f09f702139073eeb9c098c85`.
  - `run_cli.sh` ran `target verify target-descriptor.json --json` and `--human target verify` on every corpus case. `summarize_cli.py` extracted exit codes and diagnostic codes.
- **Oracle:** For the capability flags, schema validity must match CLI acceptance. The README promises exit status 2 and the named denial codes for `true`.
- **Outcome: NOT_REPRODUCED for the flags.**

  | Case | Head schema | CLI result |
  | --- | --- | --- |
  | 01–04 (omitted or `false`) | valid | exit 0, no diagnostics |
  | 05 (`requiresNetwork: true`) | invalid | exit 2, `target.capability.network_denied` |
  | 06 and 10 (`requiresAmbientFilesystem: true`) | invalid | exit 2, `target.capability.ambient_filesystem_denied` |
  | 07–09, 11–13 (non-boolean) | invalid | exit 2, parse error "invalid type ... expected a boolean" |
  | 14 and 15 (`inputs` or `outputs` missing) | invalid (required) | exit 2, `input_missing` or `output_missing` |

  In 14 and 15, the CLI defaults the missing arrays to empty and then refuses. The outcome agrees with the schema; the mechanism differs.

  The README claim (`README.md#L5@399d5325`) that `target verify` "reports `target.capability.network_denied` or `target.capability.ambient_filesystem_denied` and exits with status 2" held in this run. This is notable because `const EXIT_FAILURE: u8 = 1` in `crates/wesley-bin/src/main.rs#L24`. The code path from 1 to 2 was not traced; I relied on observed behaviour, which agrees with the existing test's `Some(2)` assertion.
- **Artifacts:** `cli-differential.tsv` and `cli-differential.summary.tsv`.
- **Limits:**
  - Only the head binary was run; there was no base CLI run. The PR states that the verifier did not change, and the diff confirms that `target.rs` is untouched.
  - One build of the binary was tested.

### M-A-3: Does the README's "in both" alignment hold for whole descriptors?

- **Hypothesis:** The README's "in both" wording and the PR body's "Invariant affected" overstate the alignment. Some descriptors are still accepted by one side and refused by the other.
- **Method:** Corpus cases 16 (`"timeoutMs": 30000.0`) and 17 (`"requiresNetwork": true` followed by `"requiresNetwork": false`). The controls `c16` and `c17` add the same changes to a descriptor that has both flags present, and are run against base and head.
- **Outcome: CONFIRMED_FINDING (M-F-2), pre-existing.**
  - The head schema accepts both cases. The CLI refuses both, with exit 2: "invalid type: floating point `30000.0`, expected u64" and "duplicate field `requiresNetwork`".
  - The controls are valid under the base schema too (`schema-controls.tsv`), so these divergences already existed. This PR neither introduced nor widened them for descriptors with the flags present.
  - Under base, the omitted-flag forms 16 and 17 were schema-invalid only because the flags were missing. The PR makes those two forms schema-valid, which exposes the pre-existing divergence to more descriptors.
  - The duplicate-key result depends on the parser: serde_json `Value` keeps the last key, so the schema sees `false`. A first-wins consumer would see `true`. Wesley's own verifier refuses duplicates, so it is not deceived.
- **Artifacts:** `corpus-controls/`, `schema-controls.tsv` and `cli-controls.tsv`.
- **Limits:** One validator. The PR body's literal invariant is scoped to "capability diagnostics", and these cases produce parse errors, not capability diagnostics, so the literal sentence is not falsified by 16 or 17. Cases 07–13 do bear on that sentence: the schema rejects them while `target verify` reports no capability diagnostic, only a parse error. The sentence is therefore loose, though both sides refuse those inputs.

### M-A-4: Do the PR's tests detect the regressions they guard (mutation calibration at head)?

- **Hypothesis:** The new tests do not detect regressions in the contract they claim to guard.
- **Method:** Four named mutants, run with `run_mutant.py` against `~/git/wesley` at the head `7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3`. Schema mutants were rerun with a forced rebuild (see H-1).

| Mutant name | Patch SHA-256 | Command | Result | Reviewer reading |
| --- | --- | --- | --- | --- |
| `cli-ambient-serde-default-removed` | `126f430f7487ef6698f15fe60069c010e76fa210985d76539d819399f9ac5b07` | `cargo test --locked -p wesley-bin --test cli target_verify` | FAILED, exit 101: `target_verify_accepts_descriptor_with_omitted_capability_defaults` fails with "expected success, got Some(2) ... missing field `requiresAmbientFilesystem`" | KILLED (matches expected_red) |
| `schema-requires-ambient-again` | `876fa868a4ae877761056645e66be0741478e436afd9c4fe567cae80d3ba89d9` | touch, then `cargo test --locked -p wesley-core --test generated_json_artifacts` | FAILED, exit 101: the new schema test fails with "\"requiresAmbientFilesystem\" is a required property" | KILLED |
| `schema-network-allows-true` (removes `const: false` from `requiresNetwork`) | `9b6ff502b984df13d0a93b364b8db9e598ef84d425234903c2da93b6b2e7eb6b` | same | FAILED, exit 101: "target descriptor requesting network capability unexpectedly satisfied" | KILLED |
| `schema-network-default-true` (changes `"default": false` to `true` for `requiresNetwork`) | `5825da203f985972ff1968d1cb41fc4c9a9b335e9cbcbedb5ca1386da1a45203` | same | PASSED, exit 0; 9 tests pass; rebuild confirmed | SURVIVED (M-F-1) |

  The first, non-rebuilt runs of the three schema mutants all PASSED. Those runs are faulty probes (H-1) and are archived, not counted.

- **Outcome:** CONFIRMED_FINDING (M-F-1) for the surviving mutant. NOT_REPRODUCED for the other three: those tests do detect their mutations.
- **Artifacts:** `mutants/*.patch`, `CASE/mutant-moriarty-*.json` and `*.rerun.json`, `mutant-run-*` (the CLI run is valid; the schema runs are faulty), `mutant-rerun-*`, `mutant-runs.console.log` and `mutant-reruns.console.log`.
- **Limits:** This is mutation calibration at head, not a historical reproduction of the author's RED. The author's RED/GREEN record is REPORTED. M-A-1 independently shows that the base schema rejects the fixture with the two "required property" errors, which is the RED condition the PR body describes.

### M-A-5: Do the PR's tests pass at head when the build is forced fresh?

- **Method:** In `tree-diff`, I touched the test and source files and ran `cargo test --locked -p wesley-core --test generated_json_artifacts` and `cargo test --locked -p wesley-bin --test cli target_verify`. Both logs show `Compiling` from `tree-diff`.
- **Outcome:** Both passed: 9 of 9 and 6 of 6. That includes `target_descriptor_omitted_capability_flags_default_to_false_in_schema` and `target_verify_accepts_descriptor_with_omitted_capability_defaults`. No finding.
- **Artifact:** `head-tests.log`.
- **Limits:** Focused filters only; no workspace preflight. `tree-diff` also contains my probe test file, which compiles as a separate test target and does not affect these two.

### M-A-6: Do other consumers or copies of the schema now disagree? (source)

- **Method:** I grepped the head export for `requiresNetwork`, `requiresAmbientFilesystem`, `requires_network`, `requires_ambient`, `target-descriptor`, `target verify` and `network_denied`.
- **Outcome: NOT_REPRODUCED.**
  - The only consumers are `crates/wesley-bin/src/target.rs`, the tests and fixtures, the hello README, `CHANGELOG.md`, and the `docs/cli.md` and `help.rs` command listings. The listings do not describe descriptor fields.
  - I found no vendored copy of the schema, no generated types, and no schema digest pin.
  - The existing fixtures keep explicit `false`, which stays valid.
- **Limits:** Consumers outside the repository, such as anything fetching `https://wesley.dev/schemas/...`, were not examined. The PR body discloses that `$id` is unchanged.

### M-A-7: Is the CHANGELOG entry accurate? (source)

- **Outcome: NOT_REPRODUCED.** The entry at `CHANGELOG.md#L70` (head) sits under Unreleased › Fixed and matches the schema diff: both flags optional, `"default": false`, `const: false` kept. The other entries in that section are separated by blank lines, and this one follows the same form.

## Findings

### M-F-1: No test checks the schema's declared default of `false`

- **Related contract:** Acceptance (1), "match descriptor schema, target verifier and documented defaults". The README (`README.md#L5@399d5325`) and the CHANGELOG state that the schema default is `false`.
- **Status:** CONFIRMED. **Basis:** EXECUTED (mutant `schema-network-default-true` survived a forced rebuild) and SOURCE (no test reads the `default` keyword).
- **Evidence:** `evidence/moriarty/mutant-rerun-schema-network-default-true/result.json` (SHA-256 `1c68c823...`) and `stdout.txt` (`ca0da5f8...`).
- **Impact:**
  - Trigger: a later edit changes `"default"` for either flag to `true`, or removes it.
  - Affected: consumers of the published schema, and tools that apply defaults, such as Ajv with `useDefaults` or form generators.
  - Consequence: the schema's documented default diverges from `target verify` with no test failure. A default-inserting validator would then insert `true` and reject descriptors that omit the flag. That last effect is INFERENCE from Ajv's documented `useDefaults` behaviour and was not executed.
  - At head the value is correct, so this is a regression-protection gap, not a present defect.
- **Severity:** LOW. A minor gap in regression protection; no present misbehaviour.
- **Prevalence:** N/A at head. **Origin:** INTRODUCED: the PR adds the `default` keywords and the claim. **Intentionality:** UNKNOWN. **Disclosure:** UNDISCLOSED. The PR body's mutation section covers `const` and `#[serde(default)]` only.
- **Disposition (proposed):** FOLLOW_UP. No adverse consequence exists at head, so the finding fails the REQUIRED_REPAIR rule.
- **Decision relevance:** Bears on acceptance (1) only as future regression protection.
- **Next check:** If the front office wants a test of the annotation, it could assert `schema["properties"]["capabilities"]["properties"][flag]["default"] == false`. Check first whether the repository's AGENTS.md "no tests that search source for strings" rule permits reading a schema keyword. Reading the parsed schema as data is arguably executing the artifact, but that is a judgment for the front office.

### M-F-2: Some whole descriptors still pass the schema but fail `target verify` (outside the flags)

- **Related claims:** the README's "in both the descriptor schema and `target verify`" (scoped to the two flags, where it holds), and the PR body's "Invariant affected" sentence.
- **Status:** CONFIRMED that the divergence exists. **Basis:** EXECUTED (M-A-3 with controls).
- **Evidence:**
  - `schema-differential.tsv` rows 16 and 17, valid under the head schema.
  - `cli-differential.summary.tsv` rows 16 and 17: exit 2 with parse errors.
  - `schema-controls.tsv`: the same forms with the flags present are valid under base, so the divergence is pre-existing.
- **Impact:**
  - Trigger: an external target author writes `timeoutMs` as a float with zero fraction (for example `30000.0`), or repeats a key.
  - Affected: target authors who validate with the published schema.
  - Consequence: the schema passes, but `wesley target verify` refuses with a parse error. This is the same class of disagreement that #1052 reports, in other fields.
  - The duplicate-key form also means a first-wins JSON consumer could read `requiresNetwork: true` from a schema-valid document. Wesley's verifier refuses duplicates.
- **Severity:** LOW. Bounded friction; both sides refuse before execution.
- **Prevalence:** UNKNOWN.
- **Origin:** PRE_EXISTING. The PR exposes it slightly: forms 16 and 17 with the flags omitted were schema-invalid at base for an unrelated reason.
- **Intentionality:** NO. **Disclosure:** UNDISCLOSED. The PR body's invariant sentence reads as broader than what holds; the README sentence is correctly scoped.
- **Disposition (proposed):** FOLLOW_UP. It is outside the issue's scope ("unrelated API and implementation changes" are out of scope).
- **Decision relevance:** Does not bear on the acceptance criteria, which concern the two flags.
- **Next check:** Decide whether the published schema should express "integer without fractional part" more strictly. Draft-07 cannot reject `30000.0` as a non-integer. Also decide whether duplicate keys need documenting.

## Faulty-probe corrections

- **`evidence/moriarty/mutant-run-schema-network-default-true`, `mutant-run-schema-requires-ambient-again` and `mutant-run-schema-network-allows-true`:** all three reported PASSED. They ran a stale test binary compiled from another role's tree (H-1). Archived; no conclusion is drawn from them. The valid results are the `mutant-rerun-*` runs.
- **First `moriarty_probe` compile:** failed under `-D missing-docs` (setup failure, log preserved). No conclusion was drawn from it.

## Limits and vectors not tried

- I used no second JSON Schema implementation (Ajv or Python `jsonschema`). I did not attempt to create a network venv.
- I did not trace `EXIT_FAILURE = 1` to the observed exit 2, through the Parley output layer or the `--human` path; I relied on observed behaviour.
- I did not test `cargo package` or isolated-crate use of the new wesley-core test. That test reads a fixture from the `wesley-bin` test directory, a cross-crate file dependency, which follows the existing pattern of reading `schemas/` and `test/fixtures/` relative to the repository root.
- No full workspace or preflight run. CI configuration was not examined.
- External consumers of the schema `$id` URL were not examined. Whether a published copy at `wesley.dev` is updated or versioned is UNKNOWN.
- I did not check whether the shared-target hazard (H-1) affected the front office's pilot log or other roles' evidence. I only note the mechanism.
