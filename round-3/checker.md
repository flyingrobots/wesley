# Decision check: case bs-wesley-pr1106-r3-retro

Draft checked: `papers/CASE_FILE.md`, case-input-sha256 `d866121fd7ae0d42338dd4929ea37b55955648d1385986a22e8501493b816489` (matches `case.json` and `papers/manifest.json`; recomputed).
Exact draft decision: **CHANGES_REQUIRED**, path to READY F-2 and F-3, retrospective on merged commit `dc4928fdcc1148c68827347b52df6a5600d79f5f`.

## Reviewer basis and prior exposure

- Basis: FRESH_AGENT. I took no part in the investigation and did not author the change or the case.
- Read: the checker packet; `papers/CASE_FILE.md`, `case.json`, `papers/ERRATA.md`, `papers/manifest.json`, `front_office/FINDINGS_PROVISIONAL.md`; all five testimonies in full; `front_office/change.diff` in full; the mutant patches and outputs under `moriarty/mutants/`; `blind/mutations.txt`, `blind/cli_head.txt`, `blind/cli/`, the two blind matrix outputs (cases A, B); Holmes runs 02, 03, 04 (P03, P06, P09, P13, P17, sweep lines); `front_office/emit-probe/` (inputs, outputs, receipts); `front_office/preflight-dc4928fd.log` (step lines, result counts, tail); issue snapshots 1040 and 1115; `front_office/pr-meta.json`; in the worktree at the head: `AGENTS.md`, `docs/testing-standard.md` (all rules and the ledger, checklist and positions), `docs/rust-standard.md` sections 9, 15 to 17, 22 to 28 and the ledger, `.github/pull_request_template.md`, `schema_roots.rs` L55-L200, `selection_coordinates.rs` L44-L90, `xtask/src/bench_ir.rs` L246-L258, and the cited documentation lines.
- Ran (EXECUTED by me): `cargo test -p wesley-core --test explicit_schema_roots` in the worktree at `dc4928fd` with the assigned target directory: exit 0, 9 passed; `git status --porcelain` empty before and after. `git -C ~/git/wesley diff --stat dc4928fd 713a6cd0` and a diff of `CHANGELOG.md` between the two (read-only). Nothing else was executed. Every other execution cited below is REPORTED by its investigator; I inspected its saved output (SOURCE inspection of a transcript).
- Prior exposure before forming the view below: `front_office/pr-meta.json` holds the pull request body. I read it as supplied evidence. It names a round-1 label ("Baker Street F-10") and a round-1 mutant name. The issue 1115 snapshot names round-1 findings F-6 and F-7 in one sentence. The Holmes report repeats that two commit messages name round-1 labels. I had read no round-1 report, no pull request comment and nothing on `origin/baker-street/pr-1106` when I wrote the next section.
- Not done: no mutants, no probes of my own, no CLI runs, no GitHub check-run query, no reading of PR #1104.

## View before consulting prior rounds

### Findings

| ID | Mechanism | Severity | Origin | Disposition | Evidence reopened |
| --- | --- | --- | --- | --- | --- |
| F-1 | HOLDS | HOLDS (LOW; the one finding where MODERATE is arguable, see below) | HOLDS (EXPOSED) | HOLDS (FOLLOW_UP) | Holmes P13: run 04 (base) `list: OK [Query:Query.q]`, compile and select OK; run 02 (head) `list: OK []`, both fail with the missing-root message. Moriarty case 23 at head the same, and `lower: OK`. `schema_roots.rs` L138-L147 at head. |
| F-2 | HOLDS | HOLDS (LOW) | HOLDS for the object-only rule; the last-wins behavior itself is unchanged from base, only its documentation is new | Result HOLDS (REQUIRED_REPAIR); the stated basis FAILS and needs an erratum | `moriarty/mutants/implicit-roots-accept-any-type-kind.patch`, `.out` (recompiled, 9 passed), `.exit` 0, `.full-core.exit` 0 with every result line ok; `root-binding-first-wins` the same; `blind/mutations.txt` m5 `EXIT=0`; blind matrix case A: base `select = Ok(["Query.ping"])`, head error. |
| F-3 | Counts HOLD; the causal clause FAILS as worded | HOLDS (LOW) | HOLDS (INTRODUCED) | HOLDS on rule 3; the rule 6 half is UNRESOLVED as a violation | Test file: `// Oracle` comments only at L295, L334, L393; names with "and" at L143, L195, L333. Holmes run 03 panics at L26, L75, L124, L262, L308. |
| F-4 | HOLDS | HOLDS (LOW, ruling RU-1 HOLDS) | HOLDS | HOLDS (FOLLOW_UP) | `schema_roots.rs` L123-L131, L78-L80, L167-L181; the only caller of `implicit_root_types` is L149; `is_declared` is used once, `selection_coordinates.rs` L71. Watson concurs with LOW in `WATSON_REPAIRS.md`. |
| F-5 | HOLDS | HOLDS (LOW) | HOLDS | HOLDS (FOLLOW_UP); labeling needs a small erratum | `blind/cli_head.txt`: `operation selections` `EXIT=2` with the new message. `CHANGELOG.md` L70, README L52, issue 1115 acceptance list. Holmes P03. Test L43-L54 against the doc comment at `selection_coordinates.rs` L48-L51. `front_office/emit-probe/implicit.rs` and `explicit.rs`. |
| F-6 | HOLDS | HOLDS (LOW) | HOLDS (PRE_EXISTING) | HOLDS (FOLLOW_UP) | Holmes P06, P09, P17: byte-identical output in runs 02 and 04. |
| F-7 | HOLDS | HOLDS for the benchmark and the three pages; see the consistency point for the capital-letter item | HOLDS | HOLDS, with that one item returned for a ruling | `xtask/src/bench_ir.rs` L252-L254; `schema_roots.rs` L111-L113; `docs/getting-started.md` L110; `docs/cli.md` L24, L173-L174; `docs/rust-standard.md` L175. |

