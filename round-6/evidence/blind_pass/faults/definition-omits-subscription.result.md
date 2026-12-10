# Fault definition-omits-subscription

- Patch: faults/definition-omits-subscription.patch (drops the subscription line from the rendered `schema` definition)
- Tree: ~/.local/state/baker-street/cases/wesley-pr1104-r6/tree-blind-faults at 9990ec6c9652274682640b3d2498df6e3b1ba11a
- Command (cwd = fault tree): CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline -p wesley-core --test normalized_schema_roots --test generated_contracts
- Exit: 101. cargo stopped after the first failing binary (generated_contracts), so normalized_schema_roots did not run.
- Expected RED: a schema whose effective subscription root is written without it reads back with a different root set, and distinct meanings collapse.
- Observed RED (matches):
  - normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form: seed 21, operations after normalizing lost "Subscription Subscription.inSubscription".
  - rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same: "checked 343 rooted schemas: 118 meanings, 58 normal forms" ... "two meanings share a normal form".
- Verdict: KILLED.
- Reverted with git apply -R; git status --short showed only the untracked probe file.
