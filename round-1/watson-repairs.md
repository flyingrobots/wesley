# Watson: recall (Repair Menu and probe triage)

Case: bs-wesley-1107-r1. Phase: recall, continuing the same context as the first deposition. Plain voice.
Target: flyingrobots/wesley PR #1107, base 4a9b8a91c79142d504bec45305dccf5e326c4072, head 7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3.

## Basis

- **Author identity.** I wrote the first deposition. It is frozen at `CASE/evidence/front_office/WATSON_FIRST.frozen.md` and is byte-identical to `CASE/WATSON_FIRST.md` (checked with `cmp`). I have not edited either file.
- **Read for this phase:**
  - `CASE/case-papers/CASE_FILE.md`: findings F-1 to F-4 and rulings RU-1 to RU-4.
  - `CASE/HOLMES.md`, and `CASE/MORIARTY.md` in full.
  - The directory listings of `CASE/evidence/holmes/` and `CASE/evidence/moriarty/`, including the mutant records and patches by name.
  - At head (`CASE/copy`):
    - `AGENTS.md`, the "Working" section.
    - `docs/testing-standard.md`: the Wesley profile with Table 1 and "What is not a test here", rules 1 to 4, and rule 18.
    - `crates/wesley-core/tests/generated_json_artifacts.rs`: the helpers at lines 16-171 and the test `schema_family_declares_supported_draft_boundary` at lines 207-248.
    - The `jsonschema` dev-dependency lines in the `wesley-core` and `wesley-bin` `Cargo.toml` files.
- **Not read:** the contents of individual probe output files, beyond what the two testimonies quote.
- **Ran:** no probes and no tests. Every repair below is PROPOSED and none is validated.
- **Repair IDs** are provisional W-R-n; probe dispositions are W-P-n.

## Position on the provisional rulings

### RU-1 (F-1 is REQUIRED_REPAIR)

I agree with the disposition, on a narrower basis, and I disagree with the repair and the acceptance check that F-1's next_check implies.

**The rule-4 basis does not hold.**
- Rule 4 says an assertion that survives deletion of its own subject is not a test. The new test makes three assertions:
  - the omitted fixture is valid;
  - `requiresNetwork: true` is invalid;
  - `requiresAmbientFilesystem: true` is invalid.
- Each assertion's subject is the validation outcome. The mutations that delete those subjects were killed:
  - `required` restored: Moriarty `schema-requires-ambient-again`, and Holmes's RED replay;
  - `const` removed: Holmes `tree-noconst`, and Moriarty `schema-network-allows-true`.
- No assertion in the test reads `default`, so the `default` mutants do not delete any assertion's subject. They show a missing assertion, not a vacuous one.
- For the validator the repository runs, `jsonschema` 0.64 in draft-07 mode, removing `default` is an equivalent mutant: the validation outcome does not change. Rule 4's third trap applies: "Equivalent mutants are a tax, not a finding. Do not assert on incidental behavior to kill one."

**The rule-3 basis holds.**
- Rule 3 says to name a test as a sentence about behavior, and that "needing 'and' in a name means two tests".
- The test body checks two promises: omitted flags are accepted, and `true` is refused.
- Its name, `..._default_to_false_in_schema`, states a third thing: that the schema says the default is `false`. The body never checks that keyword.
- `docs/testing-standard.md` is binding through the acceptance criteria, so this is a recorded-contract violation (clause (a) of the adverse-consequence rule). The violation is LOW, and its repair is cheap.

**The removal-of-`default` mutant should not have to go red.** F-1's `next_check` says "rerun both default mutants; each must go red naming the default". I recommend dropping that requirement for the removal mutant, for two reasons:
- Killing it means asserting that the file contains `"default": false`.
- That assertion executes nothing; it restates the source. See the weighing below.

The `default: true` mutant is different. It makes the schema contradict itself (`const: false` alongside `default: true`). An executed check can kill it without reading the keyword as text; see W-R-4.

### Weighing Holmes's two repair options for F-1

