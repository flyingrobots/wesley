## Decision

CHANGES_REQUIRED at `cc534ef0`. Path to READY: R-1 (F-6), replacing one CHANGELOG sentence with wording that matches executed output; or a written risk decision by the maintainer accepting F-6. Round-1 F-1 and F-3 are repaired and verified. F-2 is repaired except for the F-6 clause and its README residue (tracked in #1117). F-4 and F-5 are tracked in #1116 and #1117. The batched follow-ups do not affect the decision.

## Round-1 repairs verified

- **F-1 (test name and structure): repaired at `76f339c1`.** `target_descriptor_schema_accepts_omitted_capability_flags` and `target_descriptor_schema_refuses_requested_capabilities` each fail only under their own mutation, reproduced independently by Holmes, Moriarty, the decision checker and a fresh blind pass:
  - main's schema, or either flag put back in `required`: only the accepts test fails, naming the flag;
  - `"const": false` removed from either flag: only the refuses test fails, naming the flag;
  - `default` removed or flipped to `true`: both stay green, as the PR body now discloses.

  The author's reported acceptance table reproduces row for row.
- **F-2 (CHANGELOG compatibility notes): repaired at `cc534ef0`**, except for one clause (F-6). The `$id` is unchanged. The only older copy (`5aa2a7ca`) rejects a descriptor that omits either flag. Explicit `false` is valid under every copy (jsonschema-rs and Ajv 8.20.0).
- **F-3 (invariant wording): repaired** in the PR body.

## Required repair

### F-6 (LOW, CONFIRMED): one new CHANGELOG sentence is contradicted by real output

`CHANGELOG.md` line 70 now says: "The `default` keyword is an annotation: JSON Schema validators do not insert it into the descriptor." Ajv 8.20.0, the version pinned in the repository's `package.json`, inserts missing flags as `false` when run with `useDefaults: true`; with default options it inserts nothing. Holmes, Moriarty and the decision checker each ran this separately. The acceptance criteria say the CHANGELOG must match the behavior, and AGENTS.md says doc claims come from code or real command output. No verdict comes out wrong: the inserted value is `false`, which stays valid.

This wording came from the round-1 review's own proposed text (round-1 R-2), which that round's decision check passed without running it. That was our error, recorded as erratum E-1.

**R-1 (CHANGELOG, THIS_CHANGE).** Replace that sentence with:

> The `default` keyword is an annotation; read a missing flag as `false`, as `target verify` does. Ajv 8.20.0 leaves a missing flag out by default and, with `useDefaults: true`, adds each missing flag as `false`; the descriptor is valid either way.

Other wording is fine if every claim matches executed output and it makes no general statement about validators. Acceptance: each clause matches the recorded Ajv runs. Those runs cover both flags omitted, a single flag omitted (only that flag is added), and default options (nothing added). It also has to match `target.rs`'s `#[serde(default)]`.

## Batched follow-ups (do not affect the decision)

- **F-4 (LOW, pre-existing):** `timeoutMs: 30000.0` and duplicate keys still differ between the schema and the CLI. Tracked in #1116, which covers both cases.
- **F-5 (LOW):** no test protects the value of `default`. With `useDefaults`, Ajv 8.20.0 inserts a flipped `true` and then rejects the descriptor (now executed, not inferred). Tracked in #1117. R-3: #1117 needs acceptance items for the witness count (three defaults in the schema) and the README sentence.
- **F-2 residue:** the README sentence that explicit `false` is valid under earlier copies (R-4, in #1117).
- **F-7 (INFORMATIONAL):** the PR body's checklist still says "Follow-on work is filed as issues (none identified)" and links neither #1116 nor #1117 (R-2).
- **F-8 (INFORMATIONAL):** the refuses test accepts any validation error, and each `true` copy omits the other flag, so a two-edit mutant hides from it. The suite still fails through the accepts test. R-5: set the other flag to explicit `false` in each copy.
- **F-10 (INFORMATIONAL):** the omitted-flags fixture also drops `command.args` and one input, so it is not a minimal pair with the valid fixture (R-6, optional).
- **F-9 withdrawn:** the blind pass could not see the PR body, which states where the expected values come from (testing-standard rule 6).

## Checks

Passed at `cc534ef0`:

- The delta touches only `CHANGELOG.md` and `generated_json_artifacts.rs`. The schema, `target.rs`, the CLI tests, the fixture and the README are byte-identical to round 1.
- All 10 `generated_json_artifacts` tests and the 6 `target::` CLI tests pass.
- Clippy (`-D warnings`) and rustfmt are clean on the touched crates.
- The fresh blind pass independently confirmed that the schema only widens (121 flag values against the base and head schemas) and that the schema and CLI agree on both flags. It also killed six mutants, including two in the CLI.
- All PR checks reported passing, including Rust product preflight.

Not examined: unchanged files beyond the round-1 findings (delta basis); validators other than jsonschema-rs 0.64 and Ajv 8.20.0; a local full preflight; external consumers of the schema `$id`.

Process note: the blind pass's public copy changes one scratch path (`<scratch HOME>`) that the filer refuses to publish. Its 76 MB cargo download and the source mirrors are withheld from the archive.
