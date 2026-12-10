# Fault directive-boolean-always-true

- Patch: faults/directive-boolean-always-true.patch (canonical_literal writes every Boolean argument of a schema-level directive as `true`)
- Tree: tree-blind-faults at 9990ec6c9652274682640b3d2498df6e3b1ba11a
- Expected RED: `@d(flag: false)` on the schema normalizes to `@d(flag: true)`; the re-lowered IR differs and two distinct schemas share a normal form.
- Command (cwd = fault tree): CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline --no-fail-fast -p wesley-core -p wesley-bin 2>&1 | grep -E "FAILED|panicked|test result: FAILED|targets? failed|--test"
- Output:
    test probe_a_fixture_sweep ... FAILED
    thread 'probe_a_fixture_sweep' panicked at crates/wesley-core/tests/blind_probes.rs:89:5:
    test result: FAILED. 8 passed; 1 failed; ...
    error: 1 target failed: `-p wesley-core --test blind_probes`
  probe_a's only entries are the pre-existing rename_symbol.graphql lines (confirmed with a second filtered run), which fail on the unpatched head too.
- Verdict: SURVIVED. No committed test in wesley-core or wesley-bin, and no blind probe, writes a Boolean in a schema-level directive argument.
- Reverted with git apply -R; status clean except the untracked probe.