_Table 1. Per-finding results. "Evidence reopened" lists the saved artifacts and source lines I read, not the testimony summaries._

### F-2: does it meet the adverse-consequence rule?

Yes, but not for the reason the draft gives.

- The draft cites testing standard rule 4. Rule 4 is about assertions that exist: "Break the thing an assertion protects, run it, and require it to go red". A surviving mutant shows that no assertion reads the object-only rule. It does not show an existing assertion that cannot fail. The same rule says "Never gate on a mutation score", and rule 11 says coverage is never an objective. Rule 4 does not support the obligation.
- The draft also restates the criterion as "tests would fail on a fault in the new behavior". The recorded words are "would fail on the unfixed code".
- The recorded contracts that do apply:
  - `docs/testing-standard.md`, Positions on contested questions, "Red first": "in Wesley, write the test first and watch it fail, for every kind of change". This is part of the binding profile.
  - `AGENTS.md`, Working: "Write the test first and watch it fail for the reason you expect."
  - Rule 12 and the rule 3 table, for a change that declares itself a bug fix: it "ships with a test observed red on the unfixed code".
  - The criterion as recorded. The unfixed code accepts a non-object type of a default name as an implicit root in selection resolution (blind case A at base: `select = Ok(["Query.ping"])` for `interface Query`). The head rejects it. No shipped test fails on the unfixed code for that difference. The CHANGELOG states the rule ("only to object types of those names").
- The pull request body agrees with this reading. Its "Tests added" table records a red observation or a mutation for every other rule and none for the object-only rule.

So clause (a) holds: a behavior this change introduced and documented has no test, against a binding rule that every change is written test first. The severity stays LOW. REQUIRED_REPAIR holds. The last-wins part is correctly left out: that behavior is the same at base, so no changed behavior went untested.

### F-3: does it meet the adverse-consequence rule?

Yes, on rule 3. The rule 6 half is not settled by the text.

- Rule 3 says: "Needing \"and\" in a name means two tests." Three new test names contain "and" (L143, L195, L333). `AGENTS.md` says new code complies from its first commit, and the fifth acceptance criterion requires the testing standard to hold for the new code. That is a recorded criterion, not a reviewer preference. Clause (a) holds.
- Rule 6 says: "State in one sentence where the expected value comes from." It does not say where. The pull request body says of the whole file: "The oracle is the GraphQL specification, sections 3.3.1 and 3.3.2." Holmes and the blind pass, who raised the rule 6 point, had not read the body. Three tests state an oracle in a comment and six do not. Only four Rust files in the repository carry an `// Oracle` comment at this head, so an in-file statement is not an established convention. Whether six tests "name no oracle" is a violation depends on whether the statement must live in the suite. The rule heading ("Every assertion names its oracle") and the ledger line ("Inherited tests do not name their oracles") suggest it must. I mark this half UNRESOLVED and leave the reading to the front office.
- The mechanism sentence says the three "and" names are why "the first failing assertion hides the compile and selection assertions behind it". That is not what the evidence shows. The stranded assertions seen in Holmes run 03 are in the omission tests (L9, L58, L107, L238), whose names have no "and". The "and" names are two controls and one pin. These are two separate observations.
- The draft does not say which part of F-3 is required. Watson (W-R-7) would have required only the oracle comments and called the renames optional. On my reading the firm violation is the reverse. The path to READY needs to state the required part.

### Consistency of RU-2 (returned for a ruling)

RU-2 makes a LOW finding REQUIRED_REPAIR because new code departs from a binding standard named in the fifth criterion. The same criterion names `docs/rust-standard.md`. The new diagnostic string begins with a capital, against section 9.5 ("Messages begin lowercase"), and the string is new in this change. The draft files that under F-7 as INFORMATIONAL and FOLLOW_UP. An INFORMATIONAL finding cannot be a required repair, so the grouping decides the outcome without a stated reason. The draft should either say why this departure is different (for example ACCEPTED: the three neighboring messages in the file are capitalized and the tests match the string exactly) or treat it as it treats F-3. This does not change the decision value. It may change the contents of the path to READY.

