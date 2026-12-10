# Fault 4: implicit-root-comparison-ignores-subscription (positive control)

Base: fault tree at 9990ec6c9652274682640b3d2498df6e3b1ba11a plus untracked holmes_probes.rs.
Patch: faults/implicit-root-comparison-ignores-subscription.patch (schema_roots.rs, schema_definition_form: compare only the query and mutation slots with the implicit defaults).

Command (cwd tree-holmes-faults):
CARGO_TARGET_DIR=.../target-holmes cargo test --locked -p wesley-core --no-fail-fast --test generated_contracts --test normalized_schema_roots

Exit: 101.
generated_contracts: 2 failed, 7 passed.
  normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form: seed 326, `extend schema { subscription: CustomSubscription }` with no default-named types; operations after normalizing [] vs before ["Subscription CustomSubscription.inCustomSubscription"].
  rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same: "118 meanings, 107 normal forms"; "two meanings share a normal form".
normalized_schema_roots: 15/15 passed (no named test exercises the subscription slot against the implicit default).

Outcome: KILLED by the generated family; the failure text matches the intended violation (a lost subscription root; two meanings sharing one normal form).
