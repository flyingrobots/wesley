# Watson first deposition, round 2 (delta basis)

Case: bs-wesley-1107-r2. Target: flyingrobots/wesley PR #1107, delta 7d7e6ad3..cc534ef0 plus the PR body edit. Phase: first deposition. Plain voice.

## Declarations

- **Prior exposure.** I am a fresh context. I did not author the round-1 Watson papers. I read the round-1 case.json findings and the round-1 WATSON_REPAIRS.md repair menu to learn what each prior finding asked for. I did not read round-1 HOLMES.md, MORIARTY.md or DECISION_CHECK.md, and I did not read this round's HOLMES.md, MORIARTY.md, BLIND_PASS.md or other roles' evidence directories.
- **Read.** The role packet; `evidence/front_office/`: pr-1107-snapshot.json (body), pr-body.r1-to-r2.diff, delta.diff, author-r1-response.json, issue-1052.json, issue-1116.json, issue-1117.json, pr-api.json (draft flag, comment count, a search for the strings 1116 and 1117), retrieved-at.txt (2026-12-10T03:07:03Z). From CASE/copy: CHANGELOG.md lines 1-70, the hello target README, `generated_json_artifacts.rs` lines 750-790, and the omitted-capabilities fixture.
- **Ran.** No probes. I ran read-only commands only: `git diff --stat` and `git log` between 7d7e6ad3 and cc534ef0 in the read-only checkout. The delta touches CHANGELOG.md (1 line) and generated_json_artifacts.rs (+9/-2), and nothing else.
- **Could not inspect.** The PR's other four comments (only the author's round-1 response was supplied). The issues' creation times, so I cannot order them against the author's comment. Whether the branch `baker-street/pr-1107`, which both issues cite, exists.

## Audience and questions

| Reader | Question |
| --- | --- |
| Maintainer deciding the merge | Is round 1 addressed, can I tell what remains, and is anything left to do before I merge? |
| Consumer of `schemas/wesley-target-descriptor-v1.schema.json` | Do I need to change anything, and can I tell from the CHANGELOG? |
| External target author | Can I omit the flags, and is there a catch? |

## Per-perspective answers

### Consumer of the published schema

Yes, I can tell what to do from the CHANGELOG alone now. The #1052 entry (CHANGELOG.md line 70) says:
- the two flags are optional;
- `true` is still refused;
- the `$id` is unchanged, so a validator holding an older copy still rejects a descriptor that omits either flag;
- writing both as `false` is valid under every copy;
- `default` is an annotation, and validators do not insert it.

From that I would conclude two things. First, if I validate with a pinned copy, I should refresh it or expect old-copy rejections. Second, a descriptor that passes validation may lack the keys, and I must read absence as `false`. The entry implies the second point rather than stating it, but "optional with `"default": false`" plus "validators do not insert it" gets me there. This resolves round-1 F-2 for this audience.

One small imprecision (W-F-2 below): "JSON Schema validators do not insert it" is written as universal. Ajv with `useDefaults` does insert defaults. The inserted value would be `false`, which is valid and matches the verifier, so this would not lead me to a wrong action.

### External target author

The CHANGELOG gives me the portable choice: write both flags as `false`. The hello target README, which is unchanged since round 1, says the flags are "optional and default to `false`" in both the schema and `target verify`, and that `true` is refused with named diagnostics and exit status 2. That is accurate. However, the README does not say that writing `false` is the form an older schema copy also accepts. A reader who finds only the README would omit the flags and could meet an old-copy validator. Round 1 recorded this as a follow-up (R-3). Issue #1117 carries it, but only in its Scope paragraph; see the maintainer section and W-F-1.

### Maintainer deciding the merge

**Round-1 findings at cc534ef0, read as this audience:**

