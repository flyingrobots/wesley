# Watson first deposition: wesley-pr1101-r1

- Case: wesley-pr1101-r1, round 1, phase: initial inquiry (first deposition)
- Target: flyingrobots/wesley#1101 at head 3e3f045c3696381b9cc5737bdbb8ece9386dbcbd, base 4a9b8a91c79142d504bec45305dccf5e326c4072
- Written: 2026-12-10 (UTC), plain voice
- Status: frozen on return. Corrections go in errata, not edits.

## Prior exposure and what I read

Prior exposure: none to this PR, the issue, or sibling testimony. I have general knowledge of serde_json number handling (an `f64` value is serialized with a decimal point, so `1.0_f64` prints as `1.0`, while an integer `Number` prints as `1`). That knowledge supports one observation below and is labeled where used.

Read:

- Role packet `packets-v2/watson.md` (shared rules, records, role brief, case header).
- PR body snapshot `evidence/front_office/pr-body.md`, sha256 b1d2125afe6128e68a2206146caec648f717119bd064533e442dfac454d1595a (verified by me).
- Issue #1031 via `gh issue view` (read-only). PR metadata via `gh pr view` (state OPEN, headRefOid 3e3f045c..., 6 comments; I did not read the comments).
- The full diff base...head (4 files, +167/-20).
- At head, for context: `schema_directives.rs` (blob 365f0c1122b6b28c74e697827cf9256c2e38952b), `schema_fields.rs` (efd18174e53b88d5cc1a4edb36a1db77ae0a7c0d), `tests/directive_definitions.rs` (708e64ae0a3bf0c958cc0629bd9798872f1b2bb0), `directive_literal.rs` (337ddb204e85115b56f40f750dc4c7014b08c707), `domain/ir.rs` (7e54141442010eb817ea66c806dd0c4c269867a3), `wesley-core/Cargo.toml` (4c0b86c8907d1de1e58fd128265a2c638dc1e2f3), `wesley-ir/src/ir.rs` (27d62793647b1f5e01fa6d4635f9c191b08b2440), `CHANGELOG.md` (34f8496282afc01773e8e6c8941ad0fffcb1b3d6), and grep results for `default_value` use in the emitter crates.

Ran: no probes, no builds, no tests (Watson first deposition runs none). All observations are SOURCE or INFERENCE.

