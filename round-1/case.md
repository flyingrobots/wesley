<!-- case-input-sha256: 0d4e00d3f0ca45d619062f71a76d45bc661adbf1f3b218ba110d9770da5d22be -->

# Case wesley-pr1104-r1

Decision: BLOCKED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue 1035 acceptance: normalizing a schema with an explicit custom query root and a mutation root added by an extension preserves both bindings when re-lowered or when operations are listed; a second normalization is byte-identical; an implicit-root schema is included as a control; the effect on normalized hash evidence is documented.",
    "Issue 1110 decision contract (see exhibits/issue-1110.md, first comment): every row of its invariant table is established and tested by a test that executes code. Non-negotiable principle: canonicalization must never erase a semantic distinction.",
    "The digest compatibility change is disclosed in CHANGELOG.md.",
    "Root resolution from pull request 1106 (issue 1040) and normalization hold together: joint regression coverage.",
    "Repository rules in AGENTS.md, docs/rust-standard.md and docs/testing-standard.md: tests execute code, never search documentation or source text; documentation claims match the code."
  ],
  "audience": [
    "the repository owner, who decides the public digest contract and merges",
    "maintainers of wesley-core",
    "consumers who store normalized-SDL digests or read normalized SDL"
  ],
  "author_overlap": "The front office (Claude, Fable 5.2, session 2cba11f1) wrote the three newest commits of the target (fed64ac5, 92339db6, 4ca023d3) and the pull request description. Investigators and the checker did not.",
  "authorized_actions": "Review: inspect, run bounded probes, save case files, report. The front office alone posts the case to the pull request and pushes the evidence branch baker-street/pr-1104.",
  "authorized_tools": "File reading and search, shell with git (read-only operations), cargo, the built wesley binary.",
  "budget": "One round. Each investigator: about 40 minutes of work. Stop when the scoped decision is supported or the budget is spent; report uncovered material questions.",
  "capabilities": "Fresh agent contexts: available. Separate git worktrees per investigator: available. Bounded local execution with cargo: available. Remote: GitHub CLI authenticated for the front office only.",
  "case_id": "wesley-pr1104-r1",
  "evidence_locations": {
    "exhibits": "exhibits/ in the case directory (pr-body.md, issue-1035.md, issue-1110.md)",
    "repository_rules": "AGENTS.md, docs/rust-standard.md, docs/testing-standard.md in the subject worktree",
    "subject_worktree": "tree-holmes, tree-moriarty, tree-blind (one per investigator)"
  },
  "execution": "Investigators may read their assigned worktree and run cargo build and cargo test there, and may write probe tests inside that worktree and case files in their write directory. No network use except cargo's locked, already cached dependencies. No git commits, pushes, branch changes, or GitHub writes. No edits outside the assigned worktree and write directory. Never run rm -r or rm -rf on a path built from a shell variable. No process isolation beyond separate directories: worktrees share Git metadata. The wesley CLI writes receipt files under .parley-vous in the directory it runs from; pass --human for plain output.",
  "phase": "Front office: reconciliation and decision, round 1",
  "plain": false,
  "prior_case": "NONE",
  "requested_decision": "Is this pull request ready to merge to main at the sealed head, as the resolution of flyingrobots/wesley#1035 under the decision recorded in flyingrobots/wesley#1110?",
  "review_series": "github:flyingrobots/wesley/pull/1104",
  "round": 1,
  "scope": "The diff of the range above: crates/wesley-core/src/adapters/apollo.rs, adapters/apollo/schema_roots.rs, domain/normalized_schema_definition.rs, domain/normalized_sdl.rs, domain/mod.rs; tests crates/wesley-core/tests/normalized_schema_roots.rs, crates/wesley-core/tests/generated_contracts.rs, crates/wesley-bin/tests/cli/schema.rs; fixtures test/fixtures/normalized-sdl/schema-definition*; CHANGELOG.md, docs/architecture.md, docs/testing-standard.md, crates/wesley-core/README.md; and the contracts, callers and tests they touch, including the root model merged in pull request 1106. Excluded: validation of invalid root bindings (issue 1115), recording roots in the IR and registry hash (issue 1121), the canonicalization conformance suite (issue 1119), release work.",
  "sealed_basis": {
    "base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "dirty_inputs": "NONE",
    "head": "4ca023d30aff46613a1502fcdc534c741f9a4d8a",
    "merge_base": "713a6cd0eee2cf7679d3d77de7baad80008f1822",
    "pr_body_sha256": "800dd2a0d69d5e74ccfdcc353fb15edbfc5be4e01d81abcbe325042525bee596 (exhibits/pr-body.md, as saved with one trailing newline)",
    "range": "713a6cd0eee2cf7679d3d77de7baad80008f1822..4ca023d30aff46613a1502fcdc534c741f9a4d8a",
    "repository": "github.com/flyingrobots/wesley",
    "retrieved": "2026-12-10T05:30Z",
    "toolchain": "rustc 1.100.1, cargo 1.100.1, macOS Darwin 25.6.0"
  },
  "separation": "Each initial investigator runs in a fresh agent context with its own worktree and write directory, started concurrently, and is not given the others' output or the front office's diagnosis. Separation is by instruction and directory, not enforced by the host.",
  "target": "Pull request flyingrobots/wesley#1104, 'fix(core): preserve GraphQL operation root bindings in normalized SDL', branch fix/1035-normalize-operation-roots",
  "tier": "standard",
  "tier_reason": "Behavior change to a public canonical output and its digests.",
  "write_directory": "case directory"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 2