### F-1: does FOLLOW_UP hold?

Yes.

- Section 28 of the rust standard reads: "they mean what the schema says, or Wesley refuses. No silent fallback." The departure is that the parser accepts a `schema` definition with no root block. Base and head both accept it. Base then fell back to the default names without saying so; head reads it as binding nothing. Neither refuses. The departure from section 28 is not introduced by this change; the change moved its consequence. EXPOSED is the right origin.
- No recorded acceptance criterion fails: the criterion on the specification is scoped to valid schemas, and the CHANGELOG sentence "Implicit defaults apply only when no `schema` definition is present" is true of this document.
- Clause (b) is arguable (a CLI user gets an empty listing with success). The front office weighed that and recorded Watson's dissent in RU-3. A required repair is permitted by the rule, not compelled.
- Two limits on the draft's wording. First, "flyingrobots/wesley#1115 ... would turn this into an error" is INFERENCE. Issue 1115 does not name this document form, and its acceptance speaks of lowering, while `list_schema_operations_sdl` does not lower (Moriarty M-F-5). Second, the effect on `wesley schema operations` and `wesley emit` for this document was never executed (Holmes next check 2 is still open); it is INFERENCE from the call sites.

### Is any finding under-rated?

No finding reaches MODERATE on the evidence.

- F-1 is the closest. If triggered, the listing is empty with a success status and, by inference, `emit` writes no operation bindings, for a document that listed operations before. It stays LOW in my view because the document is outside the grammar, the fix for the user is to add the root block that the grammar already requires, compile and selection fail with a message that names the cause, and the CLI effect is not executed. Holmes and Moriarty each rated it LOW on their own. It is the only finding where this change made behavior worse for an input that worked before, so if the owner wants one finding tracked on its own rather than in a batch, it is this one.
- F-4 at LOW holds. The pull request body tells the PR #1104 author directly that rebinding is a known gap that graphql-js rejects, so the rustdoc is not that reader's only source.
- F-5 at LOW holds. The emitted-code change is the stated purpose of the fix; the gap is that the CHANGELOG does not spell it out.
- F-2, F-3, F-6: LOW holds. F-7: INFORMATIONAL holds for the benchmark and the pre-existing pages.

### F-5: is the base inference labeled correctly?

Mostly.

- The notes say the probe is "EXECUTED at the head only" and that the base half is "INFERENCE from base treating Mutation as a root". That is correct, and the inference is sound: the emitter crates are not in the diff, `emit` takes its roots from `list_schema_operations_sdl`, and three base runs show base listing `Mutation` fields for this schema shape.
- Two places overstate it. The `basis` list of F-5 is `SOURCE, EXECUTED` and should add INFERENCE. The F-7 note says W-F-5 "was resolved by a front-office probe"; half of it was. Watson's recall kept the emit sentence at INVESTIGATE pending a base run, and that run was not made.
- The probe has no saved command line or exit file. The receipts under `emit-probe/.parley-vous/receipts/` record the arguments and `"status":0` for both runs, which supports "both exit 0". Which binary ran is not recorded.
- Only `emit rust` was run. `emit typescript` and the two `le-binary` emitters were not. The coverage limits should say so.

### Material reassurances

| ID | Reassurance | Result | Evidence |
| --- | --- | --- | --- |
| RA-1 | "no defect found in root resolution for valid schemas" | HOLDS as scoped | Three finite probes (18, 30 and 30 cases) and a 47-fixture sweep with identical base and head listings (I diffed the `SWEEP` lines of Holmes runs 02 and 04: identical). It is a statement about what was found, not that none exists. I found no counterexample by reading `schema_roots.rs`. |
| RA-2 | "cargo xtask preflight exit 0 at dc4928fd" | HOLDS | The log ends `exit=0`; steps: fmt, workspace Clippy, workspace tests, lean Clippy and tests, doc examples, CLI reference check; 77 `test result: ok` lines and no `FAILED`. The log paths are in the worktree, whose HEAD is `dc4928fd`. The log carries no commit stamp of its own. |
| RA-2b | "prettier check exit 0; 10 of 10 GitHub check runs success" | UNRESOLVED (not rechecked) | No saved artifact for either. REPORTED by the front office. Not decision-critical given RA-2. |
| RA-3 | "origin/main moved to 713a6cd0, whose diff from dc4928fd touches none of the four changed files, so every finding applies unchanged there" | The premise FAILS as worded; the conclusion HOLDS | `git diff --stat dc4928fd 713a6cd0` lists `CHANGELOG.md` (2 lines), which is one of the four changed files. PR #1107 added an entry above the #1040 entry and removed a blank line. The #1040 entry is byte-identical and moved from L70 to L71. `crates/wesley-core/README.md`, `schema_roots.rs`, `explicit_schema_roots.rs`, `docs/`, `xtask/`, `crates/wesley-bin/src` and `AGENTS.md` are untouched. The header note ("does not touch those source or test files") is correct; the case note is not. `origin/main` is `713a6cd0`. |

