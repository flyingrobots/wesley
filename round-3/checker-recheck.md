# Decision recheck, case wesley-pr1130-r6 (round 3)

Plain voice. Basis: FRESH_AGENT, the same context as checker/DECISION_CHECK.md, which stays frozen. This recheck examines front/case.json edition 7bcde2e5…9410 and covers only the material that changed. Executed: nothing. Every result below comes from inspecting the source.

| ID | Result | Evidence |
| --- | --- | --- |
| F-9 | HOLDS | Its mechanism, severity and disposition match docs/ci.md#L97 and acceptance criterion 4. Calling the gate change "optional" is sound. |
| F-18 | FAILS (count) | The record says "nine places". Nine is the number of `Error::Usage(format!` in packaged_tests.rs, and four of those have no source (L120, L135, L157, L180). Five calls stringify a source: L52, L65, L151, L176, L191. Correct it to five. The finding itself stands. |
| R-4 | FAILS as worded | `crate::Error` (main.rs L223-233) has no variant that can hold a source. Converting "into crate::Error at the module boundary" therefore means `Usage(String)`, which only moves the stringification to a later point. Rule 9.2's "a facade may aggregate" allows one aggregate type, but 9.4 still applies to that type. The proposed unit test checks only the module type, so it would pass while the boundary still drops the source. The repair must say that the boundary preserves the source: for example, one new `crate::Error` variant carrying `Box<dyn std::error::Error + Send + Sync>` and returning it from `source()`. The test must assert the source after conversion. This touches main.rs but stays bounded. RUL-5's phrase "within its own code" should allow it. |
| R-5 | FAILS (residual false claim) | The added clauses for above-the-root and absolute paths are true, and so is "when no test passed" (`require_tests_ran`). One claim stays false: "fails when a test … reads". The gate runs plain `cargo test` (L85-90), which builds no bench and no non-default feature, so a read inside one of those passes the gate. The PR body (L80) discloses this; docs/ci.md does not. Add "among the targets plain `cargo test` builds". |
| R-1 | HOLDS | The softening is faithful to §13. |
| R-3 / F-15 | FAILS (record) | R-3 is now marked required, but F-15 stays FOLLOW_UP, its decision relevance is unchanged, and it is still listed under batched follow-ups. F-15 should be REQUIRED_REPAIR, conditional on the other repairs landing, and appear on the path. |
| RUL-3 | HOLDS | It matches DECISION_CHECK.md. |
| RUL-5 | HOLDS, subject to R-4 | It holds once R-4 is reworded so the source survives the boundary. |
| P-5 | HOLDS | |
| CE-1 to CE-4 | HOLD | Add an erratum for the F-18 count. |
| Path to READY | FAILS | `path_to_ready` omits F-15/R-3. |
| Decision CHANGES_REQUIRED | HOLDS | No finding is CRITICAL or HIGH, and every repair is bounded. |

## Recommendation

Revise and recheck. Reword R-4 and R-5, correct the F-18 count, and make F-15 required and put it on the path. The decision value stays CHANGES_REQUIRED.
