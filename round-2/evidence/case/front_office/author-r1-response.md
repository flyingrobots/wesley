Comment https://github.com/flyingrobots/wesley/pull/1107#issuecomment-7573548611 by flyingrobots at 2026-12-10T03:06:11Z

Pushed `76f339c1` and `cc534ef0` on `fix/1052-target-capability-defaults`. Together they address Baker Street round 1: R-1 (F-1), F-2 and F-3.

- `76f339c1` (R-1): splits the schema test into `target_descriptor_schema_accepts_omitted_capability_flags` (the bug-fix test) and `target_descriptor_schema_refuses_requested_capabilities` (preservation control).
- `cc534ef0` (F-2): the CHANGELOG entry now says the `$id` is unchanged, that an older copy of the schema still rejects omitted flags while explicit `false` is valid under every copy, and that validators do not insert `default`.
- F-3: description-only change. "Invariant affected" in the PR body is now limited to the two flags.

Acceptance check for R-1. Runs were in a scratch export of `76f339c1` with its own `CARGO_TARGET_DIR`. The test file was touched before each run, and each run printed `Compiling wesley-core` for that tree.

| Schema | accepts_omitted | refuses_requested |
| --- | --- | --- |
| `main`'s schema | red: `"requiresNetwork"` and `"requiresAmbientFilesystem"` are required properties | green |
| branch schema | green | green |
| branch schema, `requiresNetwork` back in `required` | red | green |
| branch schema, `requiresAmbientFilesystem` back in `required` | red | green |
| branch schema, `const` removed from `requiresNetwork` | green | red: network capability unexpectedly satisfied |
| branch schema, `const` removed from `requiresAmbientFilesystem` | green | red: ambient filesystem capability unexpectedly satisfied |

Gates on `cc534ef0`:

- `cargo xtask preflight` passed.
- The pre-push hook passed: Rust preflight and the Bats smoke suite.

Not done in this push: R-3 (README sentence on earlier copies), R-4 (a test that each schema `default` satisfies its subschema), R-6 (file an issue for the `timeoutMs: 30000.0` and duplicate-key differences). The PR stays in draft.

