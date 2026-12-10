# Fault: implicit-roots-ignore-type-extensions

Patch: faults/implicit-roots-ignore-type-extensions.patch (implicit_root_types, the #1040/PR 1106 root model shared by listing and the normalizer, stops counting `extend type Mutation` etc. as a default-named object type).
Base: 05f574c0e53d8d68bc42e6d016e943fa1cce66b7 (fault tree).
Purpose: test the joint regression coverage of root resolution and normalization. Under this fault the normalizer writes an implicit-root schema whose Mutation exists only as an extension as `type Mutation {...}`, which then reads back with a Mutation root the source did not have (per the faulty model). Expected red: some test notices either the listing change or the meaning change across normalization.

Command (cwd tree-blind-faults):
CARGO_TARGET_DIR=.../target-blind cargo test --locked --no-fail-fast -p wesley-core 2>&1 | grep -E "Running|test result|FAILED|panicked|left|right"

Exit: nonzero (one failure).

Relevant output:

```
tests/explicit_schema_roots.rs
test implicit_root_schema_counts_extension_only_mutation_type_as_root ... FAILED
  left: [(Query, "Query", "ping")]
 right: [(Query, "Query", "ping"), (Mutation, "Mutation", "createThing")]
test result: FAILED. 8 passed; 1 failed
tests/generated_contracts.rs: ok. 9 passed
tests/normalized_schema_roots.rs: ok. 15 passed
tests/normalized_schema_description.rs: ok. 7 passed
tests/normalized_schema_directive_arguments.rs: ok. 12 passed
(all other wesley-core test binaries passed)
```

Probe under the same fault (blind_probe, P4b):

```
SOURCE: type Query { q: Int }  extend type Mutation { m: Int }
NORMALIZED: type Mutation { m: Int } type Query { q: Int }
ops before: ["Query Query.q"]
ops after: ["Mutation Mutation.m", "Query Query.q"]
```

Verdict: KILLED by the pre-existing #1040 test (explicit_schema_roots.rs), not by any test this PR adds. No normalization test feeds an extension-only default-named type, so the normalizer's meaning change under this fault is visible only through the listing test. Recorded as a coverage observation (M-F-1).
Reverted with git apply -R; status checked clean afterwards.
