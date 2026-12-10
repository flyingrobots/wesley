# HOLMES testimony: bs-wesley-1107-r1

Role: Holmes (initial inquiry), standard tier, plain voice. Fresh subagent context. I did not read any other role's report or evidence directory.

Target: flyingrobots/wesley pull request #1107, base `4a9b8a91c79142d504bec45305dccf5e326c4072`, head `7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3`.

In this document, CASE means `$TMPDIR/…`.

## 1. Reading and execution basis

Read (source):

- Role packet `CASE/packets/holmes.md`.
- `CASE/evidence/front_office/pr.diff`, `pr-1107-snapshot.json` (PR body), `issue-1052.json`, `pilot-head-tests.log`.
- At head, from `CASE/copy`: `schemas/wesley-target-descriptor-v1.schema.json` (blob 68bc5d80), `crates/wesley-bin/src/target.rs` (blob 6d04cfa0, whole file), `crates/wesley-bin/src/main.rs` (exit constants, blob b77456b5), `crates/wesley-bin/src/parley/mod.rs` lines 165-330 (status-to-exit mapping, blob 5e1b835a), `crates/wesley-bin/tests/cli/target.rs` (blob 266452db), `crates/wesley-core/tests/generated_json_artifacts.rs` helpers and the new test (blob 52616fae), the new fixture (blob 29449d8f), `test/fixtures/external-targets/hello-wesley-target/README.md` (blob 399d5325), `CHANGELOG.md` (blob db8735bf), `AGENTS.md` (blob 45bf1c52), `docs/testing-standard.md` lines 60-130 and rule summaries (blob e16d84e4), `docs/cli.md` and `crates/wesley-bin/src/help.rs` (grep only).
- Base schema `CASE/base-copy/schemas/wesley-target-descriptor-v1.schema.json` (blob 5aa2a7ca).
- Repository-wide greps at head for `requiresNetwork`, `requiresAmbientFilesystem`, `ambient_filesystem`, `wesley-target-descriptor-v1`, and Markdown pages mentioning target descriptors.
- Git, read-only: `git log --graph base..head`, `git diff --stat base head`, `git rev-parse head:<path>` for blob IDs. I checked that `CASE/copy` matches the head tree byte for byte (sha256 of every file against `git show head:<path>`; no differences).

Executed (all under `CASE/evidence/holmes/`, shared `CARGO_TARGET_DIR=CASE/target`, `CARGO_INCREMENTAL=0`, `cargo test --locked`, rustc/cargo 1.100.1 Homebrew, macOS, no sandbox beyond scratch directories, no network use observed or needed):

| Probe | Tree | Command (filter) | Exit | Output |
| --- | --- | --- | --- | --- |
| Head core schema tests | `tree-headrun` (copy of head) | `-p wesley-core --test generated_json_artifacts` | 0, 9 passed | `head-core.*` |
| Head CLI target tests | `tree-headrun` | `-p wesley-bin --test cli target::` | 0, 6 passed | `head-cli-target.*` |
| RED replay: base schema in head tree | `tree-red` | `... target_descriptor_omitted` | 101, FAILED with `"requiresNetwork" is a required property`, `"requiresAmbientFilesystem" is a required property` | `red-core.*`, `tree-red.schema.diff` |
| Mutation: drop `"const": false` from `requiresNetwork` | `tree-noconst` | `... target_descriptor` | 101, FAILED `target descriptor requesting network capability unexpectedly satisfied` | `noconst-core.*`, `tree-noconst.schema.diff` |
| Mutation: drop both `"default": false` | `tree-nodefault` | `... target_descriptor` | 0, passed (mutant survives) | `nodefault-core.*`, `tree-nodefault.schema.diff` |
| Base vs head schema matrix (36 flag-value combinations, plus the two existing descriptors) | `tree-matrix` (head plus probe test `crates/wesley-core/tests/holmes_matrix_probe.rs` and the base schema copied in) | `-p wesley-core --test holmes_matrix_probe -- --nocapture` | 0 | `matrix.stdout`, descriptors in `matrix-descriptors/` |
| Head CLI on the same 36 descriptors | `cli-run/` (cwd), binary `CASE/target/debug/wesley` built from `CASE/copy`, sha256 321303024db945c04e704346f89770996cbb3f02f09f702139073eeb9c098c85 | `wesley target verify d.json --json` | see `cli-matrix.txt` | `cli-run/out-*.std*` |
| README exit-status claim in human mode | `cli-run/` | `wesley --human target verify d.json` (net=true; and omitted flags) | 2 and 0 | `cli-run/human-true.*` |
| Float `timeoutMs` (outside issue scope) | `tree-matrix` and `cli-run/` | `holmes_timeout_float`; `wesley --human target verify` | schema valid; CLI exit 2 parse error | `extra.stdout`, `extra/timeout-float.json` |

