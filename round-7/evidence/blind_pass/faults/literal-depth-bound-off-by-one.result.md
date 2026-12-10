# Fault: literal-depth-bound-off-by-one

Patch: faults/literal-depth-bound-off-by-one.patch (the speller refuses at 64 levels instead of past 64).
Base: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (fault tree).
Expected red: a literal nested exactly 64 levels deep, which the documented bound accepts, is refused.

Command (cwd tree-blind-faults):
CARGO_TARGET_DIR=.../target-blind cargo test --locked -p wesley-core --test normalized_schema_directive_arguments

Exit: 101.

```
test schema_directive_argument_nested_to_the_limit_normalizes ... FAILED
64 levels should normalize, got LoweringError { message: "schema directive '@wes_cfg' argument 'value' nests a literal more than 64 levels deep", area: "directive" }
test result: FAILED. 11 passed; 1 failed
```

Verdict: KILLED by the at-the-limit test, which the PR body says had no fault of its own until now; this calibrates it.
Reverted with git apply -R; status checked clean afterwards.
