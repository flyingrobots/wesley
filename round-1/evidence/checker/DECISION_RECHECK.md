# Decision recheck: wesley-pr1101-r1

- Reviewer basis: FRESH_AGENT, the same context that wrote `DECISION_CHECK.md`. That file is frozen and unchanged (sha256 2bae45ae8929f1d3a18a666fcc507e7d2f947056428382594d90ae4d8bd73c05). This recheck is therefore not independent of my first check. It checks the front office's changes and the public filings against the evidence.
- Edition rechecked: `case.json`, whose canonical digest I recomputed as f425f84486af959ac079590b9fae4100f8b47c1a598da6e3cbe8df864043d372. It matches the header of `papers/CASE_FILE.md` and `papers/ERRATA.md`. The prior edition, 04e78126..., is retained under `papers/versions/`.
- Filings rechecked: `filing/current-findings.md`, `filing/case-post.json`, `filing/formal-review.json`.
- Draft decision: CHANGES_REQUIRED, unchanged.
- Live PR state, read with `gh api repos/flyingrobots/wesley/pulls/1101` (read-only): open, head 3e3f045c3696381b9cc5737bdbb8ece9386dbcbd, base 4a9b8a91c79142d504bec45305dccf5e326c4072, title unchanged. The API body differs from the snapshot only by the trailing newline that `gh pr view` adds.
- No new builds or tests. The evidence is the same as in `DECISION_CHECK.md`, plus source reads of head `schema_directives.rs` lines 108-120, CHANGELOG line 70, Moriarty `probes/moriarty_probes.rs` lines 69-80 and its `base.stdout`/`head.stdout`, and `~/.agents/skills/baker-street/scripts/formal_review.py`, which shows how `body_sha256` is computed.

## Changed items in the record

| ID | Result | Notes |
| --- | --- | --- |
| E-1 | HOLDS | Matches E-C-1 and `red-base.stdout`. The original F-4 mechanism is preserved, as append-only errata require. **However,** `CASE_FILE.md` renders F-4's original mechanism with no visible pointer to E-1, and the records require visible pointers in rendered wrappers. ERRATA.md is a separate paper. Proposed fix: add `"notes": "Scope corrected by E-1"` to F-4. Minor; it does not affect the decision. |
| E-2 | HOLDS | Accurate. The issue snapshot `evidence/moriarty/probes/issue-1031.txt` supports it. |
| E-3 | HOLDS | The path to READY is now stated in one place (`notes`, "PATH TO READY"). R-1 and R-2 are defined in the findings' `repair` fields. Option (b)'s human gate and the CI/preflight recheck are named. The rendered "Path to READY" section still lists only F-1 and F-2, which is the builder's format, and the notes complete it. |
| E-4 | HOLDS | CHANGELOG lines 189-190 carry the bold text and regenerate instruction. |
| E-5 | HOLDS | P-3's rationale now carries it. |
| RU-7 | HOLDS | It accurately summarizes my check, including the two failures and their correction. Wording nit: "strengthens W-R-1a's validation to EXECUTED" mixes the enums. W-R-1a was already VALIDATED; the new evidence adds an EXECUTED full-crate run. Not material. |
| RU-8 | HOLDS | It matches `schema_delta/fields.rs` line 247 (`breaking: true`, Major) and `wesley-bin/src/schema.rs` (both sides lowered by one build). It is correctly labelled source-only and not a finding. |
| Findings F-1 to F-4: severity, status, disposition | Unchanged, HOLD | The same as checked before. |
| Decision CHANGES_REQUIRED | HOLDS | No change in evidence. |

## Filings: factual claims

### current-findings.md

