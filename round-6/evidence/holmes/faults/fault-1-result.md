# Fault 1: schema-definition-refusal-counts-only-its-own-bindings

Base: fault tree detached at 9990ec6c9652274682640b3d2498df6e3b1ba11a, plus untracked probe file crates/wesley-core/tests/holmes_probes.rs.
Patch: faults/schema-definition-refusal-counts-only-its-own-bindings.patch (schema_roots.rs: also refuse a `schema` definition that has no root bindings of its own, even when `extend schema` supplies them).

Setup failure first (archived, not diagnostic): the earlier patch faults/schema-definition-refusal-ignores-extension-bindings.patch replaced the `roots.is_empty()` use outright and the crate failed to compile (`#![deny(warnings)]`, dead_code on RootBindings::is_empty). Reverted; status clean; the patch above keeps the original condition and adds the narrower refusal.

Command (cwd tree-holmes-faults):
CARGO_TARGET_DIR=.../target-holmes cargo test --locked -p wesley-core --no-fail-fast | grep -E "FAILED|test result|Running|panicked"

Exit: 101 (only because the probe target failed).

Result: every maintained wesley-core test target passed (generated_contracts 9, normalized_schema_roots 15, normalized_schema_description 6, normalized_schema_directive_arguments 12, explicit_schema_roots 9, all others). Only the Holmes probe failed:
  test p07_brace_less_definition_with_extension_bindings ... FAILED
  panicked at crates/wesley-core/tests/holmes_probes.rs:94:56

Outcome: SURVIVED the maintained suite. The CLI golden (wesley-bin normalize_sdl) was not run under this fault; its fixture's `schema` definition binds `query` itself, so by source it is not affected (INFERENCE).
