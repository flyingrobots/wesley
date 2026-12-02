# Decision check for Wesley PR 900

**CHANGES_REQUIRED holds.** This check covers the renewed examination at
`b36a94a10563f2877f9f6d78717ddb788d19b7fa` with base and merge base
`34d1df25289aad74b7fe9ebd72324d5a4d35b8b4`. The renewed repairs are R-9, R-10,
and R-11. The maintainer still owns the earlier documentation, test-results
summary, and fixture cleanup.

Reviewer basis is `FRESH_AGENT`. I joined for the decision check, received
prior findings and the proposed decision with the draft, and had no part in
writing the subject or producing the initial testimony. I read the frozen
Holmes, Moriarty, Watson and Watson recall papers, the case, the compact and
formal drafts, the saved pull request and maintainer note, the replay script
and transcript, relevant check receipts, and pinned source and standards.
I ran read-only Git object and ancestry checks, a body digest, and a source
line count. The build, replay, focused tests, preflight, and signing control
are front-office executions inspected through their retained receipts.

| Obligation | Result | Evidence and limits |
| --- | --- | --- |
| Sealed basis | HOLDS | Detached head, merge base, and prior-head ancestry agree. The exact saved PR body, hashed without an added newline, gives `0de85be1216a5763905963bd8f411ebfd8bd14e065ba8fbb4d223c283d1122e7`. The amended canonical edition is `83a57d732bd799c35fecf0e4269292d9bf32bd7ed2799bb16142f5fe15936b42`. |
| F-2 / R-2 | HOLDS | The paired replay extracts the locator from stderr. The prior nested and absolute forms produced exit 128 on `git show`. The candidate returned the expected expression and `git show` returned the exact malformed blob for the three fixture invocations. This covers the same repository and the recorded revision at read time. [Replay](evidence/case/replay.log) |
| F-3 / R-3 | HOLDS | The same fixture moves the undefined explicit query root diagnostic from the operation file to the schema file. The malformed operation still names its file, and the valid pair still gives `Query.ok`. Other invalid schema relationships are outside the assurance. [Replay](evidence/case/replay.log) |
| F-4 / R-4 | HOLDS | `fmt.status`, `checks/focused.status`, and `checks/preflight.status` each record exit 0. The focused log records five CLI and four core tests. Preflight runs workspace and lean-core checks and finishes the actual documentation replay and generated-reference comparison. These are local receipts. [Checks](evidence/case/CHECKS.md) |
| F-7 | HOLDS | The CLI no longer lowers SDL ahead of the helper. The helper lowers once and parses separately for root extraction. No timing claim follows. `crates/wesley-cli/src/main.rs:468–484`, `crates/wesley-core/src/adapters/apollo.rs:1202–1209`. |
| F-9 / R-9 | HOLDS | I counted 3,175 nonblank, non-line-comment lines at the base and the prior head, and 3,217 at the candidate. None of the three blobs contains a block comment delimiter. Growth of 42 lines violates `docs/rust-standard.md:549–553` for a file already over its limit and contradicts saved PR body line 64. R-9 should preserve public paths and behavior and verify that the extraction leaves the adapter at or below 3,175 without moving excess into another oversized file. |
| F-10 / R-10 | HOLDS | `checks/git-signing.status` records exit 101. The log stops at fixture `git commit` with `gpg failed to sign the data`, before the CLI diagnostic assertions. This is a false test failure under controlled ambient signing, against the hermeticity requirement in `docs/testing-standard.md:224–235`. Retest ordinary and controlled signing after fixture isolation. [Signing control](evidence/case/CHECKS.md) |
| F-11 / R-11 | HOLDS | The crate-root export `resolve_operation_selections_with_schema_input` is fallible and lacks `# Errors`, required by `docs/rust-standard.md:318–336`. Source traces the prior wrapper through `require_type` and the candidate wrapper through the new selected-root guard and `.map_err(\|failure\| failure.error)`. For the explicit undefined query-root witness the wrapper still returns `WesleyError::LoweringError`, with changed `area` and message. The paired replay corroborates the CLI only. The sealed PR body’s compatibility section omits the Rust change. Document the observed values and scope, and update the PR and changelog. |
| Prior F-1, F-5, F-6, F-8 | HOLDS | The saved maintainer note assigns docs, the test-results summary, and fixture cleanup to the maintainer. The note leaves those earlier obligations open. R-10 and R-11 can cover overlapping parts. The PR test evidence must still distinguish authoring-time knowledge from the review-time replay. |
| Paired replay disposition | HOLDS | `ARCHIVE` preserves an independent CLI exercise with a valid-input control and byte comparison on renewed Git lookups. Each historical exit 128 is an observation in the log. The script requires the former nested and absolute locators to differ from the expected locator. |
| Signing-control disposition | HOLDS, PROPOSED | `MINIMIZE_THEN_PROMOTE` is reasonable once fixture isolation passes the same integration assertions under ordinary and controlled signing. The present receipt proves a setup dependency. It supplies neither a passing controlled check nor a validated promoted test. |

The amended decision and formal-review summary agree. The new public helper’s
Rustdoc and the observed legacy error values both need an accurate account.
The three renewed finding/repair pairs are bounded obligations. The former
maintainer-owned obligations remain relevant to overall readiness. Other
platforms, arbitrary Git path forms, complete invalid-schema attribution,
performance, remote CI, and the author’s historical run were outside this check.
No optional seeded sampling was commissioned. Issue the amended decision with
the stated limits and keep the signing-control destination proposed.

Valid only for the recorded artifacts, environment, and examined scope.
Reassess affected claims when these change.
