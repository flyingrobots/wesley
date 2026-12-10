## Decision at `9990ec6c`: CHANGES_REQUIRED

No investigator found a defect in product code at the sealed head. Two required repairs, both LOW and both small, stand between this head and READY. No CRITICAL, HIGH or MODERATE finding is open.

### Required repairs (path to READY)

**F-1 (LOW). `CHANGELOG.md` line 79 says the wrong commands refuse.** The sentence "They also fail, with a lowering error in the `directive` area, ..." follows a sentence whose subject is "The other commands (`schema lower`, `schema hash`, `schema operations`, `emit`)". Read as written, it says those commands refuse repeated directive argument names, repeated object field names and nesting past 64 levels. They do not: only the normalizer refuses, and the same paragraph later says lowering keeps the last value. Raised by Watson; confirmed by the front office and the decision check.
Repair (W-R-3): replace "They also fail," with "`normalize_schema_sdl` and `wesley normalize-sdl` also fail,".

**F-6 (LOW). The description read-back claim is not tested for the empty description.** `normalized_schema_description.rs` lines 81-85, `generated_contracts.rs` lines 368-370 and the description's #1110 table say the fixed-point and distinctness tests together show that every listed description reads back unchanged. `""` is in the tests' own list, but neither set contains "no description". Holmes's fault `empty-schema-description-dropped` (read `""` as no description) passed `normalized_schema_description` (6/6), `generated_contracts` (9/9) and `normalized_schema_roots`; his probe caught it. The code is correct at head (Moriarty), so severity is LOW. The claim made to the owner is not.
Repair (W-R-2): add a test that `"" schema { query: Query }` and `schema { query: Query }` have distinct normal forms and each is a fixed point; show it red against `empty-schema-description-dropped.patch` (on the evidence branch under round 6 Holmes).

### Batched follow-ups (do not decide this round)

| ID | Severity | What | Where |
| --- | --- | --- | --- |
| F-2 | LOW | The description's #1110 table does not name the #1104/#1106 joint regression test (it exists, in `generated_contracts.rs`) | PR description, Table 2 |
| F-4 | LOW | No test of a brace-less `schema @d` accepted because `extend schema` binds a root; a fault breaking it survived | `schema_roots.rs:163-169` |
| F-5 | LOW | No test that a control character forces the quoted description form; a surviving fault wrote raw U+0007 | `normalized_schema_definition.rs:140-145` |
| F-7 | INFORMATIONAL | `docs/architecture.md` says "declares"; the code also counts `extend type`-only types | `docs/architecture.md:71` |
| F-8 | LOW | No normalizer test with a root type that exists only through `extend type` (the #1106 test caught the fault) | `schema_roots.rs:247` |
| F-10 | LOW | No test of a Boolean or an escaped string in a schema-level directive argument; two faults survived. The witness test states its 22-value scope accurately | `normalized_schema_directive_arguments.rs:19-42` |
| F-11 | INFORMATIONAL | An operation-only document normalizes to empty text that does not normalize again; pre-existing by inference | `test/fixtures/operation-artifacts/rename_symbol.graphql` |

_Table 1. Follow-ups. F-9 (INFORMATIONAL) is accepted: the generated family test covers it. F-3 is withdrawn under coordinator ruling (ii)._

### Coordinator rulings applied

- (i) Float literals that round alike share a normal form: out of scope; Bunny owns numeric semantics (flyingrobots/wesley#1137).
- (ii) The digest change for schemas with schema-level directives or descriptions follows from the #1110 contract row "no silent information loss".

### What held, and what was not examined

- The #1035 acceptance case, its implicit-root control, and every #1110 row have executing tests, and they pass (Holmes, blind pass). The round 1 to 3 repairs hold at this head (Holmes). The description's counts were reproduced (118 meanings and 118 normal forms over 343 documents; 69 accepted pairings).
- Deliberate faults: Holmes 5 (2 caught), Moriarty 5 (3 caught, 1 blocked by a cargo registry problem, 1 did not compile), blind pass 5 (3 caught).
- CI passed every job at `9990ec6c` (observed by the front office, not by investigators). Not reproduced in this case: the base-against-head digest differential and `cargo xtask preflight`.
- Round 5 was stopped by a usage limit and issued nothing; it is not a prior verdict.
