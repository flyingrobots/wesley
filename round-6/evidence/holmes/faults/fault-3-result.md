# Fault 3: empty-schema-description-dropped

Base: fault tree at 9990ec6c9652274682640b3d2498df6e3b1ba11a plus untracked holmes_probes.rs.
Patch: faults/empty-schema-description-dropped.patch (schema_roots.rs, schema_definition_form: treat a `""` schema description as no description).

Command (cwd tree-holmes-faults):
CARGO_TARGET_DIR=.../target-holmes cargo test --locked -p wesley-core --no-fail-fast --test normalized_schema_description --test generated_contracts --test normalized_schema_roots --test holmes_probes

Exit: 101, from the probe target only.
Maintained tests: generated_contracts 9/9, normalized_schema_description 6/6, normalized_schema_roots 15/15 all passed.
Probe: p03_empty_description_versus_none FAILED: `"" schema { query: Query }` and `schema { query: Query }` both normalized to "type Query {\n  a: Int\n}".

Outcome: SURVIVED the maintained suite. DESCRIPTIONS (normalized_schema_description.rs) and the generated family both include the empty description, but their distinctness oracles compare described schemas only with each other, never with the same schema without a description, so erasing `""` into "no description" is invisible to them.
