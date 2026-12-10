# Fault: implicit-roots-compare-ignores-subscription

Patch: faults/implicit-roots-compare-ignores-subscription.patch (schema_definition_form compares only the query and mutation slots with the implicit defaults).
Base: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (fault tree), applied with git -C tree-blind-faults apply.
Expected red: a schema whose subscription root differs from the implicit default is written in the implicit form, so the subscription binding is lost on reading back, and two meanings share a normal form.

Command (cwd tree-blind-faults):
CARGO_TARGET_DIR=.../target-blind cargo test --locked -p wesley-core --test normalized_schema_roots --test generated_contracts

Exit: 101. generated_contracts ran first and failed, so cargo did not run normalized_schema_roots.

Relevant output:

```
test normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form ... FAILED
test rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same ... FAILED
initial case seed 326; ... left: `[]`, right: `["Subscription CustomSubscription.inCustomSubscription"]`: seed 326: ...
extend schema { subscription: CustomSubscription }
checked 343 rooted schemas: 118 meanings, 107 normal forms
assertion `left == right` failed: two meanings share a normal form  left: 107  right: 118
test result: FAILED. 7 passed; 2 failed
```

Verdict: KILLED. Both failures name the expected violation (lost subscription root; 118 meanings, 107 forms).
Reverted with git apply -R; status checked clean afterwards.
