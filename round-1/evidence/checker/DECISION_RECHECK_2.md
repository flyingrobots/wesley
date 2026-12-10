# Decision recheck 2: wesley-pr1101-r1

- Reviewer basis: FRESH_AGENT, the same context as `DECISION_CHECK.md` and `DECISION_RECHECK.md`. Both are unchanged.
- Scope: only the changed text the front office named. That is F-4's `notes`, RU-7 and RU-9 in `case.json`; the F-1 normalized-SDL bullet, the F-2 attribution and the F-3 sentence in `filing/current-findings.md`; and the opening of `filing/case-post.json`.
- Edition: I recomputed the canonical digest of `case.json` as 21a8bdb2658c77abe123c1d45d00371eb43e7fc1360710517b07f694cf015aaf. It matches the header of `papers/CASE_FILE.md`.
- No new execution. The evidence is as cited in the earlier checks.

| Item | Result | Evidence and notes |
| --- | --- | --- |
| F-4 `notes`: "Scope corrected by E-1." | HOLDS | It gives the visible pointer the records require. |
| RU-7 rewording | HOLDS | W-R-1a was VALIDATED for its own test, and checker run K-2 added an EXECUTED full-crate run (225 passed, 0 failed). The enums are now used correctly. |
| RU-9 | HOLDS | It accurately summarizes `DECISION_RECHECK.md`: E-1 to E-5, RU-7, RU-8, the findings, the path to READY and the decision held. The F-3 sentence and the opening attribution were corrected. |
| current-findings F-1: "Normalized SDL also changes ... Moriarty ran this." | HOLDS | Moriarty `probes/norm-base.stdout` and `norm-head.stdout`. Checker K-1 also saw it at head. |
| current-findings F-2: "Moriarty ran those exact inputs, and Holmes ran the same positions with the values swapped." | HOLDS | `moriarty_probes.rs` lines 72-73 and their base and head output; `holmes_probe.rs` lines 51-52. |
| current-findings F-3 sentence | HOLDS, with a precision nit in my own earlier wording | Integer and decimal forms still differ through the untyped path, and an in-range value lowers to an integer: both are correct. "an integer-form value beyond the 64-bit range lowers to a string" is exact only for values at or above 2^64, or below -2^63. Values in (2^63 - 1, 2^64) lower to a `u64` integer number, not a string (base `directive_value_to_json`: `i64`, then `u64`, then string). Optional fix: "beyond the unsigned 64-bit range". The sentence's conclusion, that the forms differ, holds either way. |
| case-post opening: no @-mention; "This pull request fixes #1031"; the before and after mechanism; "The maintainer asked for a merge-gate review." | HOLDS | The mechanism is as checked before (`red-base.stdout`; source diff). The case header records the requested decision as a merge gate and the maintainer as the audience. Who made the request is a front-office fact that the case evidence does not record; the sentence names no account. No @-mentions remain in `filing/` apart from GraphQL directive names. |

## Recommendation

**Issue as drafted.** Optionally, change "beyond the 64-bit range" to "beyond the unsigned 64-bit range" in the F-3 sentence. That edit would not need another recheck.