| Claim | Result | Evidence |
| --- | --- | --- |
| Outside i64, integer and decimal forms lower to the same IR, canonical JSON and registry hash; the RED/GREEN claim reproduced | HOLDS | PR tests at head; `red-base.stdout` 20/3; `green-head.stdout` 23/0. |
| In-range integer-form defaults change; "Output for every other input is unchanged" is in the PR; the CHANGELOG is silent | HOLDS | Holmes and Moriarty base/head probes; PR body snapshot; CHANGELOG line 70. |
| F-1 bullets: `1`→`1.0`; `[1, 2]` and `0` likewise; `-0`→`-0.0`; 2^53+1 rounds; canonical JSON, hash and normalized SDL change; hash 87c8dd99…→e480e03c… | HOLDS | Holmes `probe-*.stdout`, Moriarty `probes/*.stdout` and `norm-*.stdout`. Normalized SDL was run by Moriarty, not Holmes, so "Holmes and Moriarty each ... confirmed the following" is true jointly, not for each person and each bullet. Nit only. |
| #1031 says "ordinary behavior elsewhere is preserved" | HOLDS | The issue's "Safe intermediate state" section. |
| The mutant restores the base output for in-range integers, and passes the PR test file and the whole suite | HOLDS | The patch is identical to base's `i64` branch; mutant-run-1 and mutant-run-2. |
| Option (a) test: what it pins; fails at head (got `1.0`, expected `1`); passes with the change | HOLDS | `run-watson-option-a-pin-at-head-fresh-target`, `run-watson-option-a-pin-with-fix`, and checker K-2 (whole crate). |
| Option (b) test: checks IR, hash and normalized SDL; passes at head; kills the mutant with `left: Some(Number(1))`, `right: Some(Number(1.0))` | HOLDS | `run-watson-option-b-pin-*`. |
| "as earlier hash-changing entries do" (regenerate instruction) | HOLDS | CHANGELOG line 189 ("must regenerate what it holds"). |
| W-R-1b comment correction; `schema_delta` note marked source-only | HOLDS | E-2 and RU-8. |
| F-2: CHANGELOG and PR quotes; `q(a: Int = 2147483648)` and `input I { f: Int = 9223372036854775808 }` lower at base and head, "which Holmes and Moriarty both ran" | HOLDS, nit | Moriarty ran exactly these two inputs at base and head (`moriarty_probes.rs` lines 72-73; `base.stdout` and `head.stdout` line 15-16). Holmes ran the same class with the values swapped (`ok(x: Int = 9223372036854775808)`, `input R { n: Int = 2147483648 }`). The checker ran the two quoted inputs at head. |
| Path to READY 1-3 | HOLDS | Matches `notes` and E-3. |
| **F-3: "`Float` values inside input-object literal defaults (...) and in directive applications still lower to a string in integer form and a number in decimal form"** | **FAILS (wording too broad)** | Only integer-form values beyond `u64` (or below `i64::MIN`) lower to a string. Base's untyped path lowers values in `i64` as integer numbers and values in (i64::MAX, u64::MAX] as `u64` numbers. Example: `{max: 1}` lowers to `1`, against `1.0` for the decimal form; Watson W-R-5f says the same, and the evidence is base `directive_value_to_json` with the unchanged untyped path at head. The spellings still differ throughout, so the finding stands, but the sentence states the mechanism wrongly for most values. Proposed text: "...still lower through the untyped path, so their integer and decimal forms still differ: an integer-form value beyond the 64-bit range lowers to a string, and an in-range one to an integer rather than a float." |
| F-4: the refusal covers all three positions; base lowered such a default as a string; area and message as quoted; both R-1 CHANGELOG texts mention it | HOLDS | E-1; Holmes, Moriarty M-A-5, checker K-1; W-R-3a and W-R-2b texts. |
| Checks list (RED 20/3, GREEN 23, full suite, one commit `49dcca84`, Int guard, checker 225/0, no string-search tests) | HOLDS | As in `DECISION_CHECK.md`. |
| Not examined list; emitters only check whether a default is present (source) | HOLDS | Coverage matrix; `git grep` shows only `default_value.is_some()` in the emitters. |
| No machine paths or host names | HOLDS | grep of `filing/` for `/Users`, `/private`, `.local`: none. |

### case-post.json

| Claim | Result | Notes |
| --- | --- | --- |
| "@flyingrobots asked for a review of a fix for #1031" | UNRESOLVED | Nothing in the case evidence records who requested the review. The header lists the maintainer as the audience. `flyingrobots` is a real login: it is the issue author in the snapshot, and the mention will notify it. Confirm that the user requested it, or rephrase it without the mention. |
| Before the fix: outside i64, integer form lowered to a string or a `u64` integer; the decimal form to a number; different IR and hashes | HOLDS | `red-base.stdout` (`Number(9223372036854775808)`, `String("18446744073709551616")`). |
| The PR routes `Float` defaults on the three positions through the declared type | HOLDS | Source diff (`argument_parts_from_input_value`, input-field path). |
| verdict CHANGES_REQUIRED; closing text | HOLDS | Consistent with the record. |

### formal-review.json

| Claim | Result | Notes |
| --- | --- | --- |
| `basis.base` 4a9b8a91…, `title` | HOLDS | It matches the live PR. |
| `basis.body_sha256` 78b64e3f… | HOLDS | I recomputed it exactly as `formal_review.py` does (`sha256(pull['body'].encode('utf-8'))` from the API): 78b64e3fac7ef1eef3ae1e2b2f92b238f5441774e2559b6c52baf2c2e252abac. It differs from the snapshot digest b1d2125a... only because `gh pr view` appends a newline. Same content. |
| Summary text | HOLDS | Consistent with F-1 and F-2. |
| Inline comment on `schema_directives.rs` line 113 | HOLDS | Head line 113 is the `cst::Value::IntValue(int_value) =>` arm of `float_or_list_value_to_json`, which is a changed line. The claims match F-1 evidence. "restores the i64 branch" is accurate. |
| Inline comment on `CHANGELOG.md` line 70 | HOLDS | Line 70 is the new #1031 entry. The F-1 and F-2 statements match the evidence. |

## Recommendation

**Revise and recheck, narrowly.** The record is ready to issue. In the filings:

- Fix the F-3 sentence in `current-findings.md`. It is a public statement of mechanism that is false for most values.
- Settle the "@flyingrobots asked for a review" attribution in `case-post.json`, or reword it without the mention.

Optionally, add the E-1 pointer to F-4 in the record. Every other item holds. After these edits, only a check of the changed sentences is needed; the decision CHANGES_REQUIRED and the path to READY stand.
