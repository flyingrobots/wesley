<!-- case-input-sha256: 21a8bdb2658c77abe123c1d45d00371eb43e7fc1360710517b07f694cf015aaf -->

# Case wesley-pr1101-r1

Decision: CHANGES_REQUIRED.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue #1031 Acceptance: a public lowering fixture covers equivalent integer-form and decimal-form representations of a finite Float outside the signed 64-bit integer range; both lower consistently; the Int type retains its own range checks.",
    "Float defaults (integer-form and decimal-form, including outside i64) lower to finite JSON numbers consistently, on directive arguments, field arguments and input-object fields.",
    "Int keeps its range check.",
    "List-of-Float defaults are handled.",
    "Tests execute behavior; no string-search tests (repository AGENTS.md).",
    "CHANGELOG.md entry matches the actual behavior; the PR description's compatibility and failure-mode claims are accurate.",
    "Author claim to verify if feasible: the tests and fix landed in one commit; RED was replayed by running the branch's test file against main's sources (reported: 20 passed, 3 failed); GREEN at head reported 23 passed, 0 failed."
  ],
  "audience": [
    "PR author and maintainer of flyingrobots/wesley",
    "downstream consumers of wesley-core lowered IR, canonical JSON and registry hashes"
  ],
  "author_overlap": "The front office did not author the PR. The PR author's session may share the same human principal.",
  "authorized_actions": [
    "Read the repository and the GitHub PR/issue (gh read-only)",
    "Build and run tests in the assigned scratch worktree",
    "Write probe files and reports in the assigned write directory and in the assigned scratch worktree",
    "NO pushes, commits, comments, or GitHub writes; NO edits to ~/git/wesley"
  ],
  "authorized_tools": [
    "git (read-only on the main checkout)",
    "gh (read-only)",
    "cargo/rustc",
    "shell utilities",
    "python3.12 at ~/.local/bin/python3.12 for scripts"
  ],
  "budget": "About 40 minutes of investigation per role; bounded cargo test runs (single crate, targeted filters preferred). Stop when the role's material questions are answered.",
  "capabilities": "Fresh subagent contexts via Agent tool: available. Same-agent continuation via SendMessage: available. Separate git worktrees: available. Bounded execution: cargo with timeouts. Remote: gh authenticated (read for investigators).",
  "case_id": "wesley-pr1101-r1",
  "evidence_locations": {
    "base_worktree": "$TMPDIR/… (detached at 4a9b8a91c79142d504bec45305dccf5e326c4072)",
    "head_worktree_readonly_for_holmes_watson": "$TMPDIR/… (detached at 3e3f045c3696381b9cc5737bdbb8ece9386dbcbd)",
    "issue": "https://github.com/flyingrobots/wesley/issues/1031",
    "moriarty_scratch_worktree": "$TMPDIR/… (detached at head; Moriarty may modify it for probes)",
    "pr": "https://github.com/flyingrobots/wesley/pull/1101",
    "pr_body": "$TMPDIR/…"
  },
  "execution": "Local macOS host, no sandbox beyond separate git worktrees; network available (cargo may fetch crates). No credentials needed. Never rm -rf a path built from a shell variable. Bound each cargo run (use -p wesley-core and test filters).",
  "phase": "issued after decision check",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Merge gate: is the PR at the sealed head ready to merge against its acceptance criteria (READY / CHANGES_REQUIRED / INVESTIGATION_REQUIRED / BLOCKED)?",
  "review_series": "github:flyingrobots/wesley/pull/1101",
  "round": 1,
  "scope": "The PR diff and the code paths it touches: default-value lowering for directive-definition arguments, field arguments and input-object fields in wesley-core's Apollo lowering adapter; its effect on lowered IR, canonical JSON and registry/type hashes; the added tests; the CHANGELOG entry and PR description claims. Excluded: unrelated lowering paths, other crates except as consumers of the changed output, release process.",
  "sealed_basis": {
    "base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "commits": [
      "8d29416a chore: start work on #1031",
      "49dcca84 fix(core): lower Float default values using declared type",
      "0d8d5815 docs(changelog): record Float default lowering fix (#1031)",
      "22e7d00f, de7e97c2, 3e3f045c: merges of origin/main"
    ],
    "dirty_inputs": "NONE: detached worktrees at the sealed commits",
    "head": "3e3f045c3696381b9cc5737bdbb8ece9386dbcbd",
    "merge_base": "4a9b8a91c79142d504bec45305dccf5e326c4072",
    "pr_body_snapshot": "evidence/front_office/pr-body.md (sha256 b1d2125afe6128e68a2206146caec648f717119bd064533e442dfac454d1595a, retrieved 2026-12-10T02:43Z)",
    "repository": "github.com/flyingrobots/wesley",
    "toolchain": "rustc 1.100.1 (20ddd0171 2026-11-25), cargo 1.100.1, macOS (Darwin 25.6.0, aarch64)"
  },
  "separation": "Each initial investigator runs in its own fresh context with its own write directory. Worktrees share Git metadata. Holmes and Watson share the read-only head worktree; cargo target directories are shared within a worktree.",
  "target": "GitHub pull request flyingrobots/wesley#1101, 'fix(core): lower GraphQL Float directive defaults using declared type' (closes flyingrobots/wesley#1031). Diff base...head: CHANGELOG.md, crates/wesley-core/src/adapters/apollo/schema_directives.rs, crates/wesley-core/src/adapters/apollo/schema_fields.rs, crates/wesley-core/tests/directive_definitions.rs.",
  "tier": "standard",
  "tier_reason": "Assigned focused; upgraded to standard because the change alters lowered IR and registry-hash output (the PR description itself states hashes change for one input class), making it a compatibility question.",
  "timestamp": "2026-12-10T02:43:01Z",
  "write_directory": "$TMPDIR/… (role-specific)"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 1
