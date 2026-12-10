"""Apply the decision checker's errata to case.json (edition 3)."""
import json
import sys

path = sys.argv[1]
c = json.load(open(path))
H = "dc4928fdcc1148c68827347b52df6a5600d79f5f"
for f in c["findings"]:
    i = f["id"]
    if i == "F-1":
        f["basis"] = ["EXECUTED", "SOURCE", "INFERENCE"]
        f["notes"] += " Errata E-2: that #1115 would turn this into an error, and the effect on the CLI and emitters, are INFERENCE; only the library entry points were executed for this document."
    if i == "F-2":
        f["mechanism"] = "A behavior rule introduced by this change has no test: without a schema definition, only OBJECT types named Query, Mutation or Subscription are implicit roots. At base `interface Query` yields a listed query operation; no shipped test fails on that, and mutant implicit-roots-accept-any-type-kind (Moriarty) and blind-pass mutation m5 pass the shipped file and the whole wesley-core suite. The documented last-binding-wins rule is also unpinned (mutant root-binding-first-wins survives), but that behavior is unchanged from base. Behavior at the head is correct."
        f["notes"] = "Origin INTRODUCED. Contracts not met (checker, corrected basis, E-3): AGENTS.md Working (write the test first and watch it fail) and the testing standard red-first position, and the recorded acceptance criterion that the tests would fail on the unfixed code. Required part (R-1): a test that a non-object type of a default name is not an implicit root; its oracle is the GraphQL type-system rule that root operation types are object types, and it must not claim the specification as oracle for accepting such a document. The last-wins pin is not required: unchanged from base, and flyingrobots/wesley#1115 plans to replace it. Already merged, so R-1 goes to a follow-up issue."
    if i == "F-3":
        f["mechanism"] = "The new test file departs from the binding docs/testing-standard.md. (a) Rule 3: three test names join behaviors with \"and\" (explicit_schema_roots.rs L143, L195, L333). (b) Separately, the omission tests drive up to three entry points each, so a first failing assertion hides the later ones. (c) Rule 6: six of nine tests carry no oracle statement in the file; the pull request body states one oracle for the whole file (GraphQL specification sections 3.3.1 and 3.3.2), and rule 6 does not say where the oracle must be stated."
        f["notes"] = "Origin INTRODUCED. Required part (R-2): (a) only, split or rename the three tests, since rule 3 says needing \"and\" in a name means two tests and AGENTS.md makes the standard binding on new code. (b) and (c) are FOLLOW_UP: (c) is UNRESOLVED as a violation (checker), ruling RU-6. No behavioral consequence. Already merged, so R-2 goes to a follow-up issue."
    if i == "F-5":
        f["basis"] = ["SOURCE", "EXECUTED", "INFERENCE"]
        f["notes"] += " Errata E-4: only `emit rust` was run, with the debug binary built at dc4928fd by the front-office preflight (target/debug/wesley in the retro worktree); the other emitters were not run."
    if i == "F-7":
        f["notes"] = "Mostly PRE_EXISTING wording. W-F-5 (emitted code) was partly answered by the front-office emit rust probe and folded into F-5; other emitters not run. Ruling RU-5 covers the capitalized diagnostic."


def F(i, sev, basis, disp, mech, src, notes):
    return {"id": i, "severity": sev, "status": "CONFIRMED", "basis": basis, "disposition": disp,
            "mechanism": mech, "sources": src, "notes": notes}


