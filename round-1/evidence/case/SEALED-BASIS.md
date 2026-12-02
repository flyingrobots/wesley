# Sealed basis

| Item | Observation |
| --- | --- |
| Pull request | [Wesley #900](https://github.com/flyingrobots/wesley/pull/900) |
| Head branch | `cursor/sdl-parse-location-871-1798` |
| Reviewed head | `938f89fdc1b965b97b831a9c01b728a1df5ebe53` |
| Base and merge base | `34d1df25289aad74b7fe9ebd72324d5a4d35b8b4` |
| Sealed pull-request body SHA-256 | `0de85be1216a5763905963bd8f411ebfd8bd14e065ba8fbb4d223c283d1122e7` |
| Reviewed Cargo.lock SHA-256 | `124d04f113a6c2dcabb4154cd1644743f1821892417bd242eb8d7078be6c5afd` |
| Recheck | Fresh re-examination verified the same head, base and body |
| Check rollup | CodeRabbit skipped, no completed native suite result observed |
| Local checkout | Detached case checkout matched the PR ref, with no reviewed dirty inputs |
| Environment | arm64 macOS, cargo/rustc 1.100.1, rustfmt 1.11.0 |
| Authority | Local review and previews. No posting, pushing, or repairing. |

The PR review on the earlier commit reported four findings. The sealed head
moves the error type and new tests out of the oversized sources, replaces the
four-wide tuple with named inputs, moves coordinate tests to the public
contract, and adds attribution for malformed operations under selections.
The present case checks the resulting tree. The final point is supported for
the malformed-operation control. It does not extend to an undefined schema
root.

The review repeated the CLI exhibits and ran clean, separate head and base builds. The first-run review receipts stay in the earlier local case. This filing includes only receipts from the re-examination.

The projected evidence branch carries text reports, fixtures and transcripts. The local checkout, build output and raw GitHub responses stay outside it.
