# Fault: extension-schema-directives-dropped

Patch: faults/extension-schema-directives-dropped.patch (the speller reads directives from `schema` only, dropping those on `extend schema`).
Base: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (fault tree).
Expected red: schema-level directives written on `extend schema` are lost from normalized SDL (the #1110 row "schema extensions, schema-level directives and descriptions: no silent loss").

Command (cwd tree-blind-faults):
CARGO_TARGET_DIR=.../target-blind cargo test --locked --no-fail-fast -p wesley-core --test normalized_schema_roots --test normalized_schema_directive_arguments --test normalized_schema_description --test generated_contracts 2>&1 | grep -E "Running|test result|FAILED"

Exit: nonzero.

```
generated_contracts: ok. 9 passed
normalized_schema_description: ok. 7 passed
normalized_schema_directive_arguments: FAILED. 1 passed; 11 failed
normalized_schema_roots: FAILED. 11 passed; 4 failed
  enum_inside_an_input_object_argument_of_a_schema_directive_stays_an_enum
  schema_directives_and_custom_roots_share_one_schema_definition
  schema_directives_separate_a_schema_from_its_undirected_twin
  schema_directives_on_an_implicit_root_schema_survive_as_a_schema_extension
```

Verdict: KILLED (15 tests).
Reverted with git apply -R; status checked clean afterwards.