**Option A: assert on the parsed schema that each flag's `default` equals `false`.**

For:
- Table 1 lists "the JSON Schemas in `schemas/`" as a contract boundary, so the schema is a legitimate test subject.
- The assertion reads parsed JSON data, not a string in Markdown or source text.
- The same file already harvests structure from every parsed schema. `schema_family_declares_supported_draft_boundary` (lines 207-248) walks `$ref`s across all `schemas/*.json` and reports a witness count. So "parse a schema and assert on its structure" has precedent here.

Against:
- AGENTS.md says "A test executes something and checks what happened."
- Table 1 says a test "enters through one of these and asserts on what comes out of it". For a schema, what comes out is a validation outcome, or, for a consumer that collects annotations, the annotation the validator reports.
- Comparing the stored literal with the same literal executes nothing. It fails exactly when someone edits the line, and it can stay green when the behavior is wrong: for example, a `default` that the matching `const` contradicts would still pass a check written for the old literal.
- That is the "change detector" that rule 1 says the standard prevents. It is also close to rule 18's last deletion criterion: "it searches documentation, configuration, or source text".
- The `$ref` precedent differs in kind. It checks a property of the whole schema family (references resolve, and do not cross drafts), not that a literal equals itself.

My reading: option A is not forbidden word for word, but it goes against the standard's intent. The front office should not require it.

**Option B: rename or split the test so the name states what it checks.**
- It removes the rule-3 violation fully.
- It costs minutes and adds no assertion that could be mistaken for a test.
- It leaves the `default` annotation without a test. That is acceptable: no consumer in the repository reads the annotation (Moriarty M-A-6), and Wesley's own validator ignores it.

**Option C (mine): an executed, harvested check that every `default` in every schema satisfies its own subschema.**
- It executes the validator, so it is not a text check.
- It follows rule 2, harvesting a universal with a witness count.
- It kills `default: true` beside `const: false`, and any other `default` that would make a default-filling consumer (such as Ajv `useDefaults`) insert an invalid value.
- It does not kill removal of `default`, which is equivalent for validation (see above).
- It reaches beyond #1052, so I place it as FOLLOW_UP.

**Recommendation:** option B as the required repair (W-R-1); option C as a follow-up (W-R-4); option A not adopted.

### RU-2, RU-3, RU-4

- **RU-2 (F-2 FOLLOW_UP).** I agree.
  - My W-F-1 stays a hypothesis: no consumer in the repository reads the flags after validation (Moriarty M-A-6), and external consumers are unknown.
  - The text fact in W-F-2 is confirmed, but the wrong-action chain needs a validator that holds the old copy of the schema, which no one has identified.
  - The repair is one or two sentences. The user may choose to fold it into this change; that does not change the disposition.
- **RU-3.** I agree. Both investigators' archived stale-binary runs are excluded from every conclusion. W-P-12 gives them a destination.
- **RU-4.** I agree with the acceptance reading, with one adjustment. The "tests demonstrate the contract" row should read "default annotation untested by design (equivalent mutant for the repository's validator)", not "default not tested (F-1)". The test-name problem stays under F-1.

## Repair Menu

Ordered by impact and decision necessity, then by yield per effort.

### W-R-1: Split the new schema test so that each name states the behavior it checks

| Field | Value |
| --- | --- |
| Finding IDs | F-1 (rule-3 basis) |
| Type | TEST |
| Audience | Maintainers who read test names and failure output; future reviewers of the descriptor schema |
| Disposition | REQUIRED_REPAIR |
| Scope | THIS_CHANGE |
| Dependencies | None. W-R-5 updates the PR body to match. |
| Effort | 10 to 20 minutes. This assumes the existing helpers `read_json`, `assert_schema_valid` and `assert_schema_invalid` are reused unchanged. |
| Validation | PROPOSED. Not implemented or run. |