- MODERATE: 0
- LOW: 3
- INFORMATIONAL: 0
- UNKNOWN: 0

## Why READY is withheld

```json
[
  "F-1",
  "F-2"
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
    "decision_relevance": "Violates the acceptance criterion that CHANGELOG and PR compatibility claims are accurate, and #1031's 'Ordinary behavior elsewhere is preserved'; HIGH severity prevents READY.",
    "disclosure": "UNDISCLOSED to CHANGELOG readers and PR reviewers",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-1",
    "impact": "Upgrade to this head -> consumers who pin or compare registry hashes or canonical IR for schemas with integer-form Float defaults -> unexpected hash mismatches with no CHANGELOG notice to explain them",
    "intentionality": "UNKNOWN (PR text states the opposite)",
    "mechanism": "Every integer-form Float or [Float] default, not only those outside i64, now lowers through f64. `Float = 1` lowers as 1.0 instead of 1; -0 as -0.0; 9007199254740993 rounds to 9007199254740992.0. Canonical JSON, registry hash and normalized SDL change for ordinary schemas (Holmes probe hash 87c8dd99... at base -> e480e03c... at head; Moriarty probe 5c01ba1f... -> a6ea8538...). The PR body says 'Output for every other input is unchanged'; the CHANGELOG describes only the outside-i64 case; issue #1031 says 'Ordinary behavior elsewhere is preserved'. No test pins the in-range behavior: mutant float-in-range-keeps-i64 (patch sha256 c4e60cea...) passes the PR test file and the full wesley-core suite.",
    "origin": "INTRODUCED",
    "prevalence": "UNKNOWN in the field; no fixture in the repository uses an integer-form Float default inside i64",
    "repair": "R-1, the maintainer chooses one of two options. (a) W-R-1a + W-R-2a + W-R-3a: keep integer JSON for integer-form Float defaults that fit i64, and pin that behaviour. (b) W-R-1b (with E-2 applied) + W-R-2b + W-R-3b, plus the maintainer's recorded acceptance of the hash change (on #1031 or the PR): keep the f64 output, pin it with a test that kills the mutant, and disclose the hash change.",
    "severity": "HIGH",
    "severity_rationale": "Undisclosed compatibility change: registry hashes, canonical IR bytes and normalized SDL change for any schema with an integer-form Float default (a common spelling such as `= 0`), while the PR and CHANGELOG tell consumers nothing changes for them.",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-1, H-C-6",
      "evidence/holmes/probe-base.stdout",
      "evidence/holmes/probe-head.stdout",
      "evidence/moriarty/MORIARTY.md M-A-1, M-A-6, M-A-8, M-F-1",
      "evidence/moriarty/mutant-run-1/result.json",
      "evidence/watson/WATSON_FIRST.md W-F-1",
      "repo:crates/wesley-core/src/adapters/apollo/schema_directives.rs@3e3f045c3696381b9cc5737bdbb8ece9386dbcbd (float_or_list_value_to_json)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Violates the acceptance criterion that the CHANGELOG matches behavior. Wording repair only (W-R-4); the missing range check is out of scope for this PR.",
    "disclosure": "UNDISCLOSED",
    "disposition": "REQUIRED_REPAIR",
    "id": "F-2",
    "impact": "Reading the CHANGELOG -> schema authors and maintainers -> believe out-of-range Int defaults on fields and input fields are refused when they are not",
    "intentionality": "NO",
    "mechanism": "The CHANGELOG ('while Int retains its 32-bit range check') and PR body ('An Int default outside 32 bits is still refused, as before') are written across directive arguments, field arguments and input fields, but only directive-definition defaults are range-checked. Field-argument and input-field Int defaults outside 32 bits lower without error at base and head.",
    "origin": "PRE_EXISTING (missing check); INTRODUCED (inaccurate wording)",
    "prevalence": "All field-argument and input-field Int defaults",
    "repair": "R-2 = W-R-4: limit the Int clause in the CHANGELOG and PR body to directive-definition defaults; file a follow-up issue (W-R-4f) for the missing check.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md M-A-4, M-F-2",
      "evidence/holmes/HOLMES.md H-C-9, H-F-3",
      "evidence/holmes/probe-head.stdout (int_field_arg_big, int_input_field_big)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "#1031 acceptance does not require these paths; overstated PR body text is corrected cheaply by W-R-5 alongside R-1.",
    "disclosure": "UNDISCLOSED",
    "disposition": "FOLLOW_UP",
    "id": "F-3",
    "intentionality": "NO",
    "mechanism": "The PR body's invariant ('Equivalent spellings of the same finite Float value lower to the same IR, canonical JSON and registry hash') is stated without scope. Float values inside input-object literal defaults and directive-application arguments still diverge between integer and decimal form (string vs number), as on base.",
    "origin": "PRE_EXISTING",
    "repair": "W-R-5 (PR body scope sentence) and W-R-5f (follow-up issue for typed lowering of nested and applied Float values).",
    "severity": "LOW",
    "sources": [
      "evidence/holmes/HOLMES.md H-F-2, H-C-8",
      "evidence/holmes/probe-head.stdout (nested_obj_*, usage_*)",
      "evidence/moriarty/MORIARTY.md M-A-2, M-A-3, M-F-3",
      "evidence/watson/WATSON_FIRST.md W-F-2"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "decision_relevance": "Refusal of a non-finite Float is correct behavior; the CHANGELOG mention is folded into R-1 wording; message area is a follow-up (W-R-6f).",
    "disclosure": "DISCLOSED in PR body; UNDISCLOSED in CHANGELOG",
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "intentionality": "YES for the refusal, NO for the message",
    "mechanism": "A non-finite integer-form Float default on a field argument or input field, which base lowered (as a string), is now refused with area 'directive' and message 'Invalid finite float directive argument'. The new refusal is disclosed in the PR body but not in the CHANGELOG, and the message misnames the location. Erratum E-1: base also lowered a non-finite integer-form Float default on a directive-definition argument as a string (Holmes red-base.stdout), so the new refusal covers all three positions, not only field arguments and input fields.",
    "notes": "Scope corrected by E-1.",
    "origin": "INTRODUCED (new refusal path for integer form); PRE_EXISTING (message for decimal form)",
    "repair": "W-R-6f: follow-up issue to report the default's actual location in the error.",
    "severity": "LOW",
    "sources": [
      "evidence/moriarty/MORIARTY.md M-A-5, M-F-4",
      "evidence/holmes/HOLMES.md H-F-4",
      "evidence/watson/WATSON_FIRST.md W-F-3"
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
    "ruling": "HIGH. Holmes proposed HIGH; Moriarty proposed HIGH with MODERATE as a floor; Watson's first deposition held it as a HYPOTHESIS at MODERATE. Execution by Holmes and Moriarty with separate probes confirms the mechanism. The consequence is a silent change to registry hashes and canonical IR for a common schema spelling, which is a compatibility failure under the records' HIGH definition. Holmes and Moriarty read the same source but ran distinct probes; Watson's is source-only corroboration.",
    "subject": "F-1 severity"
  },
  {
    "id": "RU-2",
    "ruling": "SUPPORTED, EXECUTED independently by Holmes and Moriarty: head test file on base 4a9b8a91 sources gave 20 passed, 3 failed (assertion failures); head gave 23 passed, 0 failed. Holmes also ran the full wesley-core suite at head: all pass. The author ran against origin/main at the time; this case used the recorded base.",
    "subject": "Author RED/GREEN claim"
  },
  {
    "id": "RU-3",
    "ruling": "SUPPORTED for the tested values (2^63, +/-2^64, lists, single value for list, field argument, input field). Int range check for directive-definition defaults unchanged. Tests execute behavior; no string-search tests.",
    "subject": "#1031 acceptance for values outside i64"
  },
  {
    "id": "RU-4",
    "ruling": "REQUIRED_REPAIR for wording only: the acceptance criteria require the CHANGELOG to match behavior, and the named reader would take a wrong belief about field Int defaults. Moriarty proposed REQUIRED_REPAIR; Holmes FOLLOW_UP for the missing check. Both are kept: wording now, check as follow-up.",
    "subject": "F-2 disposition"
  },
  {
    "id": "RU-5",
    "ruling": "SURVIVED the PR test file and the full wesley-core suite (Moriarty mutant-run-1, mutant-run-2). KILLED by Watson's proposed option (b) test (run-watson-option-b-pin-kills-mutant: left Some(Number(1)) right Some(Number(1.0)), matching expected_red). Recorded by the front office after checking the failure output.",
    "subject": "Mutant float-in-range-keeps-i64"
  },
  {
    "id": "RU-6",
    "ruling": "Watson's first option-(a)-at-head trial is faulty (stale shared cargo target) and archived; the re-run with a cold target failed as expected. It establishes nothing about the product.",
    "subject": "Watson trial W-P-5"
  },
  {
    "id": "RU-7",
    "ruling": "Fresh-agent checker (evidence/checker/DECISION_CHECK.md) found that every finding, ruling, repair wording and the CHANGES_REQUIRED decision HOLD. The path-to-READY form FAILED, as did the W-R-1b comment; both are corrected by E-2 and E-3. The checker also ran option (a) on the whole crate: 225 passed, 0 failed, so W-R-1a, already VALIDATED for its own test, now also has an EXECUTED full-crate run.",
    "subject": "Decision check"
  },
  {
    "id": "RU-8",
    "ruling": "Not a finding; source only. crates/wesley-core schema_delta/fields.rs line 247 classifies any change to a default value as breaking. Under option (b), diffing IR saved by an earlier release against IR from this head would report breaking changes for integer-form Float defaults. The CLI schema diff lowers both sides with one build and is not affected. If option (b) is chosen, the maintainer should weigh this when accepting the hash change.",
    "subject": "Checker observation: schema_delta"
  },
  {
    "id": "RU-9",
    "ruling": "The fresh-agent recheck (evidence/checker/DECISION_RECHECK.md) found that E-1 to E-5, RU-7, RU-8, the findings, the path to READY and CHANGES_REQUIRED all HOLD. It found the public F-3 sentence and the opening attribution wrong; both are corrected in the filing text using the checker's suggested wording. It also added the E-1 pointer on F-4 and clarified RU-7's wording.",
    "subject": "Decision recheck"
  }
]
```

