# Fault 2: description-block-form-admits-control-characters

Base: fault tree at 9990ec6c9652274682640b3d2498df6e3b1ba11a plus untracked holmes_probes.rs.
Patch: faults/description-block-form-admits-control-characters.patch (normalized_schema_definition.rs, block_string_holds: refuse the block form only for '\r'; every other control character, such as U+0007, is written raw inside `"""..."""`).

Command (cwd tree-holmes-faults):
CARGO_TARGET_DIR=.../target-holmes cargo test --locked -p wesley-core --no-fail-fast --test normalized_schema_description --test generated_contracts --test normalized_schema_roots --test holmes_probes

Exit: 0. All passed: generated_contracts 9/9 (including both description family tests), normalized_schema_description 6/6 (DESCRIPTIONS includes "bell \u{7} inside"), normalized_schema_roots 15/15, probes 10/10.

Outcome: SURVIVED. Under the fault the normal form of a description holding U+0007 contains a raw U+0007, which is not a GraphQL SourceCharacter (October 2021, section 2.1: U+0009, U+000A, U+000D, U+0020-U+FFFF). apollo-parser reads it back unchanged, so the fixed-point and distinctness oracles, which use apollo-parser as their only reader, cannot see the difference. The CLI golden was not run; its description is plain ASCII.