_Table 2. Reassurances and what supports them._

### Probe dispositions

| ID | Result | Note |
| --- | --- | --- |
| P-1 | HOLDS (ARCHIVE, PROPOSED) | The matrices assert nothing and have no oracle of their own. |
| P-2 | HOLDS (PROMOTE, PROPOSED, not validated) | Correctly labeled as not validated. No mutant has been shown to kill the equivalence probe. |
| P-3 | HOLDS (ARCHIVE) | Calibration for the F-2 test, not a historical reproduction. |
| P-4 | HOLDS (ARCHIVE) | Evidence only. |
| P-5 | HOLDS (ARCHIVE) | The faulty probe is archived. I read the patch: the added condition `&& root_types.query.is_none()` drops any subscription binding once a query root is bound, so the all-declared control kills it at L217. It says nothing about extension-declared subscriptions. |
| P-6 | HOLDS (MINIMIZE_THEN_PROMOTE, PROPOSED) | The duplication check is still open. |
| P-7 | HOLDS (ARCHIVE) | See the F-5 labeling notes. |

_Table 3. Probe dispositions. None is claimed as validated, and none is needed for the decision._

Record-keeping points, none decision-critical:

- E-1 lacks the timestamp, reason and evidence fields the records ask for.
- Moriarty's note that "whether a shipped test pins a subscription bound by `extend schema` remains unestablished" is not carried into the coverage limits.
- Holmes and Moriarty each have a mutant named `implicit-roots-ignore-type-extensions` with different bytes (one deletes the match arm, one turns it into `continue`). The records require one name to identify one patch within a series. The two faults mean the same thing.
- `coverage_matrix` is empty. I could not check whether stateful code review applies; that reference is not in my packet.

### New claims in the proposed repairs

- W-R-1 (the F-2 repair) proposes the oracle comment "GraphQL October 2021 section 3.3.1 requires root operation types to be Object types". That supports "an interface cannot be a root". It does not support the asserted outcome, "the schema has no root of that kind". graphql-js 16.9.0 (`holmes/graphql-js-buildASTSchema.ts` L59-L79) takes any type named `Mutation` as the root and then fails validation, so it rejects such a schema instead. The outcome the test would pin is Wesley's documented rule (CHANGELOG, README). The comment should say so, as the third shipped test does, or the repair repeats the over-claim that F-4 reports.
- The draft has no repair records with global IDs. `path_to_ready` names findings, and the repairs live only in Watson's recall under role IDs (W-R-1, W-R-7). The records ask a non-READY decision to name the exact, minimal repair set. For F-2 the note gives it ("the object-types-only test"). For F-3 it is not given.

### H-C-21, from the pull request body in `front_office/pr-meta.json`

SUPPORTED, with limits.

- The body declares its kind: "Bug fix: adds a test that was observed red on the unfixed code" is the one checked box, and it says no existing expectation is edited. That matches the test diff (one new file).
- It shows red observations in a "Tests added" table: four tests red at `2c36ccd3` ("author's report: 4 failed, 2 passed"), one red at `8be8a707` with its message, two controls marked as passing on both, and two pins with an authoring-time mutation each.
- Limits. The body says the first four red runs "were not replayed in this update"; they are the original author's report. They agree with the three base runs in this case (those four plus the later test fail). The two controls have no recorded demonstration that they can fail. Nothing in the table covers the object-only rule, which is the F-2 gap.

### The decision

- Acceptance criteria. Items 1 and 2 (issue 1040): met; I ran the nine tests at the head, and three saved base runs show the five regression tests red. Item 3: met for the cases examined. Item 4: met by source (`extract_root_types` and `resolve_root_types` are the only routes; I listed the call sites). Item 5: not fully met (F-2, F-3). Item 6: met, with the omissions in F-5. Item 7: met (RA-2).
- Precedence. No CRITICAL or HIGH finding, no disqualifier, no decision-critical uncertainty. F-2 is an established required repair. CHANGES_REQUIRED is the right value, and it stands on F-2 alone whatever is ruled on F-3.
- The draft should not go out unchanged: the F-2 basis is wrong as written, one reassurance sentence is false as worded, the F-3 mechanism misattributes a cause and does not state its required part, and the capital-letter item needs a ruling.

View at this point: **revise and recheck**; the decision value CHANGES_REQUIRED holds.

## After consulting prior rounds

Consulted after the section above was written: `origin/baker-street/pr-1106` (`README.md`, `round-1/case.md`, `round-1/case-errata.md` headings, lines of `round-1/moriarty.md` on `schema_id` and normalization) and `gh pr view 1106 -R flyingrobots/wesley` comments (read-only). The pull request author is `flyingrobots`, so it is not an external pull request. Nothing below changes a result in the section above.