| Prior finding | What I see now | Resolved for the reader? |
| --- | --- | --- |
| F-1 (test name claims `default` is tested; body joins two promises), REQUIRED_REPAIR | The old test is now two tests: `target_descriptor_schema_accepts_omitted_capability_flags` (fixture valid) and `target_descriptor_schema_refuses_requested_capabilities` (each flag `true` invalid). Each name reads as a sentence about what its body checks. Neither name mentions `default`. The PR body says outright: "No test reads the value of `"default": false`. Removing it, or changing it to `true`, leaves every test green." | Yes. A reader is no longer led to believe the default value is protected. The mutation evidence is REPORTED (author's table); I did not check it. |
| F-2 (CHANGELOG lacks compatibility notes), FOLLOW_UP | Done in cc534ef0, as above. | Yes, for the CHANGELOG reader. The README half (R-3) remains, and is tracked in #1117. |
| F-3 (invariant sentence too broad), FOLLOW_UP | "Invariant affected" is now limited to the two flags, and it names a known disagreement elsewhere (`timeoutMs`). | Yes. |
| F-4 (`timeoutMs: 30000.0` and duplicate keys diverge), FOLLOW_UP | Issue #1116, open. | Tracked. Findable from the issue side only; see W-F-1. |
| F-5 (no test protects the `default` value), FOLLOW_UP | Issue #1117, open, blocked by #1052. The PR body now discloses the gap. | Tracked and disclosed. |

**Can I find the remaining work from the PR?** Not from the PR itself.
- The PR body checklist still reads "Follow-on work is filed as issues (none identified)".
- The author's round-1 response lists R-3, R-4 and R-6 as "Not done in this push" and says of R-6 that its issue was not yet filed.
- Neither the body nor that comment mentions #1116 or #1117. A search of pr-api.json, which includes the body, finds no "1116" or "1117". The other four PR comments were not supplied.

Both issues do point back to PR #1107 and the round-1 review, so a reader who starts from the issue list can follow the trail. A maintainer who starts from the PR is told that no follow-on work exists, and is also told (in the comment) that three follow-ups remain undone. Without opening the issue tracker, I could not tell whether those three are filed. A careful maintainer might re-file R-6 and so duplicate #1116, or might hold the merge waiting for R-3 and R-4, which are follow-ups and do not gate it.

**Is #1117 enough to find R-3?** Partly. The title is "Test that every published schema default is valid against its subschema". The README sentence appears only in its Scope paragraph, and it has no Acceptance checkbox. Someone closing #1117 against its Acceptance list (a single mutation-run checkbox) could close it without the README sentence. The issue's Background also cites "findings F-5 (repair R-4) and R-3". That mixes finding and repair numbering and gives R-3 no finding (it was F-2's README half), so a reader cannot map it back without the case papers.

**Is #1116 enough to find R-6?** Yes. Its title, outcome, acceptance and background all match F-4, and it states its scope against #1052 clearly.

**Other things in the body I read without trouble:**
- "Tests added" separates the bug-fix test (red on main's schema) from the preservation control (green on main, so not red first). It states the stale-binary precaution.
- The CLI mutation is labeled "round 0, in the worktree", and so is visibly outside that precaution. "Round 0" is unexplained jargon, but the label is honest about where the run happened.
- "Failure modes" and "Format and API compatibility" agree with the CHANGELOG.

**Draft state.** The PR is a draft (pr-api.json `draft: true`), and the author said "The PR stays in draft." Nothing tells me what would move it out of draft: the reviews, R-3/R-4/R-6, or something else. This is the maintainer's own process question, and it does not change what the code does.

**Do I need to change anything before merging?** From the reader's side, the required round-1 item (F-1) is addressed as described. What remains for me is bookkeeping: the PR does not point to its follow-ups, and the body's "none identified" line is now wrong.

## Cited observations

### W-F-1: The PR does not point to its filed follow-ups, and its checklist says none exist

| Field | Value |
| --- | --- |
| Related | Prior F-2 (R-3 README half), F-4 (R-6), F-5 (R-4); acceptance criterion "Docs and CHANGELOG match the behavior" (not directly); author's round-1 response |
| Status | CONFIRMED (text facts) |
| Basis | SOURCE |
| Evidence | pr-1107-snapshot.json body, Checklist: "Follow-on work is filed as issues (none identified)". author-r1-response.json: "Not done in this push: R-3 ..., R-4 ..., R-6 (file an issue ...)". No "1116"/"1117" in pr-api.json. issue-1116.json and issue-1117.json both cite PR #1107. issue-1117.json carries the README sentence in Scope only, with no Acceptance item. |
| Impact | A maintainer reading the PR → believes no follow-ups exist, or that R-6 is unfiled → duplicates #1116, or delays the merge for follow-up work. An implementer working from #1117's Acceptance list → may close it without the README sentence, leaving target authors without the portability note. |
| Severity | LOW. This is bookkeeping and findability. No behavior or contract is affected. |
| Prevalence | UNKNOWN. The four unsupplied PR comments may link the issues. |
| Origin | INTRODUCED: the "none identified" line predates the issues and was not updated. |
| Disclosure | The follow-up work is disclosed in the comment; the issue links are UNDISCLOSED in the PR as supplied. |
| Next check | Read the PR's other comments for links to #1116 and #1117. |

### W-F-2: The CHANGELOG states default non-insertion as universal

| Field | Value |
| --- | --- |
| Status | CONFIRMED (text); impact none identified |
| Basis | SOURCE, INFERENCE |
| Evidence | CHANGELOG.md line 70: "JSON Schema validators do not insert it into the descriptor." Round-1 F-5 records Ajv `useDefaults` as a defaults-applying consumer (INFERENCE there, not executed). |
| Impact | None identified. A consumer whose validator inserts defaults gets `false`, which is valid and matches the verifier. |
| Severity | INFORMATIONAL |

## Limits

- This is a simulated reading, not a usability study.
- I did not verify any test result or mutation claim. The author's red/green table and gate results remain REPORTED.
- I did not re-read unchanged files (schema, target.rs, CLI tests, fixture) except the README and fixture I opened. The delta stat shows they did not change.
- I could not see the PR's other four comments or when the issues were created. W-F-1's prevalence depends on both.
