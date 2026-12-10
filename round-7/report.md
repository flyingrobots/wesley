## Decision at `05f574c0`: READY

READY at `05f574c0e53d8d68bc42e6d016e943fa1cce66b7`, as the resolution of flyingrobots/wesley#1035 under the decision in flyingrobots/wesley#1110, within the examined scope. No CRITICAL, HIGH or MODERATE finding is open. No repair is required and no investigation is open. This decision does not replace the owner's merge authorization.

### Round 6 repairs, verified at this head

- **r6 F-1, `CHANGELOG.md`:** the sentence about repeated directive argument names, repeated object field names and nesting past 64 levels now names `normalize_schema_sdl` and `wesley normalize-sdl` as what refuses them (commit `05f574c0`). Holmes checked this against the source, and the decision check confirmed it.
- **r6 F-6, empty description:** commit `7671f931` adds `empty_schema_description_and_no_description_each_read_back_as_themselves`. Holmes applied the round 6 fault `empty-schema-description-dropped`, byte-identical by SHA-256, in his fault tree. The new test fails at line 111, and it is the only test that fails. The author's calibration comment on the PR shows the same result.

### Batched follow-ups (none blocking)

| ID | Severity | What | Where |
| --- | --- | --- | --- |
| F-6 | LOW | Exact description bytes are pinned for only four shapes. A fault that writes the quoted form for any description holding a blank line keeps the meaning but changes the digest, and it passed every core and CLI test. Do this one first. | `normalized_schema_description.rs`, `normalized_schema_definition.rs` |
| F-4 | LOW | No test covers a non-object type with a default root name. Under a surviving fault, `schema { query: Query }` beside `input Mutation` normalizes apart from the implicit form. | `schema_roots.rs` |
| F-5 | LOW | No test pins the quoted form for a control character in the description. A round-trip test cannot see this fault, because apollo-parser accepts raw control characters. | `normalized_schema_definition.rs` |
| F-3 | LOW | The description does not map the #1110 obligation of joint coverage with #1106 to named tests. The coverage exists in `generated_contracts.rs`. | PR description |
| F-7 | INFORMATIONAL | No test added by this PR uses a root type that exists only through `extend type`. The #1040 test caught the fault. | `crates/wesley-core/tests/` |
| F-1 | INFORMATIONAL | The Size section says 1,118 test and fixture lines. The range has 1,146; the 28-line difference is the new test. | PR description |

_Table 1. Follow-ups. F-8 (INFORMATIONAL) is accepted: the generated round-trip test caught that fault. F-2 is withdrawn under coordinator ruling (ii)._

### Coordinator rulings applied

- (i) Float literals that round to the same value share a normal form. This is out of scope: numeric semantics belong to Bunny (flyingrobots/wesley#1137).
- (ii) The digest change for schemas with schema-level directives or a description follows from the #1110 row "no silent information loss". The owner has not yet answered that question on #1110 itself.
- (iii) Round 6 found no product defect. Its two repairs are the only change since.

### What held, and what was not examined

- No investigator found a product-code defect. The #1035 acceptance case, its control, and every #1110 row have executing tests, and they pass (Holmes and the blind pass).
- Deliberate faults: Holmes ran 4 and the tests caught 3. Moriarty ran 2 and the tests caught neither. The blind pass ran 5 and the tests caught all 5; one was caught only by the #1040 test.
- Every fault that survived produced a follow-up test gap, not a defect.
- Erratum E-1: three different patches in this series share the name `implicit-roots-ignore-type-extensions`. In this case they are cited by role.
- Erratum E-2: two wording corrections from the decision check.
- Coverage limits:
  - CI passed every job at `05f574c0`, as observed by the front office. The front office also ran `cargo xtask preflight` and `legacy-preflight` before the push. No investigator ran the whole preflight.
  - The 46-file digest comparison between base and head was not re-run; it is REPORTED by the author.
  - Probes and faults cover finite inputs.
  - The scope exclusions stand: #1115, #1121, #1119, #1133, #1128, #1129, #1139, #1140, #1134, #1135, #1138, #1141, and numbers under #1137.
- The front office of this round wrote the two repair commits and the latest description edit. Investigators and the checker wrote none of the change.
