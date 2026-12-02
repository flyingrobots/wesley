# Checks for the renewed examination

| Particular | Observed result |
| --- | --- |
| Subject | `b36a94a10563f2877f9f6d78717ddb788d19b7fa` |
| Prior comparison | `938f89fdc1b965b97b831a9c01b728a1df5ebe53` |
| Base and merge base | `34d1df25289aad74b7fe9ebd72324d5a4d35b8b4` |
| Local runtime | macOS arm64, Rust and Cargo 1.100.1 |
| Focused tests | Five CLI and four core tests passed |
| Formatting | `cargo fmt --all --check` exited 0 |
| Native gate | `cargo xtask preflight` exited 0, including workspace tests, lean core and documentation replay |
| Two-edition replay | The prior nested and absolute labels failed Git lookup. Both resolve at the renewed head. The missing-root error moved from the operation filename to the schema filename. A malformed operation and a valid pair behaved as expected on both editions. |
| Signing control | The same candidate integration test failed at fixture `git commit` when signing was required and no working signer was available. |

_Table 1. Ordered receipts for the second examination._

For the two-edition replay, build `wesley-cli` from each recorded commit in separate directories, then pass the two built executables in order to `python3 replay.py PRIOR_WESLEY RENEWED_WESLEY`. The script creates its own miniature Git repository. Its [transcript](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-2/evidence/case/replay.log) uses a relative object expression so the receipt can be read without the review machine.

The signing control reruns only the historical-label integration test. In an isolated environment, set `GIT_CONFIG_COUNT=2`, `GIT_CONFIG_KEY_0=commit.gpgsign`, `GIT_CONFIG_VALUE_0=true`, `GIT_CONFIG_KEY_1=gpg.program` and `GIT_CONFIG_VALUE_1=false`, then run `cargo test --locked -p wesley-cli --test schema_parse_location revision_diff_labels_parse_errors_with_the_git_object_expression -- --exact`. The otherwise successful trial fails before calling Wesley.

The native gate and signing control describe different environments. No Windows or alternate Git path behavior was exercised. No performance measurement was made.