## Path to READY

```json
[
  "F-1",
  "F-2"
]
```

## Batched follow-ups

```json
[
  "F-3",
  "F-4"
]
```

## Probe triage

```json
[
  {
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "Investigative; superseded by W-R-2a / W-R-1b",
    "source": "evidence/holmes/holmes_probe.rs"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-2",
    "rationale": "M-A-1 case becomes W-R-2a (option a) or W-R-1b (option b); remainder ARCHIVE; apply E-2 before promoting W-R-1b",
    "source": "evidence/moriarty/probes/moriarty_probes.rs",
    "validation": "W-R-1b VALIDATED by execution (passes at head, kills mutant); W-R-2a VALIDATED (RED at head with cold target, GREEN with fix)"
  },
  {
    "disposition": "MINIMIZE_THEN_PROMOTE",
    "id": "P-3",
    "rationale": "Normalized-SDL equality is folded into W-R-1b; the 2^64 normalize case is PROPOSED, not run; the option (a) normalize assertion is also PROPOSED, not run (E-5)",
    "source": "evidence/moriarty/probes/moriarty_normalize_probe.rs"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-4",
    "rationale": "Calibration record for the pinning test",
    "source": "evidence/moriarty/mutant-float-in-range-keeps-i64*.json"
  },
  {
    "disposition": "ARCHIVE",
    "id": "P-5",
    "rationale": "Faulty trial (stale target); corrected by run-watson-option-a-pin-at-head-fresh-target",
    "source": "evidence/watson/run-watson-option-a-pin-at-head"
  }
]
```

