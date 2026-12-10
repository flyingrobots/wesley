# Fault: block-string-blank-line-ignores-tab

Patch: faults/block-string-blank-line-ignores-tab.patch (block_string_holds treats only spaces as blank, so a tab-only first or last line is written as a block string, which GraphQL strips on reading).
Base: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (fault tree).
Expected red: a description such as "\t" is written as """\t""", which reads back as "" and normalizes to different bytes (fixed point broken, value lost).

Command (cwd tree-blind-faults):
CARGO_TARGET_DIR=.../target-blind cargo test --locked --no-fail-fast -p wesley-core --test normalized_schema_description --test generated_contracts

Exit: 101.

Relevant output:

```
test normalizing_a_described_schema_twice_preserves_its_normal_form ... FAILED
  left: `Some("\"\"\"\"\"\"\nschema {...")`,
 right: `Some("\"\"\"\t\"\"\"\nschema {...")`: seed 3072: "\t" schema { query: Query }
minimal failing input: 3072
generated_contracts: 8 passed; 1 failed
normalized_schema_description: 7 passed; 0 failed
```

Verdict: KILLED by the generated description family (fixed point). Observations: the injectivity test described_schemas_share_a_normal_form_only_when_their_descriptions_are_equal passed under this fault, and none of the 7 tests in normalized_schema_description.rs (including the 30-value fixed point) detected it. The generated fixed-point test is the only detector.
Reverted with git apply -R; status checked clean afterwards.