**Concrete edit.** In `crates/wesley-core/tests/generated_json_artifacts.rs`, replace `target_descriptor_omitted_capability_flags_default_to_false_in_schema` with two tests that keep the same fixture and assertions:
- `target_descriptor_schema_accepts_omitted_capability_flags`: the omitted fixture is schema-valid.
- `target_descriptor_schema_refuses_requested_capabilities`: copies of the fixture with `requiresNetwork: true` and with `requiresAmbientFilesystem: true` are each schema-invalid. This is one promise, "Wesley grants neither capability", made of two assertions; rule 3 allows several assertions that establish one promise.

**Rationale.**
- The current name claims the schema's `default` keyword is under test, and it is not.
- The body joins two promises that rule 3 says belong in two tests.
- A maintainer reading the name would believe the default is protected.
- Per the PR's own declared kind (Bug fix: adds a test), changing the PR's own new test before merge is still "adds a test". It does not edit an existing expectation.

**Acceptance check.** Each assertion must go red, naming itself, under a mutation that changes only what it reads. Run each mutation with a forced rebuild in a tree whose `Compiling` line names that tree (RU-3).
- Accepts-omitted test: `schema-requires-ambient-again` (restore `requiresAmbientFilesystem` to `required`) goes red. Also restore `requiresNetwork` to `required` and confirm red.
- Refuses-requested test: removing `const: false` from `requiresNetwork` (`schema-network-allows-true`) goes red, and the same mutation on `requiresAmbientFilesystem` goes red. The ambient variant is not yet executed by anyone in this case.
- The `default` mutants are expected to stay green under this repair. Record that expectation as an equivalent mutant (rule 4's third trap), not as a failure of the repair.

### W-R-2: CHANGELOG compatibility sentence

| Field | Value |
| --- | --- |
| Finding IDs | F-2 (from W-F-1 and W-F-2) |
| Type | CHANGELOG |
| Audience | Consumers of the published schema; external target authors who read only the CHANGELOG |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP (may be folded into THIS_CHANGE at the user's choice) |
| Dependencies | None |
| Effort | 5 to 10 minutes |
| Validation | PROPOSED |

**Concrete edit.** Append to the #1052 entry in `CHANGELOG.md` (Unreleased, Fixed) text such as:

> The schema keeps its `$id`, and a copy of it fetched before this release still rejects descriptors that omit either flag; writing both flags as `false` stays valid under both copies. JSON Schema validators do not insert `default`, so a tool that reads a validated descriptor treats a missing flag as `false`.

**Rationale.**
- The entry describes the behavior correctly but leaves out the two facts a schema consumer needs. The PR body states both: under "Failure modes", and implied under "Format and API compatibility".
- RU-2 found no wrong action established, so this is FOLLOW_UP.

**New claims to check in the replacement text.**
- "still rejects": the base schema rejected omission. Holmes H-C-7 and Moriarty M-A-1 executed this.
- "stays valid under both": explicit `false` is valid under base and head (Holmes H-C-3; Moriarty M-A-1, case 04).
- "validators do not insert `default`": this is draft-07 semantics (annotation only). It is true of `jsonschema` 0.64 as the repository uses it. Some validators can opt in to insertion (for example Ajv with `useDefaults`). The wording says "do not insert", not "cannot", and readers should keep that distinction.

**Acceptance check.** Each sentence maps to an executed result or a cited specification statement above.

### W-R-3: Hello target README, the same note for target authors

| Field | Value |
| --- | --- |
| Finding IDs | F-2 |
| Type | DOC |
| Audience | External target authors (the README is the only page that describes the flags; first deposition W-C-5) |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP (pairs with W-R-2) |
| Dependencies | Same wording as W-R-2 |
| Effort | 5 minutes |
| Validation | PROPOSED |

**Concrete edit.** After the new paragraph in `test/fixtures/external-targets/hello-wesley-target/README.md`, add: "This example writes both flags as `false`, which is also valid under earlier copies of the schema."

**Rationale.** The paragraph says the flags are optional while the example still writes them, and only the PR body explains why writing them is the portable choice.

**Acceptance check.** The sentence matches `target-descriptor.json` (both flags `false`) and the base/head validity results cited in W-R-2.

### W-R-4: Executed check that every schema `default` satisfies its own subschema

| Field | Value |
| --- | --- |
| Finding IDs | F-1 (the residual protection gap for the default value) |
| Type | TEST |
| Audience | Consumers who apply schema defaults; maintainers editing any schema in `schemas/` |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP (it covers every schema, not only #1052) |
| Dependencies | None; independent of W-R-1 |
| Effort | 1 to 2 hours |
| Validation | PROPOSED |

**Concrete edit.** Add a test to `crates/wesley-core/tests/generated_json_artifacts.rs`, for example `every_schema_default_satisfies_its_own_subschema`:
- For every file from `schema_file_paths()`, walk the parsed schema.
- For each subschema object that has a `default`, compile that subschema and validate the `default` value against it.
- Compile with the root's `definitions` carried along, because `command.args` (`default: []`) uses `items: {$ref: "#/definitions/noNulString"}`.
- Assert no errors, and print a witness count of the defaults checked, as `schema_family_declares_supported_draft_boundary` does.

**Effort assumptions.** The helper `inline_local_schema_refs` (line 108), or embedding the root `definitions`, is enough to resolve local references. If that fails, the effort rises.

**Rationale.**
- The check executes the validator on a value the schema publishes.
- It follows rule 2 (harvest universals, report a witness count) and uses the schema files as the Table 1 boundary.
- It kills `schema-network-default-true` and any similar self-contradictory default anywhere in `schemas/`.
- It does not restate literals.

**Acceptance check.**
- Green at head with a nonzero witness count. At least the two capability flags and `command.args` should be counted.
- Red under `schema-network-default-true` (Moriarty patch SHA-256 `5825da20…`), with a message naming the schema path and pointer.
- Green under removal of `default`, which is expected and equivalent.

**Limits.** Draft-07 places `default` on arbitrary subschemas, including under `definitions` and in `items` arrays. The walk must follow the same subschema rules that `collect_refs` already encodes, or it will miss defaults or treat non-schema values as schemas.

### W-R-5: PR body, scoped invariant and repaired test evidence

| Field | Value |
| --- | --- |
| Finding IDs | F-3; also F-1 (evidence for W-R-1) |
| Type | PR_BODY |
| Audience | The maintainer deciding the merge |
| Disposition | FOLLOW_UP for the F-3 wording. The test-evidence update follows W-R-1, because rule 4 requires the PR to say how each new load-bearing assertion was shown red. |
| Scope | THIS_CHANGE for the evidence update (dependency of W-R-1); FOLLOW_UP for the invariant wording |
| Dependencies | W-R-1 |
| Effort | 10 minutes |
| Validation | PROPOSED |

**Concrete edit.**
- Replace the first sentence of "Invariant affected" with: "For `capabilities.requiresNetwork` and `capabilities.requiresAmbientFilesystem`, a value is accepted by the published schema if and only if `target verify` accepts it: omitted or `false` is accepted; `true` or a non-boolean is refused."
- In "Tests added", list the two split tests from W-R-1 and the mutation that turned each red.
- Note that the `default` keyword is an annotation the repository's validator ignores, so removing it is an equivalent mutant.

**Rationale.**
- The current sentence is broader than what holds (Holmes H-C-16; Moriarty M-A-3).
- The proposed scoped sentence matches the executed matrices: 36 of 36 (Holmes H-C-4) and Moriarty cases 01-13.

**New claims to check.** "A non-boolean is refused" holds for null, 0 and `"false"` on both sides (Holmes `cli-matrix.txt`; Moriarty cases 07-09 and 11-13). The mechanisms differ (CLI parse error versus schema `const`); the sentence speaks only of acceptance.

**Acceptance check.** Each sentence maps to a cited executed result.

### W-R-6: File an issue for the integer and duplicate-key divergence between schema and verifier

| Field | Value |
| --- | --- |
| Finding IDs | F-4 |
| Type | CODE (the issue decides whether the eventual fix is in the schema, the verifier or the docs) |
| Audience | External target authors; maintainers of `target.rs` and the descriptor schema |
| Disposition | FOLLOW_UP |
| Scope | FOLLOW_UP (pre-existing; outside #1052, whose scope excludes unrelated changes) |
| Dependencies | None |
| Effort | 15 to 30 minutes to file. The fix itself is unestimated. |
| Validation | PROPOSED |

**Concrete edit.** File a `bad-code` issue in flyingrobots/wesley with:
- the two reproductions: `"timeoutMs": 30000.0`, and a repeated `requiresNetwork` key, `true` then `false`;
- the base controls showing the divergence is pre-existing;
- the question of which side owns the rule.

Draft-07 `"type": "integer"` admits `30000.0`, so a schema-side fix needs more than a type change. The duplicate-key case concerns parser behavior rather than the schema.

**Rationale.** This is the same class of disagreement as #1052, in other fields. Both sides refuse before execution, so it is LOW.

**Acceptance check.** The issue exists and links the archived probe inputs or reproduces them inline. Under user policy, filing a `bad-code` issue is permitted, but investigators in this case have no GitHub write authority, so filing belongs to the front office or the author.

### Not repaired

- **The README's exit-status claim.** Holmes (H-C-5, human mode) and Moriarty (M-A-2) each executed it, and both confirmed it. The open question in my first deposition is resolved, and no repair is needed.

## Probe triage

| ID | Probe and artifacts | Intended contract | Disposition | Rationale | Linked repairs | Remaining work |
| --- | --- | --- | --- | --- | --- | --- |
| W-P-1 | Holmes base-versus-head schema matrix, 36 flag combinations plus 2 fixtures (`tree-matrix`, `holmes_matrix_probe.rs`, `matrix.stdout`) | The new schema does not narrow the set of valid descriptors | ARCHIVE | It compares against a copied base schema that has no maintained meaning after merge. The universal claim rests on the source argument about `required` and `const`. | none | none |
| W-P-2 | Holmes CLI matrix on the same 36 descriptors (`cli-run/`, `cli-matrix.txt`) | Schema and CLI give the same outcome for the flags | ARCHIVE | The PR's paired tests already promote the minimal form of this contract: the omitted fixture is accepted by both, and `true` is refused by both (new schema test plus existing CLI denial test). The non-boolean rows exercise behavior that #1052 does not promise. A maintained schema-versus-CLI differential would cross two test crates. Both crates do have `jsonschema` 0.64 as a dev-dependency, so a `wesley-bin` test could validate and run in one place, but the cost exceeds the yield for this change. | W-R-5 cites it | none |
| W-P-3 | Holmes RED replay: base schema in the head tree (`tree-red`, `red-core.*`) | The new test is red on the unfixed schema | ARCHIVE | Rule-12 evidence for this PR. The maintained test is already the promoted form. | W-R-1 acceptance (restore `required`) | none |
| W-P-4 | Holmes `tree-noconst` and Moriarty `schema-network-allows-true` (rerun), both killed | `true` is refused by the schema | ARCHIVE | Calibration of an existing assertion, not a test in itself. Keep the patch and its SHA-256 (`9b6ff502…`) so the same name means the same patch in later rounds. | W-R-1 acceptance | Run the ambient variant during W-R-1 |
| W-P-5 | Holmes `tree-nodefault` (survived) and Moriarty `schema-network-default-true` (rerun, survived) | The schema publishes `default: false` | ARCHIVE | Removal is an equivalent mutant for the repository's validator. `default: true` is a real contradiction, which W-R-4 would kill. Neither belongs as a maintained test on its own. | W-R-4 acceptance (`5825da20…`), W-R-1 expected-green note | Rerun under W-R-4 |
| W-P-6 | Moriarty `schema-requires-ambient-again` (rerun, killed) | An omitted flag is accepted by the schema | ARCHIVE | Calibration; the new test detects it. | W-R-1 acceptance | none |
| W-P-7 | Moriarty `cli-ambient-serde-default-removed` (killed) | `target verify` treats an omitted flag as `false` | ARCHIVE | Calibration of the new CLI test. It corroborates the author's reported `requires_network` variant on the other field. The run is valid because `include_str!` inputs forced a rebuild (`Compiling wesley-bin` from its own scratch tree). | none | none |
| W-P-8 | Moriarty corpus and schema differential: 17 cases, `moriarty_probe.rs`, `schema-differential.tsv` | Valid(base) is a subset of valid(head) | ARCHIVE | Same reason as W-P-1. One validator, finite corpus. | none | none |
| W-P-9 | Moriarty CLI differential (`run_cli.sh`, `summarize_cli.py`, `cli-differential*.tsv`, `wesley-head` binary with SHA-256 `32130302…`) | Schema validity matches CLI acceptance; the README's exit status 2 | ARCHIVE | Same reason as W-P-2. The README exit claim is already covered by the existing CLI test's `Some(2)` assertion in JSON mode, and the human-mode result here is documentation evidence, not a maintained subject. | W-R-5 cites it | none |
| W-P-10 | Holmes float `timeoutMs` (`extra/`, `extra.stdout`) and Moriarty cases 16 and 17 with controls (`corpus-controls/`, `schema-controls.tsv`, `cli-controls.tsv`) | Schema and verifier agree outside the flags | ARCHIVE now. MINIMIZE_THEN_PROMOTE when F-4 is fixed. | These are reproduction inputs for W-R-6. Once an owner decides the rule, the single-field descriptors become that fix's RED tests. | W-R-6 | Attach to the issue |
| W-P-11 | Head test runs: Holmes `head-core.*`, `head-cli-target.*`, `restore-core.*`; Moriarty `head-tests.log`; the front-office pilot log | Tests pass at head | ARCHIVE | Run evidence, not probes to keep. Each has a `Compiling` line from its own tree. | none | none |
| W-P-12 | Faulty stale-binary runs: Holmes `faulty-shared-binary/`; Moriarty `mutant-run-schema-network-default-true`, `mutant-run-schema-requires-ambient-again`, `mutant-run-schema-network-allows-true` | none (faulty) | ARCHIVE as faulty probes | They tested another tree's schema through a reused binary, and establish nothing (RU-3). Keep them for the handling record. For later rounds of this series, give each mutant tree its own `CARGO_TARGET_DIR`, or touch the test source and check the `Compiling` path. | none | none |
| W-P-13 | Setup failures: Holmes `matrix.setup-failure-1.stderr`; Moriarty `schema-differential.cargo.setup-fail-1.log` (`-D missing-docs`) | none | ARCHIVE | Failed setup, neither RED nor GREEN. | none | none |

None of these is proposed as PROMOTE: the PR's two new tests already carry the contract, and W-R-1 only renames and splits one of them. No probe is proposed for RETAIN_IN_SPECIALIZED_SUITE. A schema-versus-CLI differential suite would be the candidate, but nothing in this case shows that its cost is justified.

## Path to READY, from these records

- **W-R-1, for F-1 (THIS_CHANGE).** This includes its acceptance check, with forced-rebuild mutations and the ambient `const` variant executed, plus the matching evidence lines in the PR body (part of W-R-5).
- Everything else is batched as follow-ups: W-R-2, W-R-3, W-R-4, the invariant wording in W-R-5, and W-R-6.
- **Alternative for F-1 instead of W-R-1.** The user could record an explicit acceptance of F-1. Reviewers cannot supply that acceptance.

## Limits

- No repair here has been implemented or run; every validation is PROPOSED.
- W-R-4's effort assumes local `$ref` resolution works with the existing helpers. I did not check this against `jsonschema` 0.64.
- My reading that option A runs against the testing standard is an interpretation of `docs/testing-standard.md` and AGENTS.md. The repository's maintainers may read Table 1 more broadly.
- I read the other roles' testimonies, and only the names of their evidence files, not the raw outputs. Where I cite an executed result, it is REPORTED to me by those testimonies.
