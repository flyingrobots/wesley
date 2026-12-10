## Decision

CHANGES_REQUIRED at `7d7e6ad3`. Path to READY: R-1 (F-1), including its per-test PR-body evidence lines, with its acceptance check run; or a written risk decision by the maintainer accepting F-1 (reviewers cannot supply it). Batched follow-ups F-2, F-3, F-4 and F-5 (R-2 to R-6) do not affect the decision.

The change itself does what it says. The schema and `wesley target verify` now agree on `requiresNetwork` and `requiresAmbientFilesystem` for omitted, `false`, `true` and non-boolean values, and no descriptor that was valid before becomes invalid. The one required repair is to the new schema test's name and structure.

## Required repair

### F-1 (LOW, CONFIRMED): the new schema test is named for a promise it does not check, and joins two promises

`target_descriptor_omitted_capability_flags_default_to_false_in_schema` (`crates/wesley-core/tests/generated_json_artifacts.rs`, line 760) is named for the schema's `"default": false`, but no assertion reads that keyword. Its body checks two separately breakable promises:

- the omitted-flag fixture is schema-valid (new; red when either flag is put back in `required`);
- `true` for either flag is schema-invalid (preserved; red when `"const": false` is removed).

Removing both `default` keywords, or changing `requiresNetwork`'s default to `true`, leaves every test green after a forced rebuild. `docs/testing-standard.md` is binding (AGENTS.md). Rule 3 says a test is named as a sentence about the behavior it checks, and that needing "and" means two tests; reviewer checklist item 8 says a "no" needs a revision or a written risk decision.

**R-1 (TEST, THIS_CHANGE).** Replace the test with two that reuse the same fixture and helpers:

- `target_descriptor_schema_accepts_omitted_capability_flags`: the omitted fixture is valid. This is the red-first bug-fix test (red on the base schema with the two "is a required property" errors).
- `target_descriptor_schema_refuses_requested_capabilities`: copies with `requiresNetwork: true` and with `requiresAmbientFilesystem: true` are each invalid. This is a preservation control: it passes on the unfixed schema and is shown able to fail by removing `const` from each flag.

Update "Tests added" in the PR body to say this per test. Acceptance check: each test goes red under a mutation that changes only what it reads, run in a tree whose `Compiling` line names that tree. Removing `default`, and flipping it to `true`, are expected to stay green under R-1 and are not a failure of the repair (removal is an equivalent mutant for the repository's validator; the flip is the input to follow-up R-4).

Option not adopted: asserting `default == false` on the parsed schema. It restates the source rather than executing anything.

## Batched follow-ups (do not affect the decision)

- **F-2 (LOW).** The CHANGELOG entry is accurate but leaves out the compatibility notes the PR body gives: `$id` unchanged, older copies still reject omitted flags, and `default` is not inserted by validators. No consumer that would act wrongly was identified (trigger is a hypothesis). R-2: one compatibility sentence in the entry. R-3: one sentence in the hello target README saying the example's explicit `false` is also valid under earlier copies.
- **F-3 (INFORMATIONAL).** The PR body's "Invariant affected" sentence is broader than what holds (`timeoutMs: 0`, or a `null` flag, is schema-invalid without a capability diagnostic). R-5: scope it to the two flags.
- **F-4 (LOW, pre-existing).** Outside the two flags, the schema accepts descriptors `target verify` refuses: `"timeoutMs": 30000.0`, and a repeated `requiresNetwork` key. Base controls show this predates the PR. R-6: file an issue.
- **F-5 (LOW).** No test protects the value of the published `default`; a flip to `true` beside `const: false` passes. R-4: a harvested test that every `default` in every schema validates against its own subschema, with a witness count.

## Checks

Passed:

- Base-versus-head schema differential (36 flag combinations, an 18-case corpus, both existing descriptors): nothing valid at base is invalid at head.
- Head schema versus head CLI on the same inputs: same accept or reject outcome for both flags; `true` gives `target.capability.network_denied` or `target.capability.ambient_filesystem_denied` and exit 2 in `--json` and `--human` modes, as the README says.
- RED replay: the new schema test fails against the base schema with the reported messages.
- Mutations killed: `"const": false` removed from each flag; `requiresAmbientFilesystem` restored to `required`; `#[serde(default)]` removed from `requires_ambient_filesystem` (kills the new CLI test).
- New tests pass at head (9/9 schema artifact tests, 6/6 `target::` CLI tests). Neither searches text.
- All PR checks reported passing at head, including Rust product preflight.

Not examined: a second JSON Schema implementation (only jsonschema-rs 0.64, draft-07); a local full preflight; consumers of the schema's `$id` URL outside the repository; merge commit `bd71cfc2` separately.

Process note: the shared cargo target directory served a stale test binary to the first mutation runs of two investigators. Both archived those runs and reran with forced rebuilds; no conclusion rests on them.