Not read: PR comments (including the author's earlier red/green comment), anything else under `evidence/`, the docs tree beyond grep hits.

## Audience and perspectives

1. Maintainer / reviewer deciding whether to merge (does the PR do what #1031 asks, are its claims accurate).
2. Downstream consumer of wesley-core lowered IR, canonical JSON and registry hashes (do I need to do anything; will my hashes change).
3. Operator / schema author who hits the new error path (can I tell what went wrong).

## Per-perspective answers

### Maintainer

"Can I tell what changed?" Yes. The PR body's Problem, Approach and Alternatives sections match the diff. The new typed entry point `directive_value_to_json_for_type` routes declared-`Float` defaults (base type `Float`, so lists of any depth too) through `float_or_list_value_to_json`, which parses integer-form literals as `f64`; everything else uses the unchanged untyped path. Both call sites in `schema_fields.rs` now compute the type reference first and pass it in. I could follow it.

"Does it meet #1031?" The issue asks for a public fixture covering integer-form and decimal-form spellings of a finite Float outside i64, both lowering consistently, with Int keeping its range check. The test `float_directive_defaults_outside_i64_lower_consistently_for_integer_and_decimal_forms` is that fixture for directive arguments, and a second test covers field arguments and input-object fields. The Int guard test exists. As a reader, the acceptance appears addressed for top-level defaults. Whether the tests actually pass and were red before is not something I checked.

The Int guard is disclosed honestly: the PR says it passes on both revisions. Reading the source explains why: the 32-bit Int check lives in `directive_literal.rs` (`check_int_range`, around L166-L175), which this PR does not touch. So the guard shows the check survives; it does not exercise any new code. That is fine and is stated.

### Downstream consumer

"Do I need to change anything?" The PR body says: "Lowered output changes for one input class: a finite `Float` default written in integer form outside `i64` now lowers to a JSON number ... Output for every other input is unchanged." The CHANGELOG entry likewise frames the change around "finite integer-form literals outside `i64`". Reading that, I would conclude my registry hashes change only if my schema has a Float default larger than 2^63, which almost no real schema has, so I would take no action.

From the source, I do not think that conclusion is safe. See W-F-1. In short: the new path sends every integer-form literal under a declared `Float` through `f64`, including small ones such as `Float = 0` or `Float = 1`. Before the PR, those lowered through the `i64` branch to an integer JSON number. After, they lower to an `f64` JSON number. If serde_json prints these differently (`1` vs `1.0`), then canonical JSON and registry hashes change for every schema with an integer-form Float default, which is a common spelling. That would be a wider compatibility change than the PR and CHANGELOG disclose.

Consumers of the emitters: grep shows the Rust, TypeScript and codec emitters only test `default_value.is_some()`, so generated code would not change from this. I did not trace other consumers.

### Operator / schema author

A Float default too large for `f64` (e.g. `1` followed by 400 zeros) now fails with `LoweringError` "Invalid finite float directive argument '...'" under area "directive", even when the default is on a field argument or input-object field (the helper hardcodes "directive"). Before, the value was stored as a string. The PR body discloses the refusal. The message wording may mislead an author looking at an input field into searching their directives (W-F-3). Minor.

## Cited observations

### W-C-1

- Proposition: Output for every input other than integer-form Float defaults outside i64 is unchanged (PR body, "Format and API compatibility"; CHANGELOG framing).
- Asserting source: PR body snapshot (sha256 above); CHANGELOG.md L70.
- Assessment: UNRESOLVED (source reading suggests REFUTED; not executed).
- Basis: SOURCE, INFERENCE.
- Evidence: base untyped path `repo:crates/wesley-core/src/adapters/apollo/schema_directives.rs#L151-L164@365f0c1122b6b28c74e697827cf9256c2e38952b` parses IntValue as `i64` first, producing an integer `Number`. New path `#L111-L119` and `#L94-L109` parse every IntValue under declared Float with `raw.parse::<f64>()` and `Number::from_f64`. `to_canonical_json` (`repo:crates/wesley-core/src/domain/ir.rs#L194-L198@7e54141442010eb817ea66c806dd0c4c269867a3`) is `serde_json::to_string` after key sorting, with no number normalization. `wesley-core/Cargo.toml` L26 enables only `preserve_order`; no crate enables `arbitrary_precision`. No fixture in the head tree has an integer-form Float default within i64 range (grep for `Float!? *= *-?[0-9]+` without a decimal point found only the new tests).
- Reasoning: For `Float = 1`, base yields `Number(1)` (serialized `1`), head yields `Number(1.0f64)` (serialized `1.0`, from my prior knowledge of serde_json/ryu output). `serde_json::Value` equality also treats these as different. So IR, canonical JSON, and registry hash would differ for this input class, and no existing golden fixture would catch it.
- Limits: Not executed. Depends on serde_json formatting of f64, which I did not verify in this case. Holmes or Moriarty can settle it with one lowering of `Float = 1` at base and head.

### W-C-2

- Proposition: "Equivalent spellings of the same finite Float value lower to the same IR, canonical JSON and registry hash" (PR body, "Invariant affected").
- Assessment: SUPPORTED only for top-level defaults whose declared type is Float or a list of Float; UNRESOLVED/likely not delivered for Float values nested in input-object literal defaults.
- Basis: SOURCE, INFERENCE.
- Evidence: `directive_value_to_json_for_type` checks only `declared_type.base == "Float"` (`schema_directives.rs#L131-L139`). A default of input-object type, e.g. `arg: RangeInput = { max: 18446744073709551616 }`, goes to the untyped path, whose ObjectValue branch recurses through `directive_value_to_json`, and the IntValue branch falls through `i64`, `u64`, then string (`#L151-L164`). The decimal spelling `18446744073709551616.0` becomes a number.
- Reasoning: The stated invariant reads as general. A reader would assume nested Float fields in object-literal defaults are covered. The CHANGELOG wording ("lowers `Float` (and `[Float]`) default values on directive arguments, field arguments, and input-object fields using the declared `Float` type") is narrower and arguably accurate. Issue #1031's acceptance does not require the nested case.
- Limits: Not executed. Whether nested object-literal defaults are in scope is a maintainer decision.

### W-C-3

- Proposition: "`Int` keeps its signed 32-bit range check."
- Assessment: SUPPORTED by source (check unchanged); test executed by author, not by me.
- Basis: SOURCE.
- Evidence: `repo:crates/wesley-core/src/adapters/apollo/directive_literal.rs#L152-L175@337ddb204e85115b56f40f750dc4c7014b08c707` unchanged by the diff; test `int_directive_default_retains_32_bit_range_check`; PR body states it passes on both revisions.

### W-C-4

- Proposition: The tests are behavioral, not string-search tests.
- Assessment: SUPPORTED by source reading, with one note.
- Basis: SOURCE.
- Evidence: the four new tests lower SDL and compare IR, canonical JSON, registry hash, or the `Result` variant. The Int guard asserts `message.contains("32-bit")` on the error text; that is an assertion on the error message of a real execution, not a search of source files. Whether repository AGENTS.md counts that as a string-search test is for the maintainer; I read it as behavioral.

### W-C-5

- Proposition: RED was 20 passed / 3 failed against main's sources with the branch's test file; GREEN 23/0 at head; fix and tests in one commit 49dcca84.
- Assessment: UNRESOLVED (REPORTED only).
- Basis: REPORTED.
- Limits: Watson runs no probes. The one-commit statement is consistent with the sealed commit list in the case header.

## Findings

### W-F-1: Compatibility statement likely understates which schemas change hash

- Related claims: W-C-1; acceptance criterion "CHANGELOG.md entry matches the actual behavior; the PR description's compatibility and failure-mode claims are accurate."
- Status: HYPOTHESIS (source-based; needs one execution to confirm).
- Basis: SOURCE, INFERENCE.
- Evidence: as W-C-1.
- Impact: trigger: a schema with a Float default written as an integer within i64 range (e.g. `ratio: Float = 1`) → downstream consumers who pin or compare registry hashes or canonical IR → after upgrading, their hashes and IR change although the PR body says "Output for every other input is unchanged" and the CHANGELOG mentions only values outside i64; they may treat the change as unexpected drift or skip a needed re-baseline.
- Severity: MODERATE if confirmed (undisclosed compatibility change to hashed output for a common spelling; the change itself is arguably the right behavior, since `Float = 1` and `Float = 1.0` would now agree).
- Prevalence: UNKNOWN; no in-repo fixture uses the spelling.
- Origin: INTRODUCED (if confirmed).
- Intentionality: UNKNOWN; the PR text does not mention in-range integer-form Float defaults.
- Disclosure: UNDISCLOSED to downstream consumers (PR body and CHANGELOG).
- Disposition: INVESTIGATE.
- Decision relevance: bears directly on the acceptance criterion about accurate compatibility claims.
- Next check: lower `directive @d(x: Float = 1) on FIELD_DEFINITION type Query { ok: Boolean }` at base and head; compare `default_value`, canonical JSON and registry hash. Also compare head `Float = 1` against head `Float = 1.0`.

### W-F-2: Stated invariant is broader than the delivered scope

- Related claims: W-C-2.
- Status: HYPOTHESIS (source-based).
- Basis: SOURCE, INFERENCE.
- Impact: trigger: a reviewer or consumer relies on the PR's "Invariant affected" sentence → assumes Float values inside input-object literal defaults (or directive arguments of input-object type) are also spelling-insensitive → wrong expectation about IR/hash stability for those schemas.
- Severity: LOW (wording; #1031 acceptance does not require the nested case).
- Prevalence: UNKNOWN.
- Origin: PRE_EXISTING behavior; the broader wording is INTRODUCED by the PR text.
- Intentionality: UNKNOWN.
- Disclosure: UNDISCLOSED (no mention of the nested limit).
- Disposition: INVESTIGATE (confirm behavior), then likely FOLLOW_UP.
- Decision relevance: touches "PR description claims are accurate"; does not affect #1031 acceptance.
- Next check: lower `input R { max: Float } type Query { q(r: R = { max: 18446744073709551616 }): Boolean }` and the `.0` form; compare.

### W-F-3: Error area and message say "directive" for field and input-field defaults

- Status: CONFIRMED by source (message text); impact on readers is INFERENCE.
- Basis: SOURCE.
- Evidence: `float_literal_to_json` hardcodes `lowering_error_value("directive", "Invalid finite float directive argument ...")` (`schema_directives.rs#L94-L109`), and it is now reached from field-argument and input-field defaults via `schema_fields.rs`.
- Impact: trigger: a non-finite Float default on an input field → schema author → reads "directive argument" and may look in the wrong place. The literal is quoted in the message, which limits confusion.
- Severity: LOW.
- Origin: INTRODUCED for the field/input-field paths (the untyped FloatValue path already used the same text for those paths before, so partly PRE_EXISTING).
- Disposition: FOLLOW_UP.
- Decision relevance: does not affect the acceptance criteria.

## Smaller reading notes (no finding)

- The PR title says "directive defaults", while the change and tests also cover field arguments and input-object fields. The body and CHANGELOG say so; the title alone undersells it. No wrong action follows.
- The PR body says values above 2^53 are rounded, "as for any IEEE 754 double. The decimal form already behaved this way." Clear and consistent with the source.
- The PR checklist ticks "The page that describes changed behavior is updated". Only CHANGELOG.md changed; I found no docs page describing default-value lowering, so there may be no page to update. I cannot tell from the PR which page was meant.
- The Problem section says the old integer-form lowered "to a string or a `u64`". Source agrees: values in (i64::MAX, u64::MAX] became `u64`, larger became strings (`schema_directives.rs#L151-L164`). Note that the `u64` case was already a JSON number, just an integer one; the test with `9223372036854775808` covers it.

## Limits

- No execution. W-F-1 and W-F-2 are hypotheses from source plus my knowledge of serde_json formatting.
- I did not read the PR comments or the docs tree in full.
- Simulated reader assessment only, not a usability study.
- Summary answer: as a maintainer I can follow the change and it appears to meet #1031's acceptance. As a downstream consumer I could not safely tell from the PR text whether my hashes change, because the source suggests the affected class is wider than stated.