Digests of these outputs are in `CASE/evidence/holmes/SHA256SUMS`.

Faulty probe, archived (see Handling event E1): my first runs of the three mutation trees passed because cargo reused the test binary compiled in `tree-headrun`. Those outputs are kept in `CASE/evidence/holmes/faulty-shared-binary/` and establish nothing. The valid reruns above forced recompilation by touching the test source in each tree; each rerun's stderr shows `Compiling wesley-core ... (<that tree>/crates/wesley-core)`.

Setup failure, preserved: the first matrix build failed under the workspace `-D missing-docs` lint (`matrix.setup-failure-1.stderr`); fixed by making the probe's first comment a `//!` doc comment.

Not run: `cargo xtask preflight`; the full workspace; the author's CLI mutation (removing `#[serde(default)]`); the author's ambient-filesystem `const` mutation. Reasons in the claims below.

Prior knowledge: none of this repository beyond what is listed here.

## 2. Handling events

- E1 (shared target directory reuse). With the shared `CARGO_TARGET_DIR`, cargo treated a test binary compiled from one export tree as fresh for another tree with identical relative paths and older mtimes. The reused binary carries the first tree's `CARGO_MANIFEST_DIR`, so it reads that tree's schema. A mutation applied in a different tree is then silently not tested and the run passes. This matches the "Stale artifacts" trap in `docs/testing-standard.md` rule 4. After my mutation runs I rebuilt the shared `generated_json_artifacts` test binary from the unmutated `tree-headrun` (`restore-core.*`, 9 passed; `strings` on the binary shows only `evidence/holmes/tree-headrun/crates/wesley-core`). The shared `wesley` binary was built last from `CASE/copy` (unmutated head). The front office should check that other investigators' mutation or RED results show a `Compiling` line for their own tree; otherwise those results may be stale-binary artifacts. I did not run a mutated `wesley-bin` for this reason.
- No instructions inside the target evidence attempted to redirect this investigation.

## 3. Claims

