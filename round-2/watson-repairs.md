# Watson recall, round 2: Repair Menu and probe triage

Case: bs-wesley-1107-r2. Phase: recall (round 2), in the same context that wrote the first deposition. Plain voice.

## Basis and exposure

- **First deposition.** Frozen at `evidence/front_office/WATSON_FIRST.frozen.md`. I compared it with `CASE/WATSON_FIRST.md` using `diff`: they are identical. I have not edited either file.
- **Read for recall:**
  - `HOLMES.md`, `MORIARTY.md`, `BLIND_PASS.md`;
  - the provisional `case-papers/CASE_FILE.md` (F-1 to F-10, RU-1 to RU-5);
  - the Ajv outputs and scripts:
    - `evidence/holmes/ajv_defaults.cjs`
    - `evidence/holmes/runs/ajv_defaults.out`, sha256 `a8f131cd…c304`
    - `evidence/holmes/runs/ajv_defaults_default-true.out`, sha256 `50b6a8e7…ebfd`
    - `evidence/moriarty/ajv-probe/probe.cjs`
    - `evidence/moriarty/ajv-probe/ajv.out`, sha256 `04113fef…c019`
  - `evidence/moriarty/changelog-probe.log` (sha256 `47fc3223…3cf`) and its probe source;
  - the Moriarty mutant `console.log`.
- **Source checks I made myself:**
  - At the candidate, `jsonschema` is a `[dev-dependencies]` entry only, in `crates/wesley-bin/Cargo.toml` and `crates/wesley-core/Cargo.toml`.
  - `target.rs` reads the two flags with `#[serde(default)]` (lines 368-371).
  - `package.json` pins `"ajv": "8.20.0"`.
- **Ran:** no probes. I used read-only commands only: `cat`, `grep`, `shasum` and `diff`.
- **IDs.** Repairs are W-R-n and probe dispositions are W-P-n, pending global IDs from the front office.

## Position on the provisional rulings

**RU-2 (F-6 is REQUIRED_REPAIR): I agree, on clause (a) only.**
- In my first deposition (W-F-2) I graded the sentence INFORMATIONAL. That judgment was about reader action: no reader I could name would act wrongly, because the inserted value is `false`.
- That judgment still holds for clause (b). But two recorded acceptance criteria make a refuted factual claim in a shipped page a contract violation by itself:
  - "Docs and CHANGELOG match the behavior";
  - AGENTS.md's rule that claims come "from the code or from real command output".
- Two separate Ajv executions refute the sentence:
  - Holmes's run loads Ajv by absolute path and deletes `$schema`.
  - Moriarty's run uses `NODE_PATH`, keeps `$schema` and sets `allErrors`.
  - Both give the same insertion result.
- So the condition is CONFIRMED and clause (a) applies. LOW is the right severity.

**F-7 (my W-F-1) at INFORMATIONAL: I accept it, with one reservation.** My wrong-action chain was "a maintainer duplicates #1116, or holds the merge". That chain is a hypothesis: no one has been seen doing either. The issues do link back to the PR. The remaining fact is that the PR body's checklist states something false to the merging maintainer. That is a cheap fix, but it is not a merge obligation.

**F-9 withdrawal (RU-3): I agree.** "Tests added" in the PR body states each test's expected outcome and where it comes from.

**The blind pass's B-C-10(d): a note for the decision check.**
- The blind pass marked the CHANGELOG claim "validators do not insert it" as SUPPORTED by INFERENCE, from draft-07 semantics and jsonschema-rs.
- That basis was weaker than execution, and execution refutes it.
- The blind pass had only the Rust validator, so the miss is a coverage limit, not an error in its method. Any checker should still not count B-C-10(d) as corroboration.

**Recorded cause.** Round 1's proposed R-2 wording ("validators do not insert default") was PROPOSED and never checked against output. The author copied it faithfully. The wording below is built from the executed outputs only, and each clause is listed with its evidence.

## Repair Menu