### What the series holds

- Round 1 (`bs-wesley-pr1106-r1`, head `e909533f`): CHANGES_REQUIRED on F-1 to F-4, with F-5 to F-10 as follow-ups. No CRITICAL or HIGH finding. This supports RU-4.
- Round 2: a pull request comment of 2026-12-10T04:23:43Z, "READY (for head `f1568268`)", stated as a verification of the round 1 repairs only. It has no case record on the evidence branch. It lists "F-5 to F-9: Open, non-blocking". The draft's `prior_case` and RU-4 name round 1 only; RU-4 should mention round 2 and that it was not a full round.
- A post-merge comment records the merge-gate violation and commissions this retrospective round.
- The Codex review at `f1568268` did not complete (usage limit). It left no findings. There are no formal reviews on the pull request.

### Round 1 findings against this case

| Round 1 | Severity, disposition | State at `dc4928fd` | In this case? |
| --- | --- | --- | --- |
| F-1 Prettier | MODERATE, required | Repaired (round 2; this case reports prettier exit 0, RA-2b) | Not needed |
| F-2 README conformance claim | LOW, required | Repaired in the README. The same claim survives in the rustdoc | Yes, F-4 |
| F-3 CHANGELOG narrower than behavior | LOW, required | Repaired; residue | Yes, F-5 |
| F-4 pull request body handoff | LOW, required | Repaired (the body in `pr-meta.json` names directives and descriptions) | Not needed |
| F-5 `implicit_root_types` private | INFORMATIONAL | Repaired (`pub(super)`) | Not needed |
| F-6 no query-root check; a shipped test uses a schema with no query root as a valid fixture | LOW, follow-up | Open. Tracked by issue 1115 ("A schema with no query root is rejected") | Partly. This case does not say that `explicit_mutation_only_schema_omits_ordinary_query_object` (L107) will need its expectation changed when 1115 lands |
| F-7 last-wins, unvalidated bindings | LOW, follow-up | Open | Yes, F-6 and F-2 |
| **F-8 `schema_id` ignores root bindings** | **MODERATE, follow-up** | **Open by source** | **No** |
| **F-9 `normalize_schema_sdl` drops the `schema` block** | **MODERATE, follow-up** | **Open by source** | **No** |
| F-10 extension-only rule untested | LOW, follow-up | Repaired (test at L392; mutants kill it in this round) | Not needed |
| F-11, F-12 | INFORMATIONAL, accepted | Addressed | Not needed |

_Table 4. Round 1 findings and where they stand. Bold rows are open and missing from this case._

### Returned for adjudication: two round 1 MODERATE findings are open and absent

I return these as hypotheses for the front office. I did not execute either at `dc4928fd`.

**H-CK-1 (round 1 F-8).** `compile_operation_artifact` computes `schema_id` as a hash of the IR, and the IR records no root bindings. `schema { query: Query }` beside `type Mutation`, and the same types with implicit roots, get one `schema_id`, yet since this change a mutation compiles against one and is refused by the other.

- Round 1 evidence (REPORTED, executed at `e909533f`): Moriarty M-F-1, both schemas gave `schema_id = 5ae6e80f…54ff` (`round-1/moriarty.md` L77-L81); round 1 ruling RU-2; round 1 origin EXPOSED.
- At `dc4928fd` (SOURCE, mine): `crates/wesley-core/src/adapters/apollo.rs` L252 is still `compute_registry_hash(&ir)`; `crates/wesley-ir/src/ir.rs` L20 onward, `WesleyIR` has `version`, `metadata`, `types`, `directive_definitions` and no root field. `git diff --stat e909533f dc4928fd` touches only the four files of this change, none of them the IR or the hash.
- In this case: not a finding, and not a coverage limit. Holmes lists it as not examined ("Whether the registry hash or normalized SDL distinguishes schemas that differ only in root bindings was not examined"); the case notes do not carry that limit.

**H-CK-2 (round 1 F-9).** `normalize_schema_sdl` renders from the IR and writes no `schema` block, so the normalized form of `schema { query: Query }` beside `type Mutation` lists `Mutation.doThing` as an operation that the original does not have.

- Round 1 evidence (REPORTED, executed at `e909533f`): Moriarty M-F-2 (`round-1/moriarty.md` L85-L87). Round 1 called it PRE_EXISTING, EXPOSED for the default-name case by this change, owned by issue 1035 and PR #1104, and disclosed through the issue 1110 decision that holds the release until both merge.
- At `dc4928fd` (SOURCE, mine): `apollo.rs` L114-L130 renders from `lower_schema_sdl`; `crates/wesley-core/src/domain/normalized_sdl.rs` contains no `schema {` text; neither file changed since `e909533f`.
- In this case: absent. PR #1104 is excluded from scope, but the header allows a note where a finding bears on it.