| ID | Proposition (scope) | Source | Assessment | Basis | Evidence and reasoning | Limits |
| --- | --- | --- | --- | --- | --- | --- |
| H-C-1 | At head, `capabilities.required` is `["inputs","outputs"]`; `requiresNetwork` and `requiresAmbientFilesystem` each have `"type":"boolean"`, `"const":false`, `"default":false`. | PR body, CHANGELOG | SUPPORTED | SOURCE | repo:schemas/wesley-target-descriptor-v1.schema.json#L45-L70@68bc5d802c29216cc75e7498df18e5dbadf73520 | |
| H-C-2 | `wesley target verify` treats omitted flags as `false` and is unchanged by this PR. | PR body | SUPPORTED | SOURCE, EXECUTED | `#[serde(default)]` on both fields, repo:crates/wesley-bin/src/target.rs#L362-L372@6d04cfa0f79c00fd40dc05b3b577e89e5e8a5bc3; diff touches no `src/` file; CLI exit 0 for omitted/omitted, omitted/false, false/omitted (`cli-matrix.txt`). | |
| H-C-3 | No descriptor valid under the base schema is invalid under the head schema. | Acceptance criterion; PR body | SUPPORTED | SOURCE, INFERENCE, EXECUTED | The diff only removes two `required` entries, adds `type: boolean` (already implied by `const: false`), and adds `default` (an annotation in draft-07). Each change can only widen or keep the valid set. Matrix: no case with base valid and head invalid among 36 combinations; both existing descriptors valid under both (`matrix.stdout`). | Universal claim rests on source reasoning; execution covers the tested set only. |
| H-C-4 | Head schema and head CLI give the same accept/reject outcome for every combination of each flag in {absent, false, true, null, 0, "false"}. | Acceptance criterion "Schema and CLI agree on defaults" | SUPPORTED | EXECUTED | Head schema valid exactly for the four combinations of {absent, false}; CLI exit 0 exactly for those four, exit 2 for the other 32 (`matrix.stdout`, `cli-matrix.txt`). | Rejection mechanisms differ: CLI rejects non-boolean values as `input.invalid_json` parse errors, not capability diagnostics. Same outcome, different diagnostic. |
| H-C-5 | Explicit `true` is refused by both: schema invalid; CLI reports `target.capability.network_denied` / `target.capability.ambient_filesystem_denied` and exits 2, in `--json` and `--human` modes. | Issue acceptance (2); README; PR body | SUPPORTED | EXECUTED, SOURCE | `cli-matrix.txt` rows `net-true__*`, `*__fs-true`; `cli-run/human-true.*` exit 2. Exit 2 comes from parley mapping any nonzero `Ok` status to 2: repo:crates/wesley-bin/src/parley/mod.rs#L184-L201@5e1b835a71eb5374c48466a8609b036cb0394828 (`EXIT_FAILURE` itself is 1, repo:crates/wesley-bin/src/main.rs#L23-L24@b77456b593d7da4bb11895b0d9a007bd63e81d2a). | |
| H-C-6 | An omitted-field fixture was added and both new tests use it. | Issue acceptance (2) | SUPPORTED | SOURCE | New fixture omits both flags; referenced at repo:crates/wesley-bin/tests/cli/target.rs#L4-L5@266452db649926d15a70a2f022a58aba252f3b62 and repo:crates/wesley-core/tests/generated_json_artifacts.rs#L759-L784@52616faec014ad8f621ea21883ba7ce84830884e. | |
| H-C-7 | The new core test is red against the base schema with "required property" errors. | PR body (author RED evidence) | SUPPORTED | EXECUTED, REPORTED | `red-core.stdout`, exit 101, messages as the PR body reports. Corroborates the reported replay; it does not reproduce the historical commits `e010b423`/`c306d9b5`, which I did not run. | |
| H-C-8 | Removing `"const": false` from `requiresNetwork` turns the core test red. | PR body | SUPPORTED | EXECUTED | `noconst-core.stdout`, exit 101, `target descriptor requesting network capability unexpectedly satisfied`. The same mutation on `requiresAmbientFilesystem` is REPORTED only (NOT_ATTEMPTED; symmetric code, low value). | |
| H-C-9 | Removing `"default": false` from both flags turns some test red. | Implied by test name `..._default_to_false_in_schema` | REFUTED | EXECUTED | `nodefault-core.stdout`, exit 0. No test reads the `default` keyword. See H-F-1. | Filter covered the `target_descriptor` tests; the full `generated_json_artifacts` file has no other test touching this schema's `default` (source grep). |
| H-C-10 | The new CLI test is a positive control that was green before the fix; removing `#[serde(default)]` from `requires_network` turns it red. | PR body | First part SUPPORTED (SOURCE: no `src/` change, so base behavior equals head behavior, which passes). Second part UNRESOLVED | SOURCE; REPORTED | I did not run the CLI mutation because of E1: it would leave a mutated `wesley` binary in the shared target directory. | |
| H-C-11 | At head, `generated_json_artifacts` (9 tests) and the `target::` CLI tests (6) pass. | PR checklist | SUPPORTED | EXECUTED | `head-core.*`, `head-cli-target.*`, `restore-core.*`. | Focused filters only. |
| H-C-12 | The README sentence is accurate: flags optional, default `false` in schema and verifier; schema rejects `true`; verifier reports the two codes and exits 2. | Docs criterion | SUPPORTED | EXECUTED, SOURCE | H-C-1, H-C-2, H-C-5; human-mode command as the README writes it exits 2. | |
| H-C-13 | The CHANGELOG entry is accurate and sits under `## [Unreleased]` / `### Fixed`. | Docs criterion | SUPPORTED | SOURCE | repo:CHANGELOG.md#L68-L70@db8735bf5761bcbdd51b4ee56c974d3d0c0e685a | |
| H-C-14 | No other page makes a claim about these defaults that needs changing. | Docs criterion | SUPPORTED | SOURCE | Greps: only README, CHANGELOG, schema, tests, fixtures mention the flags; `docs/cli.md` and `help.rs` describe `target verify` without capability defaults. | Grep-bounded. |
| H-C-15 | `"type": "boolean"` excludes nothing that `"const": false` did not already exclude. | PR body | SUPPORTED | SOURCE, EXECUTED | `const: false` admits only `false`. Matrix: null, 0, "false" invalid under base and head alike. | |
| H-C-16 | PR body invariant: "A target descriptor is accepted by the published schema if and only if `target verify` reports no capability diagnostics for it." | PR body | REFUTED as literally stated; SUPPORTED when restricted to the accept/reject outcome for the two flags | SOURCE, EXECUTED | Counterexample by source: `timeoutMs: 0` is rejected by the schema while the CLI reports no capability diagnostic (it reports `target.execution.timeout_out_of_range`). Executed: `requiresNetwork: null` is schema-invalid and the CLI emits no capability diagnostic (parse error). See H-F-3. | |
| H-C-17 | The new tests execute something and check results; neither searches documentation or source for strings (AGENTS.md). | Acceptance criterion | SUPPORTED | SOURCE | Core test runs the JSON Schema validator on documents; CLI test runs the binary and parses its report. | |
| H-C-18 | `cargo xtask preflight` passes at head. | PR checklist | UNRESOLVED | REPORTED | Not run (budget: focused tests only). | |
| H-C-19 | The published-schema compatibility risk (older schema copies still reject omitted flags; `$id` unchanged) is disclosed. | PR body | SUPPORTED | SOURCE | PR body "Failure modes" and "Format and API compatibility". | Disclosure is in the PR body, not in the CHANGELOG entry. |