Ordered by decision necessity, then by yield for the effort.

### W-R-1: Replace the CHANGELOG's default-insertion sentence (F-6)

| Field | Value |
| --- | --- |
| Finding IDs | F-6 (from H-F-1, M-F-1, W-F-2); it also closes the residue M-A-6 noted under F-2 |
| Type | CHANGELOG |
| Audience | Consumers of `schemas/wesley-target-descriptor-v1.schema.json`; external target authors who read release notes |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Dependencies | None |
| Effort | 5 to 10 minutes, plus rerunning the two Ajv probes if the author wants their own evidence |
| Validation | PROPOSED. Each clause has been checked against executed output from this case, listed below. The edit itself is not implemented or run. |

**Concrete edit.** In `CHANGELOG.md` line 70, under `## [Unreleased]` / `### Fixed`, the #1052 entry ends with this sentence:

> The `default` keyword is an annotation: JSON Schema validators do not insert it into the descriptor.

Replace that sentence with:

> The `default` keyword is an annotation, so a descriptor can omit either flag and still be valid; read a missing flag as `false`, as `target verify` does. A validator that fills in defaults adds them: Ajv 8.20.0 with `useDefaults: true` adds both flags as `false`, and the descriptor stays valid.

Leave the rest of the entry unchanged. Its `$id`, older-copy and explicit-`false` claims held in every execution this round (H-C-10 to H-C-12, M-A-4, B-C-10 (a) to (c)).

**Each factual claim in the replacement, against real output:**

| # | Clause | Evidence | Holds? |
| --- | --- | --- | --- |
| 1 | "`default` is an annotation" | draft-07 specification semantics (SOURCE). Consistent with every non-inserting run: jsonschema-rs takes `&Value` (`generated_json_artifacts.rs` L152/L168; `changelog-probe.log` line "after-validate requiresNetwork present: false"); Ajv with default options left `capabilities` unchanged (`ajv_defaults.out` line 1; `ajv.out` row 1). | Yes. This clause is kept from the shipped text and was not contested. |
| 2 | "a descriptor can omit either flag and still be valid" | Head schema: both omitted, network omitted and ambient omitted are each valid (`changelog-probe.log`, head rows; blind `differential.out`). Ajv 8.20.0 head schema, both omitted: `valid=true` (`ajv_defaults.out` line 1; `ajv.out` rows 1-2). | Yes. "Either" is covered by the single-omission rows (jsonschema-rs only; Ajv ran the both-omitted fixture only). |
| 3 | "read a missing flag as `false`, as `target verify` does" | `target.rs` L368-L371 `#[serde(default)]` on `bool`; `target_verify_accepts_descriptor_with_omitted_capability_defaults` passes (Holmes cli-target run, blind `head-cli.out`); the blind pass's mutant `cli-ambient-fs-defaults-true` is killed with an `ambient_filesystem_denied` diagnostic, which shows the CLI's default is what makes an omitted flag mean "not requested". | Yes |
| 4 | "Ajv 8.20.0 with `useDefaults: true` adds both flags as `false`" | `ajv_defaults.out` line 2: `capabilities` gains `"requiresNetwork":false,"requiresAmbientFilesystem":false`; `ajv.out` row 2: the same. | Yes. Two runs that differ in loading path, `$schema` handling and `allErrors`. |
| 5 | "and the descriptor stays valid" | `ajv_defaults.out` line 2 `valid=true`; `ajv.out` row 2 `valid`. | Yes |
| 6 | "A validator that fills in defaults adds them" | This is a definition, not a claim about any product, and clause 4 gives the one executed instance. | Yes, as a definition. See the caution below. |

