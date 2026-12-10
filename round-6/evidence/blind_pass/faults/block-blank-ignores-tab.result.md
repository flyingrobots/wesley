# Fault block-blank-ignores-tab

- Patch: faults/block-blank-ignores-tab.patch (block_string_holds treats only spaces as blank, so a tab-only first or last line is written as a block string that drops it)
- Tree: tree-blind-faults at 9990ec6c9652274682640b3d2498df6e3b1ba11a
- Command (cwd = fault tree): CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline --no-fail-fast -p wesley-core --test normalized_schema_description --test generated_contracts described
- Exit: 101. (The filter "described" selected 0 tests in normalized_schema_description; that file was not exercised against this fault.)
- Expected RED: a description "\t" is written as `"""\t"""`, which reads back as the empty string, so normalizing twice changes the text.
- Observed RED (matches): normalizing_a_described_schema_twice_preserves_its_normal_form, minimal seed 3072, `"\t"` -> `"""\t"""` -> `""""""`. described_schemas_share_a_normal_form_only_when_their_descriptions_are_equal passed (it does not detect a value change that is not a collision).
- Verdict: KILLED.
- Reverted with git apply -R; status clean except the untracked probe.
