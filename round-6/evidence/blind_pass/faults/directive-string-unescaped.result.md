# Fault directive-string-unescaped

- Patch: faults/directive-string-unescaped.patch (canonical_literal writes a schema-level directive string argument as `"` + value + `"`, with no escaping)
- Tree: tree-blind-faults at 9990ec6c9652274682640b3d2498df6e3b1ba11a
- Expected RED: a string argument holding a line feed, quote or backslash is written as text that does not parse or reads back as another value.

Run 1 (cwd = fault tree):
  CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline --no-fail-fast -p wesley-core --test normalized_schema_directive_arguments --test normalized_schema_roots
  Exit 0. normalized_schema_directive_arguments: 12 passed, 0 failed. normalized_schema_roots: 15 passed, 0 failed.

Run 2 (cwd = fault tree), whole core and CLI suites:
  CARGO_TARGET_DIR=~/.local/state/baker-street/cases/wesley-pr1104-r6/target-blind cargo test --locked --offline --no-fail-fast -p wesley-core -p wesley-bin 2>&1 | grep -E "FAILED|panicked|Running|test result: FAILED|targets? failed|--test"
  Only target failed: `-p wesley-core --test blind_probes` (the untracked probe file).
  Failing probes: probe_d_string_argument_spellings (normalized text `extend schema @wes_cfg(note: "a<LF>  b")` -> ParseError "unexpected line terminator", line 1, column 30) and probe_a_fixture_sweep (only the pre-existing rename_symbol.graphql entry, which fails on the unpatched head too).
  Every committed test in wesley-core and wesley-bin passed.

- Verdict: SURVIVED the committed suites. Killed only by the blind probe probe_d_string_argument_spellings.
- Reverted with git apply -R; status clean except the untracked probe.
