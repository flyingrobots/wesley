<!-- case-input-sha256: 71d8b7228869657fc35af22ed5b6cbe1276af860c644aef4a30654ab86611dbf -->

# Case bs-wesley-pr1106-r3-retro

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "flyingrobots/wesley#1040 Acceptance: a schema with an explicit query root and an ordinary object named Mutation does not list that object fields as mutation operations, and compiling such a mutation returns a specific diagnostic; with a corresponding subscription omission control, a normal implicit-root control, and explicit and extension-declared roots.",
    "flyingrobots/wesley#1040 Risks: filling an omitted slot through an extension works without implicitly populating other slots; schemas in the implicit form keep standard implicit roots.",
    "Root resolution follows the GraphQL specification (October 2021) sections 3.3.1 and 3.3.2 for valid schemas.",
    "Every caller of the root model inside wesley-core is consistent with it; no other entry point still assumes default root names.",
    "Tests execute behavior (AGENTS.md forbids string-search tests) and would fail on the unfixed code; docs/testing-standard.md and docs/rust-standard.md hold for the new code.",
    "crates/wesley-core/README.md and CHANGELOG.md match the behavior at the merged commit.",
    "Nothing on the default branch breaks: build, tests, lint, cargo xtask preflight."
  ],
  "audience": "The repository owner; the author of open PR #1104, which changes the same file schema_roots.rs and builds normalized SDL on this root model; users of wesley-core operation listing and compilation and of the wesley CLI (schema operations, emit).",
  "authorized_actions": [
    "read files and git history",
    "read-only gh queries on flyingrobots/wesley issue 1040 and 1115",
    "build and run tests and small probe tests in your assigned worktree only",
    "write reports and evidence in your assigned write directory"
  ],
  "authorized_tools": [
    "git (read-only; never commit, checkout, reset, stash or clean)",
    "cargo in the assigned worktree with the assigned CARGO_TARGET_DIR",
    "file reads and searches",
    "web fetch of the GraphQL specification and graphql-js sources"
  ],
  "budget": "About 40 minutes per investigator. Stop when the claims material to the decision are assessed.",
  "capabilities": "Fresh subagent contexts through the Agent tool; one detached worktree per executing investigator; network; cargo. Observed: worktree creation and pnpm install succeeded.",
  "case_id": "bs-wesley-pr1106-r3-retro",
  "evidence_locations": [
    "Assigned detached worktree at the sealed head (per role)",
    "$TMPDIR/… (diff and issue snapshots)",
    "https://spec.graphql.org/October2021/ sections 3.3.1 and 3.3.2",
    "graphql-js sources where the specification is silent"
  ],
  "execution": "Bounded local execution of the repository own Rust tests and small probe tests. No isolation beyond a separate detached worktree; network available; do not read credentials. Set CARGO_TARGET_DIR to the assigned private directory and CARGO_INCREMENTAL=0. Build and test only the wesley-core package (cargo test -p wesley-core ...) and at most the wesley CLI binary if a claim needs it; do not run cargo xtask preflight (the front office runs it once and records the output). Never run rm -r or rm -rf on a path built from a shell variable; delete nothing outside your write directory. Never bypass git hooks. Probe files may be added as untracked files in the assigned worktree; copy each to the write directory and remove it from the worktree when done.",
  "phase": "decision check",
  "plain": true,
  "prior_case": {
    "case_id": "bs-wesley-pr1106-r1",
    "reviewed_head": "e909533f881c777deea7a3e4e4f129080cdd75c8"
  },
  "requested_decision": "Judged at the merged commit: was this change ready to merge? Does root operation type resolution (operation listing, operation artifact compilation, schema-aware selection resolution) meet issue #1040 acceptance and the GraphQL specification, with behavior-executing tests, accurate README and CHANGELOG, and nothing on the default branch broken? The change is already merged; the decision informs follow-up issues, not a merge.",
  "review_basis": "FULL",
  "review_series": "github:flyingrobots/wesley/pull/1106",
  "round": 3,
  "scope": "All of base..head, plus the callers and readers of the changed root model elsewhere in the repository (operation listing, operation compilation, selection resolution, any other user of RootTypes or of default root names, and the CLI commands that expose them). Excluded: PR #1104 itself (do not review or touch it; note only where a finding bears on it); flyingrobots/wesley#1115 (root rebinding is accepted instead of rejected) is an already-filed known gap and is in scope only if this change made it worse or described it wrongly.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "head": "dc4928fdcc1148c68827347b52df6a5600d79f5f",
    "note": "head is the merge commit on main; base is its first parent; pr_head is its second parent. The reviewed change is git diff base..head (4 files: CHANGELOG.md, crates/wesley-core/README.md, crates/wesley-core/src/adapters/apollo/schema_roots.rs, crates/wesley-core/tests/explicit_schema_roots.rs). origin/main has since advanced to 713a6cd0 (PR #1107), which does not touch those source or test files.",
    "pr_head": "f15682681d6357e6bd97a9165fe43e841ab00e51",
    "repository": "flyingrobots/wesley",
    "snapshots": "front_office/change.diff, issue-1040.json, issue-1115.json, issue-1110.json (retrieved 2026-12-10 UTC) in the case directory",
    "toolchain": "rustc 1.100.1 per rust-toolchain.toml; pnpm 9.15.9"
  },
  "separation": "Each investigator runs in a fresh context with only its packet. Sibling outputs are in separate directories and must not be read. Earlier review rounds exist for this pull request on GitHub and on the branch origin/baker-street/pr-1106: investigators must not read the pull request page, its comments, or that branch. The front office did not author the change.",
  "target": "flyingrobots/wesley PR #1106 as merged: fix(core): honor omitted operation kinds in explicit schema roots (closes flyingrobots/wesley#1040). Retrospective review of an already-merged change.",
  "tier": "standard",
  "write_directory": "case directory, one subdirectory per role"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 6