Why this matters. The draft says "MODERATE: 0" and "No CRITICAL, HIGH or MODERATE finding". That is true of what this round's investigators raised. It is not true of the series at the merged commit if the round 1 ratings stand, and the owner files an issue for each finding of MODERATE or above. Neither finding changes the decision value: round 1 held both as follow-ups, and MODERATE does not prevent READY. The front office should adopt them into this case (with their round 1 evidence and a check at `dc4928fd`), or say in the notes and coverage limits that they are open series findings this round did not re-examine, and whether an issue exists for each.

### Smaller points from the earlier rounds

- Round 1 noted that the "Schema root operation type '<name>' is not defined" path (`selection_coordinates.rs` L71-L76) has no test. I found no test for it at the head (search of `crates/wesley-core/tests` and `crates/wesley-bin/tests`). It is pre-existing and was a probe note, not a finding. This case does not carry it.
- Round 1 used the mutant name `implicit-roots-ignore-extensions`; this round uses other names for the same fault, which the naming rule allows.

## Proposed errata

1. **F-2 notes and RU-2.** Replace the rule 4 citation and the paraphrase "would fail on a fault in the new behavior". Basis: the binding "Red first" position in `docs/testing-standard.md` ("write the test first and watch it fail, for every kind of change"), `AGENTS.md` Working, rule 12 with the rule 3 table, and the criterion's recorded words "would fail on the unfixed code" (blind case A: base returns `Ok(["Query.ping"])` for `interface Query`, and no shipped test fails on it). Say that the last-wins behavior is unchanged from base.
2. **F-3 mechanism.** Separate the two observations: three names contain "and" (rule 3; L143, L195, L333), and, apart from that, a first failing assertion strands later ones in the omission tests (run 03). Record that the pull request body states one oracle for the whole file, and rule on whether rule 6 needs it in the test file. State which part of the repair is required.
3. **Case notes, the `713a6cd0` sentence.** "touches none of the four changed files" is wrong: `CHANGELOG.md` changed (an entry added above; the #1040 entry is byte-identical and now at L71). Say "does not change the #1040 entry, the README, the source or the test file".
4. **F-5.** Add INFERENCE to `basis`. In the F-7 note, change "W-F-5 was resolved by a front-office probe" to say the head half was executed and the base half is inferred. Record the binary used for the emit probe.
5. **F-1 notes.** Mark "issue 1115 would turn this into an error" as INFERENCE; issue 1115 does not name the block-less `schema` definition, and the listing path does not lower. Mark the CLI effect as not executed.
6. **Path to READY.** Add repair records with global IDs for F-2 (Watson W-R-1) and F-3 (the required part of W-R-7). In the F-2 repair, do not give the specification as the oracle for "no root of that kind"; it is Wesley's documented rule, and graphql-js rejects such a schema.
7. **RU-2 consistency.** Rule on the capital-letter diagnostic (rust standard 9.5), now inside INFORMATIONAL F-7.
8. **Coverage limits.** Add: `emit typescript` and the `le-binary` emitters not run; the CLI not run at base; the CLI effect of the F-1 document not run; whether a shipped test pins a subscription bound by `extend schema` is not established; registry hash, `schema_id` and normalized SDL not examined (see H-CK-1, H-CK-2); prettier and check-run results have no saved artifact.
9. **RU-4.** Mention round 2 (verification only, READY at `f1568268`, no case record).
10. **Record form.** E-1 lacks timestamp, reason and evidence. Two mutants share the name `implicit-roots-ignore-type-extensions` with different bytes.

## Checked IDs and results

- Findings: F-1 HOLDS. F-2 HOLDS in result, stated basis FAILS (erratum 1). F-3 HOLDS on rule 3, rule 6 half UNRESOLVED, mechanism wording FAILS (erratum 2). F-4 HOLDS. F-5 HOLDS, labeling erratum 4. F-6 HOLDS. F-7 HOLDS, one item returned (erratum 7).
- Rulings: RU-1 HOLDS. RU-2 HOLDS for F-2 on the corrected basis and for F-3 on rule 3; consistency point open. RU-3 HOLDS. RU-4 HOLDS, incomplete (erratum 9).
- Reassurances: RA-1 HOLDS as scoped. RA-2 HOLDS. RA-2b UNRESOLVED, not decision-critical. RA-3 premise FAILS as worded, conclusion HOLDS (erratum 3).
- Probes: P-1 to P-7 HOLD. All destinations are PROPOSED; none is validated and none is decision-critical. The faulty probe P-5 is archived with E-1.
- Open claim H-C-21: SUPPORTED with limits (kind declared as bug fix; red table present; four reds are the author's unreplayed report; no red for the object-only rule).
- Incomplete checks: I executed only the nine shipped tests at the head. Every mutant, base run, probe, CLI run and the preflight are REPORTED and were checked from saved output. H-CK-1 and H-CK-2 rest on round 1 execution plus my source reading at the head. I did not query GitHub check runs or issues. No sampling of further SUPPORTED claims was assigned.

## Recommendation

Exact draft decision: CHANGES_REQUIRED, path to READY F-2 and F-3.

**Revise and recheck.** The decision value holds: no CRITICAL or HIGH finding, no decision-critical uncertainty, and F-2 is an established required repair on a recorded contract, so CHANGES_REQUIRED stands on F-2 alone. Do not issue the text as drafted, because the stated basis for F-2 is the wrong rule, one reassurance sentence is false as worded, and the path to READY does not name the required part of F-3.

Two points go back to the front office for adjudication before the recheck: whether round 1 F-8 and F-9 (both MODERATE, both open by source at `dc4928fd`) enter this case or its coverage limits, and whether the capital-letter diagnostic is treated like F-3 or accepted with a stated reason. Neither can turn the decision into READY, and neither raises it above CHANGES_REQUIRED on the evidence I have seen.

## Recheck of edition c2df289f

Edition checked: `papers/CASE_FILE.md`, case-input-sha256 `c2df289f09b7371f321d28cf840c961c4bfc5d7ce09f05fde3ef55a35a0c7a0d` (matches `case.json`, recomputed, and `papers/manifest.json`). Exact draft decision: **CHANGES_REQUIRED**, path to READY F-2 (R-1) and F-3 part (a) (R-2).

Reviewer basis for this recheck: the same checker context as above, so this is a SEQUENTIAL_SELF_CHECK of my own proposals plus a first check of the new material (F-8, F-9, RU-5 to RU-7, the new artifacts). The request came from the front-office agent, not from the owner.

What I did: compared `case.json` with the previous edition field by field (the header is unchanged; F-1, F-2, F-3, F-5, F-7 changed; F-8 and F-9 are new; errata, rulings and notes changed; probe triage and `path_to_ready` did not). Read the six new outputs and nine receipts in `front_office/emit-probe/`, `prettier-dc4928fd.txt`, `check-runs-dc4928fd.tsv`. Read `list_schema_operations_sdl` (L22-L53) and the `compute_registry_hash` call sites in `crates/wesley-bin/src`. Read issues 1121 and 1035 with read-only `gh issue view`. I also read the metadata of PR #1104 (state, author, closing issue) to confirm it closes issue 1035; I did not read its diff or body. Nothing was executed.

### Results

| Item | Result | Evidence |
| --- | --- | --- |
| 1a. F-2 and RU-2 basis (red-first; fails on unfixed code); last-wins unchanged from base; E-3 | HOLDS | The notes and RU-2 now cite `AGENTS.md` Working, the testing standard red-first position and the recorded criterion. |
| 1b. F-2 mechanism: "At base `interface Query` yields a listed query operation" | **FAILS** | Not what the evidence shows. Blind case A and Moriarty case 12, at base: `list = Ok([])`. What base accepts is selection resolution: `select = Ok(["Query.ping"])`. The listing is the same at base and head for A, B, C, 12 and 13. |
| 1c. R-1: "a test through `list_schema_operations_sdl` ... shown red against mutant `implicit-roots-accept-any-type-kind`" | **FAILS** | A listing test cannot go red for this fault. `list_schema_operations_sdl` L28-L49 walks only object type definitions and extensions, so a non-object type named `Query` or `Mutation` never contributes a listed operation, with or without the mutant, at base or at head. The test must go through `resolve_operation_selections_with_schema_input` (base and the mutant return `Ok`; the head returns the missing-root error), as Watson W-R-1 proposed, or assert the compile diagnostic. As written, R-1 names a repair whose acceptance check cannot be met, and it is half of the path to READY. |
| 1d. R-1 oracle wording | HOLDS, wording could be plainer | It no longer gives the specification as the oracle for the outcome. Clearer: the specification says roots are Object types; that such a document has no root of that kind, instead of being rejected, is the documented Wesley rule. |
| 2. F-3 split; (a) required as R-2; (b), (c) follow-up; RU-6 | HOLDS | Names at L143, L195, L333; rule 3 text. The two observations are now separate, and the pull request body oracle sentence is recorded. |
| 3a. F-8 adopted, MODERATE, FOLLOW_UP, EXPOSED | HOLDS | `implicit.hash.out` and `explicit.hash.out` are byte-identical (`95d39bd3…12d0`); `implicit.ops.out` lists the query and the mutation, `explicit.ops.out` only the query; receipts show status 0 for all six runs. `wesley schema hash` and `schema_id` both call `compute_registry_hash` (`wesley-bin/src/schema.rs` L75; `apollo.rs` L252). The probe shows the listing difference; the compile refusal is shown by the first shipped test, not by this probe. |
| 3b. F-9 adopted, MODERATE, FOLLOW_UP, EXPOSED | HOLDS | `implicit.norm.out` and `explicit.norm.out` are byte-identical and contain no `schema` block. Reading that text back as an implicit schema gives the mutation root that `implicit.ops.out` shows. |
| 3c. Issue 1121 covers F-8 | HOLDS | Open. Its safe-intermediate-state text names this finding. Its acceptance includes "an explicitly omitted root beside a type with the default name differs from the implicit form", which is the probe case. Linking it and filing no duplicate is right. |
| 3d. Issue 1035 covers F-9 | HOLDS for the class; the F-9 case is not named | Open; PR #1104 (open, by `flyingrobots`) closes it. Its outcome is to preserve root bindings in normalized SDL. Its one acceptance item uses a custom query root and a mutation root added by an extension. It does not name the F-9 trigger: a `schema` block that uses only default names and omits a kind, beside an ordinary type of that default name. A fix that writes a `schema` block only for custom names would pass that acceptance and leave F-9 open. No duplicate issue is needed, but the link should state this case as a witness to add. Whether PR #1104 already handles it I did not check; that pull request is excluded. |
| 3e. RU-7, E-5, reckoning | HOLDS | MODERATE 2, LOW 6, INFORMATIONAL 1. Neither finding is CRITICAL or HIGH, so the decision value does not change. |
| 4a. RU-5, capitalized diagnostic is FOLLOW_UP with reasons | HOLDS | The reasons are stated and true: neighboring messages are capitalized, the CHANGELOG quotes the text, the tests assert it. The rule permits a required repair here and does not compel one. |
| 4b. RU-4 mentions round 2 | HOLDS | Matches the round 2 comment on the pull request. |
| 5a. E-2 and the INFERENCE labels on F-1 and F-5; binary recorded | HOLDS | `basis` lists include INFERENCE; the notes say which halves were executed. |
| 5b. The `713a6cd0` sentence, E-4 | HOLDS | Matches the diff I ran. |
| 5c. Coverage limits and the L107 carry-over | HOLDS | All the limits I listed are present; hash and normalized SDL are now findings. |
| 5d. Prettier artifact | HOLDS | Command, working directory, output and `exit=0` are saved. |
| 5e. Check-runs artifact | HOLDS, with a limit | Ten rows, all `completed success`. The file does not record the commit it was queried for; only its name does. |
| 5f. E-1 fields; E-6 on mutant names | HOLDS | E-1 now has timestamp, reason and evidence. E-6 records the per-investigator naming. |

_Table 5. Recheck results for edition c2df289f._

### Still failing

Two sentences, both about F-2, both the same error: the fault is placed in the operation listing, where it does not show.

1. F-2 mechanism. Replace "At base `interface Query` yields a listed query operation" with: at base, selection resolution against `interface Query` returns `Ok(["Query.ping"])` (and `Ok(["Mutation.a"])` for `input Mutation`); the listing is unaffected.
2. R-1 in the notes. Replace "a test through list_schema_operations_sdl" with a test through `resolve_operation_selections_with_schema_input` (optionally also the compile diagnostic) that a non-object type of a default name is not an implicit root.

One addition, not a failure: say on the F-9 link that issue 1035 acceptance does not name the omitted-kind case.

### Recommendation on the exact decision

CHANGES_REQUIRED, path to READY R-1 (F-2) and R-2 (F-3 part a): **the decision value and the path hold. Do not issue as drafted; correct the two F-2 sentences first.** They are a narrow wording change that alters no finding, severity, disposition or ruling. Once they read as above, I have no further objection and no further recheck is needed beyond confirming those two sentences.

## Confirmation of edition 71d8b722

Edition checked: `papers/CASE_FILE.md`, case-input-sha256 `71d8b7228869657fc35af22ed5b6cbe1276af860c644aef4a30654ab86611dbf` (matches `case.json`, recomputed, and `papers/manifest.json`). Basis: SEQUENTIAL_SELF_CHECK, same checker context. Read-only; nothing executed.

A field-by-field comparison with edition `c2df289f` shows exactly four changes: the F-2 mechanism, the F-2 notes, the case notes "Path to READY" sentence, and the new erratum E-7. The header, every other finding, the rulings, the probe triage, `path_to_ready` and the decision are unchanged.

- **F-2 mechanism: HOLDS.** It now says that at base selection resolution succeeds for a document whose only `Query` is an interface, and that the listing is empty at base, at the head and under the mutant. That matches blind case A and Moriarty case 12, and `schema_roots.rs` L28-L49. One small imprecision, not a failure: the quoted result `Ok(["Query.ping"])` is the interface case; for `input Mutation` base returns `Ok(["Mutation.a"])`.
- **R-1 (F-2 notes and the case notes): HOLDS.** It now requires a test through `resolve_operation_selections_with_schema_input`, red against base source or the mutant. Both give `Ok` where the head gives the missing-root error, so the acceptance check can be met.
- **E-7: HOLDS.** It records the original wording, the correction, the reason and the evidence.

Exact decision: CHANGES_REQUIRED, path to READY R-1 (F-2) and R-2 (F-3 part a). **Issue as drafted.**

Still open by design, none blocking: the issue 1035 link should name the omitted-kind case as a witness (recheck item 3d), and the check-runs artifact records its commit only in its file name.