c["findings"] += [
    F("F-8", "MODERATE", ["EXECUTED", "SOURCE", "REPORTED"], "FOLLOW_UP",
      "schema_id (the registry hash of the IR) records no root bindings. `type Query {ping} type Mutation {doThing}` with implicit roots and the same types under `schema { query: Query }` have the same hash (95d39bd3...12d0 from `wesley schema hash` at the head), yet after this change one lists and compiles the mutation and the other refuses it.",
      ["front_office/emit-probe (implicit.hash.out, explicit.hash.out, *.ops.out; EXECUTED at " + H + ")",
       "checker/DECISION_CHECK.md (carry-over of round-1 F-8, source at apollo.rs L252)",
       "origin/baker-street/pr-1106:round-1/case.md (F-8, REPORTED)"],
      "Carried over from round 1 on the checker's return; this round's blind investigators did not raise it and the header did not direct them to hashes. Origin EXPOSED: the IR never recorded roots; this change made the two documents behave differently. Harm needs a consumer that admits artifacts by schema_id alone (HYPOTHESIS, round 1). Already tracked: flyingrobots/wesley#1121 (open). No new issue filed."),
    F("F-9", "MODERATE", ["EXECUTED", "REPORTED"], "FOLLOW_UP",
      "normalize_schema_sdl renders from the IR and writes no schema block: the explicit query-only document normalizes to the same text as the implicit one (`wesley normalize-sdl` at the head), so reading the normalized text back gives a mutation root the original does not have.",
      ["front_office/emit-probe (implicit.norm.out, explicit.norm.out; EXECUTED at " + H + ")",
       "checker/DECISION_CHECK.md (carry-over of round-1 F-9)",
       "origin/baker-street/pr-1106:round-1/case.md (F-9, REPORTED)"],
      "Carried over from round 1 on the checker's return. Excluded from flyingrobots/wesley#1040 by its Out of scope section; the normalizer itself is unchanged, but this change is what makes the erased distinction behavioral (EXPOSED). Already tracked: flyingrobots/wesley#1035, the subject of open PR #1104. No new issue filed."),
]
c["errata"] = [
    {"id": "E-1", "timestamp": "2026-12-10T05:20:00Z",
     "original": "Moriarty mutant extension-subscription-binding-dropped, presented as a test of the extension subscription pin",
     "correction": "The mutant was mis-aimed and establishes nothing about the tests.",
     "reason": "Moriarty found the patch did not touch the path he intended.",
     "evidence": "moriarty/MORIARTY.md (errata section), moriarty/mutants",
     "affected": "none; the extension-bound subscription pin is not mutation-calibrated (coverage limit)"},
    {"id": "E-2", "timestamp": "2026-12-10T05:50:00Z",
     "original": "Draft F-1: #1115 would turn this into an error",
     "correction": "Labeled INFERENCE; CLI and emitter effect for this document not executed.",
     "reason": "Decision check", "evidence": "checker/DECISION_CHECK.md", "affected": "none"},
    {"id": "E-3", "timestamp": "2026-12-10T05:50:00Z",
     "original": "Draft F-2 and RU-2 cited testing standard rule 4",
     "correction": "Rule 4 covers assertions that exist. The contracts not met are the red-first rule (AGENTS.md Working; testing standard) and the recorded criterion that tests fail on the unfixed code.",
     "reason": "Decision check", "evidence": "checker/DECISION_CHECK.md",
     "affected": "F-2 basis; decision value unchanged"},
    {"id": "E-4", "timestamp": "2026-12-10T05:50:00Z",
     "original": "Draft notes: origin/main 713a6cd0 touches none of the four changed files; W-F-5 resolved",
     "correction": "713a6cd0 does touch CHANGELOG.md: the #1040 entry is byte-identical and moved from L70 to L71; README, source and test file are untouched. W-F-5 is answered for emit rust only.",
     "reason": "Decision check", "evidence": "checker/DECISION_CHECK.md; git diff dc4928fd 713a6cd0",
     "affected": "none"},
    {"id": "E-5", "timestamp": "2026-12-10T05:50:00Z",
     "original": "Draft reckoning: MODERATE 0",
     "correction": "Two MODERATE findings of round 1 (now F-8, F-9) are open at the merged head and were absent from the draft; adopted after front-office execution.",
     "reason": "Checker consulted prior rounds after forming its own view",
     "evidence": "checker/DECISION_CHECK.md; front_office/emit-probe",
     "affected": "finding counts; decision value unchanged"},
    {"id": "E-6", "timestamp": "2026-12-10T05:50:00Z",
     "original": "Holmes and Moriarty each used one mutant name for different patch bytes",
     "correction": "The names are per-investigator in this round; cite mutants as holmes/<name> and moriarty/<name>.",
     "reason": "Records rule on mutant names", "evidence": "holmes and moriarty evidence directories",
     "affected": "none"},
]
c["rulings"] = [r for r in c["rulings"] if r["id"] not in ("RU-2", "RU-4")] + [
    {"id": "RU-2", "text": "F-2 (R-1) and F-3 part (a) (R-2) are REQUIRED_REPAIR at LOW severity: each fails a recorded contract (red-first and tests-fail-on-unfixed-code for F-2; testing standard rule 3 for F-3). Had this round run before the merge, the decision would have been CHANGES_REQUIRED. The change is merged; the repairs go to a follow-up issue, and this case asks for no revert."},
    {"id": "RU-4", "text": "Round 3 exceeds the default round budget of 2. Round 1 (full, at e909533f) had no CRITICAL or HIGH finding. Round 2 was a verification of the round 1 repairs at f1568268, posted as READY, not a full round. The owner explicitly commissioned this retrospective full round."},
    {"id": "RU-5", "text": "The capitalized diagnostic (rust standard 9.5) is FOLLOW_UP, not required: the text matches every neighboring message in the module, is quoted in CHANGELOG and asserted by tests, and changing one message alone would make the set inconsistent. It goes in the batched issue."},
    {"id": "RU-6", "text": "F-3 part (c): whether an oracle stated once in the pull request body satisfies rule 6 is left UNRESOLVED and is not required; adding per-test oracle lines is in the batched issue."},
    {"id": "RU-7", "text": "F-8 and F-9 adopted from round 1 at their round-1 severity (MODERATE) and disposition (FOLLOW_UP). Both have open tracking issues (flyingrobots/wesley#1121; flyingrobots/wesley#1035), so no duplicate issue is filed. Neither is CRITICAL or HIGH, so neither changes the decision."},
]
c["path_to_ready"] = ["F-2", "F-3"]
c["notes"] = (
    "Retrospective: the change merged as " + H + " before this round ran. Path to READY: R-1 (TEST, F-2): a test through list_schema_operations_sdl that a non-object type named Query/Mutation/Subscription is not an implicit root, shown red against mutant implicit-roots-accept-any-type-kind; R-2 (TEST, F-3a): split or rename the three tests whose names join behaviors with and. Both PROPOSED, scope FOLLOW_UP because the change is merged. "
    "No CRITICAL or HIGH finding. Two MODERATE findings (F-8, F-9) carried from round 1, both already tracked. No defect found in root resolution for the valid schemas examined (three finite probe matrices and an unchanged 47-fixture sweep). "
    "Front-office executed evidence: cargo xtask preflight exit 0 at the head (front_office/preflight-dc4928fd.log); prettier check exit 0 (front_office/prettier-dc4928fd.txt); 10 of 10 GitHub check runs success (front_office/check-runs-dc4928fd.tsv). "
    "Current origin/main (713a6cd0): its diff from the head leaves the README, source and test file untouched and moves the unchanged #1040 CHANGELOG entry from L70 to L71, so every finding applies there by source comparison; nothing was re-executed on 713a6cd0. "
    "Coverage limits: graphql-js read at one version, not executed; only emit rust run, at the head only; CLI not run at base; CLI and emitter effect of the F-1 document not executed; the extension-bound subscription pin and the two control tests are not mutation-calibrated; the bound-but-undefined root path has no test; Node package, Wasm bridge and fuzz targets not examined; the Codex bot review on the pull request did not complete. "
    "Carry-over note: the shipped test at explicit_schema_roots.rs L107 uses a schema with no query root and will need a new expectation when flyingrobots/wesley#1115 lands."
)
json.dump(c, open(path, "w"), indent=2)