## Coverage matrix

```json
[
  {
    "area": "Directive-definition, field-argument, input-field and root-operation Float defaults",
    "covered": "SOURCE and EXECUTED"
  },
  {
    "area": "Int range check",
    "covered": "EXECUTED for directive definitions; field/input Int found unchecked (F-2)"
  },
  {
    "area": "Nested object-literal and directive-application Float values",
    "covered": "EXECUTED (F-3)"
  },
  {
    "area": "Emitters/generated code",
    "covered": "SOURCE only (presence check)"
  },
  {
    "area": "cargo xtask preflight, CLI schema hash/diff end to end, other crates' suites, per-type hashes, user-declared scalar Float",
    "covered": "NOT EXAMINED"
  },
  {
    "area": "Stateful code review",
    "covered": "N/A: pure lowering, no polling, saved evidence or recovery commands"
  }
]
```

## Notes

```json
"Tier upgraded from focused to standard because the change alters IR and hash output. Investigators ran in fresh subagent contexts concurrently; Watson recall continued the same context. No material code revisions occurred during the case, so no fresh blind code pass is required. Frozen testimony digests in frozen-testimony.sha256; WATSON_REPAIRS.md sha256 fa94cbdd3869786f1efe944183f5c34389e13bc0ce333600f09d2b8a4202c538. PATH TO READY: (1) F-1 by R-1, either option (a) [W-R-1a + W-R-2a + W-R-3a] or option (b) [W-R-1b with E-2 + W-R-2b + W-R-3b + the maintainer's recorded acceptance of the hash change]; (2) F-2 by R-2 [W-R-4]; (3) a recheck of the resulting head, including CI and cargo xtask preflight, which this case did not examine. Decision check: FRESH_AGENT. Recommendation: revise and recheck; the revisions are E-1 to E-5, which change no finding status, severity or the decision."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