**Cautions for the author and the checker:**
- **Keep the version as "8.20.0".** Only Ajv 8.20.0 was executed, from the repository's pinned dev dependency. "Ajv 8" or plain "Ajv" would claim versions nobody ran. If the author prefers a shorter form, they should run it against at least one more version first, or accept that it is unchecked.
- **Do not reintroduce a sentence about validators in general.** Examples: "validators do not insert it", or "validation does not insert it". That is the round-1 mistake. A narrower true form would be "jsonschema-rs and Ajv with default options leave the descriptor unchanged", which `changelog-probe.log` and line 1 of each Ajv output support. I left it out to keep the entry short: it names a dev-only Rust crate that schema consumers never see.
- **Do not adopt Holmes's example wording as written.** His example says "Wesley's validator does not" insert defaults. Wesley ships no JSON Schema validator: `jsonschema` is a dev-dependency used only by tests, and `target verify` deserializes with serde. A consumer could read "Wesley's validator" as a shipped component. The PR body's phrase "the repository's validator" is accurate, because it is about tests.
- **The flipped-default run does not bear on this wording.** `ajv_defaults_default-true.out` and `ajv.out` rows 5-6 concern F-5, a hypothetical future edit. The replacement says nothing about it.

**Rationale.** The current sentence is refuted by real output from the repository's own pinned validator (F-6). The replacement also states directly what M-A-6 found was only implied: a consumer must read absence as `false`. That was the outstanding part of round-1 F-2.

**Acceptance check.**
1. Read the merged sentence against lines 1-2 of `ajv_defaults.out` and rows 1-2 of `ajv.out`, and against the head rows of `changelog-probe.log`. Every clause must map to a row above.
2. No other line of the #1052 entry changes, except by an edit whose own claims are checked in the same way.
3. The decision check rechecks the final text, not this proposal. If the author rewords it, each new clause needs its own row of evidence.

### W-R-2: Make the PR body's follow-on line true and link the issues (F-7)

| Field | Value |
| --- | --- |
| Finding IDs | F-7 (W-F-1, H-F-2) |
| Type | PR_BODY |
| Audience | The maintainer deciding the merge |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP. It is cheap enough to do with W-R-1, but it is not a merge obligation. |
| Dependencies | None |
| Effort | 2 minutes |
| Validation | PROPOSED |

**Concrete edit.** In the PR body's Checklist, replace "Follow-on work is filed as issues (none identified)" with:

> Follow-on work is filed as issues: #1116 (schema and `target verify` still disagree on `timeoutMs: 30000.0` and duplicate keys) and #1117 (test that each schema `default` is valid against its subschema; README note on earlier schema copies).

Both issue numbers and descriptions match the snapshots `issue-1116.json` and `issue-1117.json`, retrieved 2026-12-10T03:07:03Z.

**Rationale.** The line is false at the candidate. The author's round-1 response also says the R-6 issue is unfiled, but #1116 exists. A maintainer working from the PR alone cannot find the follow-ups.

**Acceptance check.** The body names both issues, and no line in the body or the latest author comment says follow-ups are unfiled.

### W-R-3: Give #1117 acceptance items for both pieces of its scope (F-5; carries round-1 R-3)

| Field | Value |
| --- | --- |
| Finding IDs | F-5. It also covers round-1 F-2's README half (round-1 R-3), noted at H-C-21 and H-C-22. |
| Type | DOC (an issue edit; the record types have no ISSUE value) |
| Audience | Whoever implements and closes #1117; external target authors who read the hello target README |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP (on the issue, not the PR) |
| Dependencies | None. #1117 is already `blocked_by` #1052. |
| Effort | 5 minutes |
| Validation | PROPOSED |

**Concrete edit.** Add two items under #1117's Acceptance:
- "The new test prints how many `default` values it checked, and the count is at least 2 for the target descriptor schema, so a walker that finds nothing cannot pass." This is round-1 R-4's witness-count guard.
- "`test/fixtures/external-targets/hello-wesley-target/README.md` says that the example's explicit `false` flags are also valid under earlier copies of the schema." This is round-1 R-3.

Optionally, name the existing mutant `schema-network-default-flipped-true` (patch sha256 `7e176d7e…b327`, `evidence/moriarty/mutants/`) as the acceptance mutation. That gives "flipping `requiresNetwork`'s default to `true`" a fixed identity.

