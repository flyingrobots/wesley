# Fault 5: schema-directives-kept-in-source-order-r6 (calibration of the author's round-3 repair claim)

Base: fault tree at 9990ec6c9652274682640b3d2498df6e3b1ba11a plus untracked holmes_probes.rs.
Patch: faults/schema-directives-kept-in-source-order-r6.patch (normalized_schema_definition.rs, render_directives: drop the sort by name). Written fresh in this case; not byte-compared with the round-3 patch of a similar name, hence the -r6 suffix.

Command (cwd tree-holmes-faults):
CARGO_TARGET_DIR=.../target-holmes cargo test --locked -p wesley-core --no-fail-fast --test normalized_schema_directive_arguments --test normalized_schema_roots --test generated_contracts

Exit: 101.
normalized_schema_directive_arguments: schema_directives_and_their_arguments_are_written_in_name_order FAILED
  left:  "extend schema @wes_b(a: { x: X, y: Y }, z: Z) @wes_a\n\n..."
  right: "extend schema @wes_a @wes_b(a: { x: X, y: Y }, z: Z)\n\n..."
All other tests in the three targets passed.

Outcome: KILLED, by the test the author added for r3 H-F-2, with output matching the intended violation.

Environment note: this cargo run printed "Downloading crates ..." and fetched 13 crates (proptest, rand, mio, ...) that earlier runs had used; the shared cargo registry cache appears to have been cleared by another process between runs. --locked was passed, so versions came from Cargo.lock. Network access was therefore not blocked for cargo.