- INFORMATIONAL: 1
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-2",
  "F-3"
]
```

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-1",
    "mechanism": "A schema definition with directives and no root block (`schema @mark`, not valid GraphQL grammar, but the parser accepts it) now counts as an explicit schema that binds nothing: list_schema_operations_sdl returns an empty list with success and every operation fails with the missing-root diagnostic. At base the same document listed and compiled against type Query. Not disclosed in README or CHANGELOG.",
    "notes": "Origin EXPOSED: parser leniency pre-exists; the silent empty catalog is new. Prevalence UNKNOWN; none of 47 repository fixtures has this form. rust-standard section 28 asks for refusal, which neither base nor head gives. flyingrobots/wesley#1115 acceptance (a schema with no query root is rejected) would turn this into an error. Watson (recall) held this would have been a required decision before merge; front office keeps FOLLOW_UP because the input is invalid at base and head alike and no #1040 acceptance item is contradicted. Bears on PR #1104: the resolved map (all absent) differs from the implicit map and cannot be written back as a valid schema block. Errata E-2: that #1115 would turn this into an error, and the effect on the CLI and emitters, are INFERENCE; only the library entry points were executed for this document.",
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md (H-F-1, probe P13, runs 02 and 04)",
      "moriarty/MORIARTY.md (M-F-2)",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L138-L147@dc4928fdcc1148c68827347b52df6a5600d79f5f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "mechanism": "A behavior rule introduced by this change has no test: without a schema definition, only OBJECT types named Query, Mutation or Subscription are implicit roots. At base, for a document whose only `Query` is an interface (or whose `Mutation` is an input type), resolve_operation_selections_with_schema_input succeeds (`Ok([\"Query.ping\"])`), while the operation listing is empty at base, at the head and under the mutant because it walks only object types; no shipped test fails on the selection result, and mutant implicit-roots-accept-any-type-kind (Moriarty) and blind-pass mutation m5 pass the shipped file and the whole wesley-core suite. The documented last-binding-wins rule is also unpinned (mutant root-binding-first-wins survives), but that behavior is unchanged from base. Behavior at the head is correct.",
    "notes": "Origin INTRODUCED. Contracts not met (checker, corrected basis, E-3): AGENTS.md Working (write the test first and watch it fail) and the testing standard red-first position, and the recorded acceptance criterion that the tests would fail on the unfixed code. Required part (R-1): a test through resolve_operation_selections_with_schema_input (optionally also the compile diagnostic) that a non-object type of a default name is not an implicit root, since the listing cannot show the fault; its oracle is the GraphQL type-system rule that root operation types are object types, and it must not claim the specification as oracle for accepting such a document. The last-wins pin is not required: unchanged from base, and flyingrobots/wesley#1115 plans to replace it. Already merged, so R-1 goes to a follow-up issue.",
    "severity": "LOW",
    "sources": [
      "moriarty/MORIARTY.md (M-F-1, mutants directory)",
      "blind/BLIND_PASS.md (B-F-1, m5)",
      "watson/WATSON_FIRST.md (W-F-10)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-3",
    "mechanism": "The new test file departs from the binding docs/testing-standard.md. (a) Rule 3: three test names join behaviors with \"and\" (explicit_schema_roots.rs L143, L195, L333). (b) Separately, the omission tests drive up to three entry points each, so a first failing assertion hides the later ones. (c) Rule 6: six of nine tests carry no oracle statement in the file; the pull request body states one oracle for the whole file (GraphQL specification sections 3.3.1 and 3.3.2), and rule 6 does not say where the oracle must be stated.",
    "notes": "Origin INTRODUCED. Required part (R-2): (a) only, split or rename the three tests, since rule 3 says needing \"and\" in a name means two tests and AGENTS.md makes the standard binding on new code. (b) and (c) are FOLLOW_UP: (c) is UNRESOLVED as a violation (checker), ruling RU-6. No behavioral consequence. Already merged, so R-2 goes to a follow-up issue.",
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md (H-F-2, H-F-3)",
      "blind/BLIND_PASS.md (B-F-5)",
      "repo:docs/testing-standard.md#L140-L152@dc4928fdcc1148c68827347b52df6a5600d79f5f",
      "repo:crates/wesley-core/tests/explicit_schema_roots.rs#L8-L291@dc4928fdcc1148c68827347b52df6a5600d79f5f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "Rustdoc on resolve_root_types says extend schema bindings \"replace or add to those defaults\" and cites the specification, without saying that replacement is Wesley-only behavior tracked as a gap by flyingrobots/wesley#1115. is_declared is undocumented; its set keeps replaced names and excludes implicit defaults. The slot-by-slot comparison described on implicit_root_types has no caller or test at this head.",
    "notes": "Ruling RU-1: Watson first rated MODERATE, Holmes INFORMATIONAL; LOW adopted, and Watson agreed at recall. Reader: the engineer building PR #1104 on this model.",
    "severity": "LOW",
    "sources": [
      "watson/WATSON_FIRST.md (W-F-3, W-F-8, W-F-9)",
      "holmes/HOLMES.md (H-F-4)",
      "blind/BLIND_PASS.md (B-F-4)",
      "repo:crates/wesley-core/src/adapters/apollo/schema_roots.rs#L125-L131@dc4928fdcc1148c68827347b52df6a5600d79f5f"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "CHANGELOG names wesley schema operations and wesley emit as affected but not wesley operation selections --schema, which calls the changed resolver and now exits 2 with the new message. README says #1115 tracks rejecting the implicit case, while CHANGELOG says replacement will become an error and #1115 also rejects duplicate bindings. CHANGELOG \"replaces it\" is looser than the README document-order rule. An absent root is attributed to the operation input although the message begins \"Schema does not define\". The CHANGELOG says only that wesley emit output \"changes the same way\": for an explicit query-only schema with an ordinary type Mutation, emit rust at the head writes `pub struct Mutation` and no `MutationDoThingRequest`, where a schema that has the mutation root writes the request struct and no model struct.",
    "notes": "Origin INTRODUCED. Every behavioral sentence in README and CHANGELOG held under execution; these are omissions and scope wording. A reader of the CHANGELOG still learns the new diagnostic and the affected library functions. Front-office probe, EXECUTED at the head only; that base emitted the request struct for the explicit schema is INFERENCE from base treating Mutation as a root (three investigators ran base listing and compile). This is the intended consequence of the fix, disclosed in general terms. Errata E-4: only `emit rust` was run, with the debug binary built at dc4928fd by the front-office preflight (target/debug/wesley in the retro worktree); the other emitters were not run.",
    "severity": "LOW",
    "sources": [
      "watson/WATSON_FIRST.md (W-F-1, W-F-4, W-F-7)",
      "holmes/HOLMES.md (H-F-6, H-C-15)",
      "blind/BLIND_PASS.md (B-F-3, CLI runs)",
      "moriarty/MORIARTY.md (M-F-6)",
      "repo:CHANGELOG.md#L70-L70@dc4928fdcc1148c68827347b52df6a5600d79f5f",
      "front_office/emit-probe (implicit.rs, explicit.rs; wesley emit rust at dc4928fd, both exit 0)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-6",
    "mechanism": "Root bindings are unvalidated and entry points disagree: a root bound to an interface gives an empty listing, a compile error and a successful selection resolution; a bound but undefined root gives a misleading compile error (not found for Query); one type bound to two kinds lists every field under both. Identical at base.",
    "notes": "Origin PRE_EXISTING; the change did not worsen it. flyingrobots/wesley#1115 covers undefined, non-object and duplicate bindings; it does not name one type bound to two kinds.",
    "severity": "LOW",
    "sources": [
      "holmes/HOLMES.md (H-F-5, P09, P17)",
      "moriarty/MORIARTY.md (M-F-3, M-F-4, M-F-5)",
      "blind/BLIND_PASS.md (B-F-2, B-F-6)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "xtask/src/bench_ir.rs L252-L254 counts operations by the literal default root names (advisory benchmark). The new diagnostic begins with a capital against rust standard 9.5, matching its older neighbors. docs/getting-started.md, docs/cli.md and crates/wesley-bin/src/help.rs describe the listing by the three default names.",
    "notes": "Mostly PRE_EXISTING wording. W-F-5 (emitted code) was partly answered by the front-office emit rust probe and folded into F-5; other emitters not run. Ruling RU-5 covers the capitalized diagnostic.",
    "severity": "INFORMATIONAL",
    "sources": [
      "holmes/HOLMES.md (H-F-7, H-F-8)",
      "watson/WATSON_FIRST.md (W-F-2, W-F-5, W-F-6)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "schema_id (the registry hash of the IR) records no root bindings. `type Query {ping} type Mutation {doThing}` with implicit roots and the same types under `schema { query: Query }` have the same hash (95d39bd3...12d0 from `wesley schema hash` at the head), yet after this change one lists and compiles the mutation and the other refuses it.",
    "notes": "Carried over from round 1 on the checker's return; this round's blind investigators did not raise it and the header did not direct them to hashes. Origin EXPOSED: the IR never recorded roots; this change made the two documents behave differently. Harm needs a consumer that admits artifacts by schema_id alone (HYPOTHESIS, round 1). Already tracked: flyingrobots/wesley#1121 (open). No new issue filed.",
    "severity": "MODERATE",
    "sources": [
      "front_office/emit-probe (implicit.hash.out, explicit.hash.out, *.ops.out; EXECUTED at dc4928fdcc1148c68827347b52df6a5600d79f5f)",
      "checker/DECISION_CHECK.md (carry-over of round-1 F-8, source at apollo.rs L252)",
      "origin/baker-street/pr-1106:round-1/case.md (F-8, REPORTED)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "REPORTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "normalize_schema_sdl renders from the IR and writes no schema block: the explicit query-only document normalizes to the same text as the implicit one (`wesley normalize-sdl` at the head), so reading the normalized text back gives a mutation root the original does not have.",
    "notes": "Carried over from round 1 on the checker's return. Excluded from flyingrobots/wesley#1040 by its Out of scope section; the normalizer itself is unchanged, but this change is what makes the erased distinction behavioral (EXPOSED). Already tracked: flyingrobots/wesley#1035, the subject of open PR #1104. No new issue filed.",
    "severity": "MODERATE",
    "sources": [
      "front_office/emit-probe (implicit.norm.out, explicit.norm.out; EXECUTED at dc4928fdcc1148c68827347b52df6a5600d79f5f)",
      "checker/DECISION_CHECK.md (carry-over of round-1 F-9)",
      "origin/baker-street/pr-1106:round-1/case.md (F-9, REPORTED)"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "RU-1",
    "text": "F-4 severity LOW: Watson MODERATE (first deposition), Holmes INFORMATIONAL. The affected documents are ones #1115 will reject and the functions are pub(super). Watson concurred at recall."
  },
  {
    "id": "RU-3",
    "text": "F-1 stays FOLLOW_UP against Watson recall view (required decision): the document is invalid GraphQL and is wrongly accepted at base and head alike; refusing it belongs to #1115."
  },
  {
    "id": "RU-2",
    "text": "F-2 (R-1) and F-3 part (a) (R-2) are REQUIRED_REPAIR at LOW severity: each fails a recorded contract (red-first and tests-fail-on-unfixed-code for F-2; testing standard rule 3 for F-3). Had this round run before the merge, the decision would have been CHANGES_REQUIRED. The change is merged; the repairs go to a follow-up issue, and this case asks for no revert."
  },
  {
    "id": "RU-4",
    "text": "Round 3 exceeds the default round budget of 2. Round 1 (full, at e909533f) had no CRITICAL or HIGH finding. Round 2 was a verification of the round 1 repairs at f1568268, posted as READY, not a full round. The owner explicitly commissioned this retrospective full round."
  },
  {
    "id": "RU-5",
    "text": "The capitalized diagnostic (rust standard 9.5) is FOLLOW_UP, not required: the text matches every neighboring message in the module, is quoted in CHANGELOG and asserted by tests, and changing one message alone would make the set inconsistent. It goes in the batched issue."
  },
  {
    "id": "RU-6",
    "text": "F-3 part (c): whether an oracle stated once in the pull request body satisfies rule 6 is left UNRESOLVED and is not required; adding per-test oracle lines is in the batched issue."
  },
  {
    "id": "RU-7",
    "text": "F-8 and F-9 adopted from round 1 at their round-1 severity (MODERATE) and disposition (FOLLOW_UP). Both have open tracking issues (flyingrobots/wesley#1121; flyingrobots/wesley#1035), so no duplicate issue is filed. Neither is CRITICAL or HIGH, so neither changes the decision."
  }
]
```

## Path to READY

```json
[
  "F-2",
  "F-3"
]
```

## Batched follow-ups

```json
[
  "F-1",
  "F-4",
  "F-5",
  "F-6",
  "F-7",
  "F-8",
  "F-9"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "notes": "Single cases extracted into the F-1 and F-2 follow-up tests. PROPOSED.",
    "probe": "Holmes, Moriarty and blind-pass characterization matrices and the 47-fixture sweep"
  },
  {
    "disposition": "PROMOTE",
    "id": "P-2",
    "notes": "PROPOSED, not validated as maintained tests. Oracle: specification sections 3.3.1 and 3.3.2.",
    "probe": "Blind probe: shorthand selection; implicit document equals its explicit equivalent"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-3",
    "notes": "Reused as calibration for the F-2 test. PROPOSED.",
    "probe": "Surviving mutants implicit-roots-accept-any-type-kind and root-binding-first-wins"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "notes": "Evidence only.",
    "probe": "Killed mutants, base-substitution runs, CLI transcript"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "notes": "Faulty probe; see E-1.",
    "probe": "Moriarty mis-aimed mutant"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-6",
    "notes": "PROPOSED; check for duplication with shipped tests first.",
    "probe": "Blind probe: extension fields of a bound root"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-7",
    "notes": "Evidence for F-5.",
    "probe": "Front-office emit probe"
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Retrospective: the change merged as dc4928fdcc1148c68827347b52df6a5600d79f5f before this round ran. Path to READY: R-1 (TEST, F-2): a test through resolve_operation_selections_with_schema_input that a non-object type named Query/Mutation/Subscription is not an implicit root, shown red against base source or mutant implicit-roots-accept-any-type-kind; R-2 (TEST, F-3a): split or rename the three tests whose names join behaviors with and. Both PROPOSED, scope FOLLOW_UP because the change is merged. No CRITICAL or HIGH finding. Two MODERATE findings (F-8, F-9) carried from round 1, both already tracked. No defect found in root resolution for the valid schemas examined (three finite probe matrices and an unchanged 47-fixture sweep). Front-office executed evidence: cargo xtask preflight exit 0 at the head (front_office/preflight-dc4928fd.log); prettier check exit 0 (front_office/prettier-dc4928fd.txt); 10 of 10 GitHub check runs success (front_office/check-runs-dc4928fd.tsv). Current origin/main (713a6cd0): its diff from the head leaves the README, source and test file untouched and moves the unchanged #1040 CHANGELOG entry from L70 to L71, so every finding applies there by source comparison; nothing was re-executed on 713a6cd0. Coverage limits: graphql-js read at one version, not executed; only emit rust run, at the head only; CLI not run at base; CLI and emitter effect of the F-1 document not executed; the extension-bound subscription pin and the two control tests are not mutation-calibrated; the bound-but-undefined root path has no test; Node package, Wasm bridge and fuzz targets not examined; the Codex bot review on the pull request did not complete. Carry-over note: the shipped test at explicit_schema_roots.rs L107 uses a schema with no query root and will need a new expectation when flyingrobots/wesley#1115 lands."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