**Rationale.** Today the README sentence appears only in #1117's Scope. Its title and its single acceptance checkbox both concern the test, so the issue can be closed without the sentence (H-C-22). The guard against a walker that finds no defaults (a vacuous walker) is also missing (H-C-21).

**Claim to check in the edit.** The target descriptor schema at the candidate has three `default` keywords: lines 28 (`[]`, `command.args`), 62 and 67 (`false`). I found these with grep (SOURCE). "At least 2" is therefore a floor that a correct walker clears. The implementer should state the count the walker actually observes.

**Acceptance check.** #1117's Acceptance has three items, and each can be checked without reading its Scope.

### W-R-4: Hello target README sentence on earlier schema copies (round-1 R-3, F-2 residue)

| Field | Value |
| --- | --- |
| Finding IDs | F-2 (residue; F-2 is otherwise ACCEPTED as repaired) |
| Type | DOC |
| Audience | External target authors |
| Disposition | FOLLOW_UP. Tracked by #1117 once W-R-3 adds an acceptance item. |
| Scope | FOLLOW_UP |
| Dependencies | W-R-3 (so that it is tracked) |
| Effort | 5 minutes |
| Validation | PROPOSED. The claim is checked: under the base schema, `mainschema-hello` (Holmes) shows the explicit-`false` hello descriptor is valid, and the `both-false` row of `changelog-probe.log` agrees. |

**Concrete edit.** After line 5 of `test/fixtures/external-targets/hello-wesley-target/README.md`, add: "This example writes both flags as `false`, which is also valid under earlier copies of the schema."

**Rationale.** Round 1's reason still holds. Now that the CHANGELOG states the portability point, this only matters for authors who read the README and not the release notes.

**Acceptance check.** The sentence matches `target-descriptor.json` (both flags `false`) and the base-schema validity result above.

### W-R-5: Make the refuses test fail for its own reason (F-8)

| Field | Value |
| --- | --- |
| Finding IDs | F-8 (M-F-2) |
| Type | TEST |
| Audience | Maintainers reading `target_descriptor_schema_refuses_requested_capabilities` failures |
| Disposition | FOLLOW_UP. INFORMATIONAL; the suite as a whole catches the compound mutant. |
| Scope | FOLLOW_UP |
| Dependencies | None |
| Effort | 10 minutes |
| Validation | PROPOSED |

**Concrete edit.** In `crates/wesley-core/tests/generated_json_artifacts.rs`, inside `target_descriptor_schema_refuses_requested_capabilities`, build each `true` copy with the other flag set explicitly to `false`:
- `network_enabled["capabilities"]["requiresAmbientFilesystem"] = json!(false)`;
- `ambient_fs_enabled["capabilities"]["requiresNetwork"] = json!(false)`.

That way the only reason left for invalidity is the flag under test. The test keeps its name and its promise.

**Rationale.** With the change, an edit that makes the other flag required again can no longer make this test pass for the wrong reason (M-A-3). This is the cheaper of Moriarty's two options. The other option, matching the error text, would tie the test to the wording of jsonschema-rs's messages.

**Acceptance check.**
- Rerun Moriarty's compound mutant `schema-network-const-removed-ambient-required` (patch sha256 `95696cfb…dcc9f`). The refuses test now fails, with the network "unexpectedly satisfied" message.
- The six single mutants from M-A-2 keep their current kill pattern.
- The test still passes on `main`'s schema. Each copy now carries both flags, so `main`'s `required` list is satisfied and `const` alone refuses.

**Claim to check in the edit.** That the test passes on `main`'s schema after the change follows from the base schema's flag rules (B-C-10(c), and the base-schema rows of `changelog-probe.log`: `both-false` valid, `ambient-true` invalid). It has not been executed with the edited test.

### W-R-6: Fixture minimal pair (F-10)

