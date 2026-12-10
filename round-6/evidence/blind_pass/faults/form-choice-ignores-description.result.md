# Fault form-choice-ignores-description

- Patch: faults/form-choice-ignores-description.patch (schema_definition_form picks ImplicitRoots whenever roots equal the defaults, dropping a description)
- Tree: tree-blind-faults at 9990ec6c9652274682640b3d2498df6e3b1ba11a
- Command (cwd = fault tree): CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline --no-fail-fast -p wesley-core --test normalized_schema_roots --test normalized_schema_description
- Exit: 101.
- Expected RED: a described schema with default roots loses its description.
- Observed RED (matches): normalized_schema_description: 4 of 6 failed (block form, quoted form x2, "two of the 30 descriptions share a normal form: left 1 right 30"); normalized_schema_roots: schema_description_survives_normalizing failed (output had no description). The fixed-point test passed, as expected: a dropped description is still a fixed point.
- Verdict: KILLED.
- Reverted with git apply -R; status clean except the untracked probe.
