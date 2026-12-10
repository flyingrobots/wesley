# Intended behavior (from issue flyingrobots/wesley#1052)

Outcome: align Wesley's target capability defaults between its published schema and CLI.

Scope: the published descriptor schema `schemas/wesley-target-descriptor-v1.schema.json` required two capability flags (`capabilities.requiresNetwork`, `capabilities.requiresAmbientFilesystem`) that the CLI (`wesley target verify`) defaults to false when omitted. Choose one supported contract and keep both entry points consistent.

Out of scope: unrelated API and implementation changes.

Acceptance:
- Match descriptor schema, target verifier and documented defaults.
- Preserve explicit refusal of unsupported capabilities and add a consistent omitted-field fixture.

Test plan: run the schema corpus and CLI target verification tests with ordinary descriptors. Risks: cover the current supported behavior with positive controls.

Merge-gate criteria: no previously valid descriptor becomes invalid under the published schema; tests demonstrate the contract; docs and CHANGELOG match the behavior; repository rules in AGENTS.md and docs/testing-standard.md hold (tests execute something; no string-search tests).