| Field | Value |
| --- | --- |
| Finding IDs | F-10 (B-F-2) |
| Type | TEST |
| Audience | Maintainers investigating a red in the two tests that use the fixture |
| Disposition | Recommend ACCEPTED. Basis: detection is not lost, because every capability mutant was killed with a message naming the flag (B-A-6, B-A-7, M-A-2). The fixture mirrors the hello target without its optional fields, which suits an "omitted fields" example. FOLLOW_UP if the front office prefers. |
| Scope | FOLLOW_UP |
| Dependencies | If adopted, apply it before W-R-5, because both touch the same fixture's consumers. |
| Effort | 10 minutes, plus rerunning the schema and CLI mutants |
| Validation | PROPOSED |

**Concrete edit (only if not accepted).** Make `omitted_capabilities_target_descriptor.json` equal to `valid_target_descriptor.json` with only the two capability keys removed. If the author also wants an omitted-optional-fields example, add a separate fixture for it.

**Acceptance check.** A normalized JSON diff of the two fixtures shows only the two removed keys. All B-A and M-A-2 mutants keep their kill pattern.

### Not a repair: F-4

#1116 covers both cases with a test that runs both sides (H-C-18). It needs nothing from this change.

## Path to READY, as I read it

W-R-1 (F-6) is the only repair this decision needs. The decision check should verify the merged sentence against the executed Ajv and jsonschema-rs outputs, as W-R-1's acceptance check describes. W-R-2 to W-R-6 are batched follow-ups.

## Probe triage

None of this round's probes needs a new maintained test for this merge. The maintained contract tests already exist (the two split schema tests and the CLI omitted-defaults test). Most probes are calibration or claim checks, and they are archived as evidence. Three are kept as acceptance inputs for named follow-ups.