- LOW: 7
- INFORMATIONAL: 3
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2",
  "F-6",
  "F-12"
]
```

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "mechanism": "The schema description is written as a block string with only the triple quote replaced. A value that ends in a quote or a backslash gives text that does not parse; a value with indented later lines, a blank first or last line or a carriage return changes on a second normalization; a value holding a triple quote shares bytes with one holding three backslash-quote pairs. Rows 5, 6 and 8 of the flyingrobots/wesley#1110 contract fail on a surface this change adds.",
    "notes": "Raised by Holmes, Moriarty and the blind pass, each by execution. Origin: writer PRE_EXISTING, schema-description surface INTRODUCED. Undisclosed. The same writer for type, field and argument descriptions is a follow-up (flyingrobots/wesley#1133) because repairing it changes existing digests. The collision sub-case (two different descriptions, one spelling) is a demonstrated violation of the recorded non-negotiable principle on a surface this change adds; see the ruling.",
    "severity": "MODERATE",
    "sources": [
      "evidence/holmes/HOLMES.md#H-F-1",
      "evidence/moriarty/MORIARTY.md#M-F-1",
      "evidence/blind/BLIND_PASS.md#B-F-1",
      "crates/wesley-core/src/domain/normalized_schema_definition.rs:55",
      "crates/wesley-core/src/domain/normalized_sdl.rs:455"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "mechanism": "An enum value inside an input object argument of a schema-level directive is written as a string, and Wesley then refuses to lower its own normalized text. Rows 5, 6 and 8 fail for schema-level directives of that shape.",
    "notes": "Raised by Moriarty. Origin: renderer PRE_EXISTING, schema-level surface INTRODUCED. The type-level half is in flyingrobots/wesley#1133.",
    "severity": "MODERATE",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-2",
      "crates/wesley-core/src/domain/normalized_sdl.rs:390"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "mechanism": "On an undeclared wes_ directive an enum literal and a string of one spelling lower to equal IR and share normalized bytes. Whether they are distinct meanings is not settled by the contract.",
    "notes": "The behavior is confirmed; that it is a defect is the hypothesis. Filed for the owner as flyingrobots/wesley#1134.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-3"
    ],
    "status": "HYPOTHESIS"
  },
  {
    "basis": [
      "EXECUTED",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "Repeats of one directive on both schema and extend schema keep document order, so moving the extension above the definition changes the digest.",
    "notes": "To be added to flyingrobots/wesley#1129.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md#M-F-3"
    ],
    "status": "HYPOTHESIS"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-5",
    "mechanism": "Differently named schema directives are sorted by name, so their source order does not reach the digest. Intentional, the existing type-level rule, and disclosed in CHANGELOG.md.",
    "notes": "flyingrobots/wesley#1129 asks the owner.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/blind/BLIND_PASS.md#B-F-2",
      "evidence/holmes/HOLMES.md#H-C-10"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-6",
    "mechanism": "The rustdoc on normalize_schema_sdl, the wesley-core README, docs/architecture.md and CHANGELOG.md say default roots are not written, without the condition that the schema has no description. The code writes the definition and its roots when a description exists. Acceptance criterion 5 (documentation claims match the code) fails.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-1",
      "crates/wesley-core/src/adapters/apollo/schema_roots.rs:171"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-7",
    "mechanism": "The last comment on flyingrobots/wesley#1110 says nothing in the repository is affected, while five tracked fixtures change digest through schema-level directives or a description. The text is outside the sealed range.",
    "notes": "A correcting comment on the issue.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-2",
      "evidence/holmes/differential.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-8",
    "mechanism": "The accepted digest change is wider than the words of option A and of the pull request title: it covers schema-level directives and descriptions. It is disclosed in the description and CHANGELOG.md and follows from the last row of the contract.",
    "notes": "Only the owner can accept the scope. The front office reports it first and asks on the issue.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-3"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-9",
    "mechanism": "CHANGELOG.md does not say what to write instead of the brace-less schema @directive form. The nearest valid spelling with braces leaves unlisted kinds without a root; extend schema @directive keeps the implicit roots. A reader could pick the spelling that loses roots.",
    "notes": "The decision check found no evidence of a reader taking the wrong action: the first deposition says only that the replacement must be inferred, and the wrong action was an inference at recall. FOLLOW_UP under the adverse-consequence rule. The edit rides with the repair run.",
    "severity": "LOW",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-4",
      "evidence/watson/WATSON_REPAIRS.md#W-R-5"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-10",
    "mechanism": "CHANGELOG.md lists four composition fixtures; game.graphql and protocol.graphql look alike and are not accounted for. Both are refused by base and head.",
    "severity": "INFORMATIONAL",
    "sources": [
      "evidence/watson/WATSON_FIRST.md#W-F-5",
      "evidence/holmes/differential.out"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-11",
    "mechanism": "No maintained test compiles an operation against normalized text; the joint coverage with pull request 1106 runs only through list_schema_operations_sdl. Moriarty's probe compared 3430 pairs with no disagreement but did not count successes.",
    "notes": "A coverage gap, not a defect. No investigator found a disagreement.",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md#H-C-16",
      "evidence/blind/BLIND_PASS.md#B-A-8",
      "evidence/moriarty/MORIARTY.md#M-A-6"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "REPORTED",
      "SOURCE"
    ],
    "disposition": "REQUIRED_REPAIR",
    "id": "F-12",
    "mechanism": "CI job Repository hygiene preflight fails on the sealed head: table alignment in docs/testing-standard.md (markdownlint MD060, Prettier). The repository's gate requires it green.",
    "notes": "Raised by the front office from the CI run, which the investigators and the checker could not open: REPORTED. The checker corroborated the cause from source: two rows of the edited table are wider than the rest. This is R-0 in the provisional adjudication.",
    "severity": "LOW",
    "sources": [
      "https://github.com/flyingrobots/wesley/actions/runs/48479410250"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "id": "F-1 and the non-negotiable bar",
    "result": "The header records as non-negotiable that canonicalization must never erase a semantic distinction. Moriarty executed a pair of schemas that differ only in their description and share normalized bytes on first normalization, and the change itself documents the description as something that must stay distinct. That is a demonstrated violation of an explicit non-negotiable bar, and the decision rules apply BLOCKED to it before CHANGES_REQUIRED. Against: the finding is MODERATE, the pair is one unusual value against another, and the base erased every description. The front office rules for BLOCKED, because the bar is stated without exception and the violation is executed, not inferred. The defect is repairable, and the repairs are the same under either decision.",
    "source": "evidence/moriarty/probe-run-1.out; evidence/checker/DECISION_CHECK.md"
  },
  {
    "id": "F-1",
    "result": "Holmes reports no collision between descriptions; Moriarty executed one (a triple quote against three backslash-quote pairs). Moriarty stands; source agrees. The repair acceptance check must cover distinctness as well as the fixed point.",
    "source": "evidence/moriarty/probe-run-1.out"
  },
  {
    "id": "F-2",
    "result": "REQUIRED_REPAIR for schema-level directives only. The shared renderer below the schema level is not changed in this pull request, because that changes digests the owner has not decided. The recall asks that the owner decide the type-level halves of F-1 and F-2 before the release that already moves digests; flyingrobots/wesley#1133 carries that.",
    "source": "evidence/watson/WATSON_REPAIRS.md"
  },
  {
    "id": "F-6",
    "result": "Required through acceptance criterion 5. The repair must also fix the clause in docs/architecture.md that says the description can go on an extend schema line, which cannot hold one.",
    "source": "evidence/watson/WATSON_REPAIRS.md; evidence/checker/DECISION_CHECK.md"
  },
  {
    "id": "F-9",
    "result": "FOLLOW_UP, per the decision check.",
    "source": "evidence/checker/DECISION_CHECK.md"
  },
  {
    "id": "F-11",
    "result": "Not a required repair: acceptance criterion 4 asks for joint regression coverage, and the generated family supplies it through list_schema_operations_sdl. The front office adds a maintained operation-compile test in the repair run anyway.",
    "source": "evidence/checker/DECISION_CHECK.md"
  },
  {
    "id": "root bindings",
    "result": "Every root-binding row of the contract held under all inputs the three code investigators tried. Deliberate faults in the root logic were detected twice, once by each of two investigators: Holmes omitted-root-treated-as-implicit and the blind pass implicit-check-query-slot-only. Limits: rows 1 and 4 and the two refusals have no completed fault trial; the generated family takes its meaning from list_schema_operations_sdl, which shares resolve_root_types with the normalizer, so a wrong resolver would be wrong on both sides (the tests with pinned text partly cover this); the base commit was executed by Holmes alone.",
    "source": "evidence/holmes/mutants; evidence/blind/run-06-mutant-implicit-check-query-slot-only.txt; evidence/holmes/differential.out"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2",
  "F-6",
  "F-12"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4",
  "F-5",
  "F-7",
  "F-8",
  "F-9",
  "F-10",
  "F-11"
]
```