## 4. Findings

### H-F-1. The `default: false` annotation is untested, and the new core test's name claims it is

- Related claims: H-C-9, H-C-1; contract: `docs/testing-standard.md` rule 4 ("An assertion that survives the deletion of its own subject is not a test"; a test "fails if and only if a stated promise is broken, and whose failure names the promise") and rule 3 (a test's name is a sentence about behavior). Acceptance criterion names `docs/testing-standard.md` as binding.
- Status: CONFIRMED. Basis: EXECUTED (mutation `tree-nodefault`, exit 0), SOURCE (test body at repo:crates/wesley-core/tests/generated_json_artifacts.rs#L759-L784@52616faec014ad8f621ea21883ba7ce84830884e asserts only validity of the omitted fixture and invalidity of `true`).
- Impact: a later edit that removes `"default": false` from the published schema → consumers of `schemas/wesley-target-descriptor-v1.schema.json` that read `default` (documentation generators, editors, validators that fill defaults) and maintainers relying on the test name → the schema stops documenting the default that the README and CHANGELOG say it documents, and no test fails. The schema files are a listed contract boundary in `docs/testing-standard.md` Table 1, so this is not an equivalent mutant.
- Severity: LOW. Validation outcomes do not depend on `default`; only the documented default and the test's truthfulness are affected.
- Prevalence: one test, one keyword pair.
- Origin: INTRODUCED. Intentionality: UNKNOWN (PR body does not claim `default` is tested; it lists only `const` mutations). Disclosure: UNDISCLOSED to maintainers (the gap is not mentioned).
- Disposition: REQUIRED_REPAIR under the adverse-consequence rule (a): it violates a binding testing standard named in the acceptance criteria. The front office may weigh whether a misnamed test is a material violation; if not, FOLLOW_UP.
- Suggested repair (for the repair phase): either assert on the parsed schema document that both properties carry `default: false` (the schema is a contract output, read as JSON data, not a string search), or rename the test to the behavior it checks, for example `target_descriptor_schema_accepts_omitted_capability_flags_and_refuses_true` (split into two tests if "and" is unwanted under rule 3).
- Next check: rerun the `tree-nodefault` mutation after the repair; it should go red naming the default.

### H-F-2. Schema and verifier disagree on a float `timeoutMs` (outside this issue's scope)

- Related contract: the general schema/CLI agreement that #1052 states for capability flags. Not part of this PR's change.
- Status: CONFIRMED. Basis: EXECUTED. `extra/timeout-float.json` (`"timeoutMs": 30000.0`) is valid under the head schema (`extra.stdout`: `head_valid=true`); `wesley --human target verify` exits 2 with `invalid type: floating point 30000.0, expected u64`. Source: schema `"type": "integer"` (draft-07 integers admit `30000.0`) vs `timeout_ms: u64` at repo:crates/wesley-bin/src/target.rs#L357-L359@6d04cfa0f79c00fd40dc05b3b577e89e5e8a5bc3.
- Impact: an external target author writes `30000.0` → their descriptor passes the published schema but `target verify` refuses it → confusion and wasted work.
- Severity: LOW. Origin: PRE_EXISTING (the `execution` block is unchanged by the diff). Intentionality: UNKNOWN. Disclosure: UNDISCLOSED.
- Disposition: FOLLOW_UP. Decision relevance: does not bear on the merge gate; the PR neither introduced nor claimed to fix it.
- Next check: decide which side owns the contract (`"multipleOf"`-free integer vs accepting whole-number floats in the CLI) and file an issue. I did not search further for other non-capability divergences.

### H-F-3. The PR body's invariant is stated more broadly than it holds

- Related claim: H-C-16.
- Status: CONFIRMED. Basis: SOURCE, EXECUTED.
- Impact: PR body readers (maintainer) → could take the biconditional as a general schema/CLI equivalence → it is not one (H-F-2, H-C-16 counterexamples). The shipped CHANGELOG and README do not repeat it.
- Severity: INFORMATIONAL. Origin: INTRODUCED (PR text). Disclosure: N/A.
- Disposition: FOLLOW_UP (PR_BODY wording, for example "For the two capability flags, the schema accepts a value if and only if `target verify` accepts it").
- Decision relevance: none for the merge gate.

## 5. Acceptance criteria, as far as my evidence reaches

| Criterion | Status from this testimony |
| --- | --- |
| #1052 (1): schema, verifier and documented defaults match | Met for acceptance behavior (H-C-1 to H-C-4, H-C-12 to H-C-14). The documented `default` is untested (H-F-1). |
| #1052 (2): explicit refusal preserved; omitted-field fixture added | Met (H-C-5, H-C-6, H-C-8). |
| Schema and CLI agree on the two defaults | Met over the tested matrix (H-C-4). |
| No previously valid descriptor becomes invalid | Met (H-C-3). |
| Tests demonstrate the contract | RED replay and `const` mutation reproduced (H-C-7, H-C-8); `default` not demonstrated (H-F-1); CLI mutation REPORTED only (H-C-10). |
| Docs and CHANGELOG match behavior | Met (H-C-12, H-C-13, H-C-14). |
| AGENTS.md rules | No string-search tests (H-C-17). Testing-standard rule 4 issue: H-F-1. Preflight UNRESOLVED (H-C-18). |

## 6. Attempts

| ID | Hypothesis | Outcome | Artifacts |
| --- | --- | --- | --- |
| H-A-1 | Head schema rejects some base-valid descriptor | NOT_REPRODUCED (36 combinations + 2 fixtures) | `matrix.stdout`, `holmes_matrix_probe.rs` |
| H-A-2 | Head schema and CLI disagree on flag values | NOT_REPRODUCED (36/36 agree on outcome) | `matrix.stdout`, `cli-matrix.txt` |
| H-A-3 | New core test is not red on the unfixed schema | NOT_REPRODUCED (red as reported) | `red-core.*` |
| H-A-4 | New core test misses removal of `const` | NOT_REPRODUCED for `requiresNetwork` | `noconst-core.*` |
| H-A-5 | New core test misses removal of `default` | CONFIRMED_FINDING (H-F-1) | `nodefault-core.*` |
| H-A-6 | README exit-status claim is wrong because `EXIT_FAILURE` is 1 | NOT_REPRODUCED (parley maps to 2) | `cli-run/human-true.*` |
| H-A-7 | Non-capability schema/CLI divergence exists | CONFIRMED_FINDING (H-F-2), out of scope | `extra.*` |
| H-A-8 | Author's CLI `serde(default)` mutation | NOT_ATTEMPTED (E1 contamination risk) | none |
| H-A-0 | First mutation runs | INCONCLUSIVE: faulty probe, stale shared binary; archived | `faulty-shared-binary/` |

## 7. Probe dispositions (proposals)

- `holmes_matrix_probe.rs` matrix: ARCHIVE. It compares against a copied base schema, which has no maintained meaning after merge. A head-only version (every flag value accepted by the schema iff accepted by the CLI) could be RETAIN_IN_SPECIALIZED_SUITE, but crossing the `wesley-core` and `wesley-bin` test crates makes it costly; not proposed as required.
- `tree-nodefault` mutation: feeds the H-F-1 repair's acceptance check.
- Float `timeoutMs` probe: ARCHIVE; input for the H-F-2 follow-up issue.

## 8. Coverage limits

- Focused tests only; no `cargo xtask preflight`, no full workspace run, no CI log review.
- Matrix covers six values per flag; the no-regression claim beyond that rests on source reasoning about draft-07 keyword semantics.
- I did not review other schema consumers outside this repository, or how external tools treat `default`.
- Non-capability schema/CLI divergences were sampled once (float timeout), not surveyed.
- The merge commit `bd71cfc2` was not inspected separately; the case scope is the base..head diff and `merge_base` equals base.

## 9. Next checks suggested

1. Front office: confirm other investigators' mutation results were compiled from their own trees (E1).
2. After any H-F-1 repair, rerun the `default`-removal mutation and confirm it goes red.
3. Optionally run the author's `#[serde(default)]` CLI mutation in an isolated target directory.