| ID | Probe (owner) | Intended contract | Disposition | Rationale and linked repairs |
| --- | --- | --- | --- | --- |
| W-P-1 | Holmes mutation matrix: `tree-mainschema`, `req-network`, `req-ambient`, `noconst-network`, `noconst-ambient`, `nodefault`, `default-true-network`, plus `head` and `head-full` controls (`evidence/holmes/runs/`, `run_matrix.sh`, `mutate.py`) | Each split test is red only under its own promise's mutation | ARCHIVE | Calibration of maintained tests that already express the contract. It reproduces the author's REPORTED table row for row (H-C-8), using the same method, so it is replication, not a different oracle. |
| W-P-2 | Moriarty single mutants: `schema-required-network-restored`, `schema-required-ambient-restored`, `schema-network-const-removed`, `schema-ambient-const-removed`, `schema-base-restored` (records `CASE/mutant-moriarty-r2-*.json`) | Same as W-P-1 | ARCHIVE | Independent fair copies through `run_mutant.py`, with Compiling lines checked. Kept as the baseline kill pattern for W-R-5's and W-R-6's acceptance checks. |
| W-P-3 | Moriarty `schema-network-default-flipped-true` (survived) and Holmes `default-true-network` | Published `default` values are valid against their own subschema (F-5) | ARCHIVE, kept as #1117's acceptance mutant | The contract belongs to #1117's future test (W-R-3). The mutant is the red input for that test. No maintained test exists yet. Promoting the mutant itself would not add one. |
| W-P-4 | Moriarty compound mutant `schema-network-const-removed-ambient-required` | The refuses test fails for its own reason (F-8) | ARCHIVE, kept as W-R-5's acceptance input | The mutant takes two edits, so it is not a regression shape worth maintaining. Its only use is to show that W-R-5 works. |
| W-P-5 | Holmes `ajv_defaults.cjs` and outputs; Moriarty `ajv-probe/probe.cjs` and `ajv.out` | What the shipped CHANGELOG may claim about default insertion (F-6); F-5's impact chain | ARCHIVE, kept as W-R-1's evidence | No repository code validates this schema with Ajv (M-F-1 grep; H-C-20). A maintained Ajv test would test a third-party option, not a Wesley contract. Its value is as the oracle for the CHANGELOG wording. If the author keeps "8.20.0" and later upgrades Ajv, the sentence becomes a claim to recheck, not a test failure. I note that rather than proposing a test. |
| W-P-6 | Moriarty `moriarty_r2_probe.rs` and `changelog-probe.log` (base vs head, five descriptors, jsonschema-rs) | CHANGELOG claims: older copy rejects omission; explicit `false` is portable | ARCHIVE | It supports W-R-1's clause 2, W-R-4, and the kept CHANGELOG clauses. A maintained version would need a vendored copy of the old schema. See W-P-7 for why that is not proposed here. |
| W-P-7 | Blind `B-A-1` differential: 121 flag combinations, base vs head schema (`probes/differential.out`) | "No previously valid descriptor becomes invalid" (acceptance criterion) | ARCHIVE | It establishes the criterion for this change, within one fixture body and one validator. A standing check that a published schema never narrows would be a wider repository improvement, with its own design choices (vendored old copies, a corpus). It is not a fix for any finding here, so I list it only as an idea for a `cool-idea` issue, not a repair. |
| W-P-8 | Blind mutants: `schema-at-base`, `schema-requires-capability-flags`, `schema-network-allows-true`, `schema-ambient-fs-allows-true`, `cli-requires-network-flag`, `cli-ambient-fs-defaults-true` | Schema and CLI default contracts | ARCHIVE | Third independent calibration. The two CLI mutants are this round's only executed calibration of the CLI test; the PR body's CLI mutation is a REPORTED "round 0" worktree run. |
| W-P-9 | Blind CLI probes `B-A-8`: `--human target verify` on seven variants (`probes/cli/`) | README line 5: per-flag denial codes and exit status 2 | ARCHIVE, with one note | Per-flag CLI refusal (network only, or filesystem only) is shown only by this probe and the round-1 matrix. The maintained CLI test sets both flags `true` together (H-C-16 limit). The README's "or" claim therefore has no maintained single-flag test. I do not propose promotion: the code path is unchanged by this PR (`check_capabilities` pushes each code independently), and no finding rests on it. If the front office wants it, it could be MINIMIZE_THEN_PROMOTE as two single-flag cases in `crates/wesley-bin/tests/cli/target.rs`. |
| W-P-10 | Blind clippy `B-A-10`; Holmes clippy and rustfmt (edition 2024) runs | Lint and format rules | ARCHIVE | One-off gate checks, covered by `cargo xtask preflight` in CI (REPORTED passing, RU-5). |
| W-P-11 | Holmes rustfmt run with `--edition 2021` | n/a | ARCHIVE as faulty setup | The workspace uses edition 2024. Holmes labels this run a setup error. It shows neither a pass nor a failure and supports no conclusion. |
| W-P-12 | Holmes `verify_copies.sh`; Moriarty `control-head.log`; blind archive identity check | Evidence identity | ARCHIVE | Case hygiene. |

**Handling notes for the probe record:**
- **Blind pass, CLI probes.** The `HOME` override made Cargo download the public crates.io index into scratch. This was an unplanned network fetch, but read-only. The blind pass also ran its mutants and head probes from one private target directory. Every Compiling line names its own tree, and the omitted-variant control tells head apart from the CLI mutants (B-A-8). I see no effect on validity. The header's "never share a target directory" rule is between roles, and this sharing was within one role.
- **No probe this round reused a stale binary.** Each role reports a Compiling line naming its own tree for every run.

## Limits

- The replacement wording is checked clause by clause against outputs executed in this case. It is not checked against any validator other than Ajv 8.20.0 and jsonschema-rs 0.64, or against any copy of the schema outside the repository's history.
- I ran nothing. Every EXECUTED reference above belongs to Holmes, Moriarty or the blind pass.
- I did not read the PR's other four comments, so W-R-2's premise that no comment links the issues rests on Holmes's statement and the front office's F-7 mechanism.