## Probe triage

```json
[
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-1 moriarty_probe a_, c_, d_",
    "notes": "PROPOSED. Each extracted test needs its own oracle, red at the sealed head and green after repair."
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "W-P-2 moriarty_probe e_",
    "notes": "PROPOSED. Serves F-11, a follow-up; the extracted test must show successful compilations, not only equal results."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-3 moriarty_probe b_"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-4 holmes_probe"
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-5 holmes differential.sh",
    "notes": "A one-time comparison of two builds; evidence for the fixture list."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-6 blind_probe",
    "notes": "Its two author-style block descriptions join the promoted description tests."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-7 mutant description-guard-dropped",
    "notes": "Calibration evidence; applied in place before the rule against that."
  },
  {
    "disposition": "ARCHIVE",
    "id": "W-P-8 mutant implicit-check-query-slot-only",
    "notes": "Calibration evidence; applied in place before the rule against that."
  },
  {
    "disposition": "ARCHIVE",
    "id": "Holmes mutants",
    "notes": "Three completed faults are calibration evidence. One interrupted trial and two that failed to compile establish nothing."
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "Stateful code review",
    "result": "N/A: the changed code has no polling, retries, saved evidence, identity or readiness decisions, or recovery commands.",
    "source": "front office reading of the diff; blind pass concurs"
  },
  {
    "area": "Root-binding contract rows 1 to 4 and 7",
    "result": "EXERCISED by three investigators; held",
    "source": "HOLMES.md, MORIARTY.md, BLIND_PASS.md"
  },
  {
    "area": "Base commit behavior",
    "result": "EXECUTED by Holmes only (base binary built from a git archive export)",
    "source": "evidence/holmes/differential.out"
  },
  {
    "area": "CI on the sealed head",
    "result": "REPORTED by the front office: the Rust product preflight workflow (cargo xtask preflight, clippy, tests), Windows, MSRV, fuzz smoke and CodeQL passed; the separate Repository hygiene preflight workflow failed (F-12). Not examined by investigators or the checker.",
    "source": "CI runs on 4ca023d3"
  },
  {
    "area": "docs/rust-standard.md compliance of the new code; docs/testing-standard.md read in full",
    "result": "NOT EXAMINED by any investigator. Both are named in acceptance criterion 5.",
    "source": "HOLMES.md, MORIARTY.md, BLIND_PASS.md reading declarations"
  },
  {
    "area": "Independence of the generated family oracle",
    "result": "LIMITED: meaning comes from list_schema_operations_sdl, which shares the root resolver with the normalizer.",
    "source": "BLIND_PASS.md, Not examined"
  },
  {
    "area": "Other GraphQL implementations reading the extend schema normal form",
    "result": "NOT EXAMINED",
    "source": "HOLMES.md coverage limits"
  },
  {
    "area": "Descriptions and directive arguments below the schema level",
    "result": "Out of scope for the decision; controls show the same defects there",
    "source": "MORIARTY.md, BLIND_PASS.md"
  }
]
```

## Notes

```json
"Round 1 at 4ca023d30aff46613a1502fcdc534c741f9a4d8a. Decision BLOCKED: finding F-1 includes a demonstrated violation of the recorded non-negotiable principle. It is repairable; the path to READY is F-1, F-2, F-6 and F-12, and a new full round at the repaired head. No finding is CRITICAL or HIGH. F-3 and F-4 touch the same principle but are unsettled questions about what counts as one meaning, and predate this change. The front office wrote the three newest commits of the target, and ran three in-place calibrations in its own worktree before a mid-round rule forbade in-place mutation. Holmes and the blind pass edited tracked source in their own worktrees for deliberate faults and restored it, before that rule; Moriarty edited none. Watson recall was written by a new context, not by the first deponent. Follow-up issue numbers in the notes were filed by the front office: 1128, 1129, 1133, 1134. First edition of this case (input 360cb153) drafted CHANGES_REQUIRED with F-9 required; the decision check returned it for adjudication on the bar and on F-9, and this edition records both rulings."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
