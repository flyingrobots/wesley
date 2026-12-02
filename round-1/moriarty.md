# Moriarty’s testimony

The source shows two ways an error can send a reader to the wrong place. A missing query root in the schema is reported under the operation file, and the historical side of `schema diff` can print a different Git locator from the one it read. The ordinary syntax-error branches attach the relevant path at the point their parser fails.

> I put the two papers side by side. The reference on the second was faithful to the name on the envelope. The clerk had fetched the contents by a different reference.

## Basis

Case `wesley-pr900-rerun.xfIvvv9j`, 2 December 2026. I inspected the sealed Wesley tree at `938f89fdc1b965b97b831a9c01b728a1df5ebe53` against base `34d1df25289aad74b7fe9ebd72324d5a4d35b8b4` and read the sealed `PR_BODY.md`, SHA-256 `0de85be1216a5763905963bd8f411ebfd8bd14e065ba8fbb4d223c283d1122e7`. I read the role packet, Wesley’s `AGENTS.md` and its Rust and testing standards, the changed files, and relevant parser and help code. Fresh context for this inquiry. I used local source inspection and read-only Git on the supplied checkout. No Wesley command, test, parser, or mutant was run. The PR’s statement that a test was observed red is REPORTED, with the exact run and assertion calibration outside the supplied inputs.

## Findings

### M-F-1. Schema root errors name the operation file

CONFIRMED · SOURCE and INFERENCE · MODERATE · INTRODUCED attribution · REQUIRED_REPAIR. The changelog promises that a bad schema in `operation selections` is attributed to `--schema`. Consider a schema that declares a query root called `Missing`, defines a type `Query` with the field `ok`, and provides no definition of `Missing`, together with the operation `query Q { ok }`. The first full lowering builds the IR from type definitions and checks directives. Its schema-definition branch does not validate the declared root’s existence. The resolver then takes the declared root from the schema, and its first field lookup fails because the type is absent. The CLI attaches the operation path to this error. The operation cannot define the missing schema type, yet its author is directed to the operation file. Prevalence is UNKNOWN. The blanket operation attribution is visible in code, while this limitation is UNDISCLOSED to CLI users in the changelog. Intent behind blaming the operation for a missing schema type is UNKNOWN.

Evidence at the sealed head: `repo:crates/wesley-cli/src/main.rs#L468-L483@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L213-L307@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo/directive_usage.rs#L88-L94@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L1157-L1183@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L1519-L1537@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L3202-L3244@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L3298-L3322@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L3431-L3453@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:CHANGELOG.md#L33-L35@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.

Next check for M-F-1 is a CLI assertion that distinguishes the missing-schema-type diagnostic from a malformed operation and verifies the correct input path. This bears on path attribution and the specific guidance in the changelog.

### M-F-2. Historical SDL uses two different Git locators

CONFIRMED · SOURCE and INFERENCE · LOW · INTRODUCED · REQUIRED_REPAIR. For `schema diff --schema <path> --against <rev>`, historical bytes are read using the canonical repository-relative file path. The diagnostic instead constructs a Git-shaped `revision:path` label with the original argument. An absolute argument therefore produces an absolute path in the revision locator, though the bytes came from a tree-relative path. A reader following the displayed locator cannot use it to identify the blob by the same Git notation the program used. The working copy still uses the original path, which is suitable for that input. Prevalence and intentionality are UNKNOWN. The discrepancy is UNDISCLOSED to CLI users in the supplied docs.

Evidence at the sealed head: `repo:crates/wesley-cli/src/main.rs#L324-L331@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/src/main.rs#L1370-L1419@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:docs/cli.md#L118-L134@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.

Next check for M-F-2 is a small repository fixture with valid working SDL and malformed historical SDL, supplied through an absolute or nested relative argument. Compare the displayed historical locator with the revision and tree path that supplied the fixture.

### M-F-3. The changelog’s claim exceeds the operation route it covers

CONFIRMED · SOURCE · LOW · INTRODUCED wording · REQUIRED_REPAIR for scope accuracy. The PR body describes paths for commands reading schemas. The changelog instead says “every `wesley` command that reads an SDL path” prefixes that path. The documented `operation directive-args` route reads an operation file and calls the same operation-document parser as `operation selections`, but propagates a bare `WesleyError`. Its new `Display` carries coordinates alone. The wording can mislead a reader comparing stderr across the two operation commands. Coverage of operation files in that universal phrase is ambiguous, and the issue scope described in the PR body is schema paths. Prevalence UNKNOWN. Intent beyond the documented schema scope UNKNOWN. The omission is UNDISCLOSED to changelog readers.

Evidence at the sealed head: `repo:CHANGELOG.md#L33-L35@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:docs/cli.md#L161-L174@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/src/main.rs#L495-L507@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L1319-L1325@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L1407-L1415@938f89fdc1b965b97b831a9c01b728a1df5ebe53`. Read the final changelog claim against the intended input kind and the documented command list.

### M-F-4. The new tests consult the wall clock

CONFIRMED · SOURCE · LOW · INTRODUCED · REQUIRED_REPAIR under the binding testing standard. Both added CLI tests call `temp_dir`, whose timestamp comes from `SystemTime::now()` and is required to follow the Unix epoch. The timestamp serves as a directory-name component and the assertions derive their expected filename from the created path, which limits ordinary variability. It still creates an unrelated failure condition before the intended command runs and contradicts rule 7, which requires a harness-supplied controlled substitute for wall clock reads. The use of `create_dir_all` also accepts an existing directory without proving exclusive ownership. Prevalence of either failure is UNKNOWN. The naming mechanism is apparent to code reviewers, with no exception stated in the sealed PR body. Intent of letting a test fail on clock setup is UNKNOWN.

Evidence at the sealed head: `repo:crates/wesley-cli/tests/schema_parse_location.rs#L7-L15@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/tests/schema_parse_location.rs#L82-L89@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/tests/schema_parse_location.rs#L122-L133@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:docs/testing-standard.md#L209-L232@938f89fdc1b965b97b831a9c01b728a1df5ebe53`. The next check is review of scratch ownership and cleanup, including failure before normal completion.

## Attempts and bounds

The source walks distinguish code paths that appear sound from ones that fail the proposed oracle. They supply no runtime observations.

- **M-A-1 · CONFIRMED_FINDING.** Hypothesis that the single CLI pre-lowering pass separates all bad-schema cases from operation failures. Followed a missing explicit root from schema CST to the resolver’s field lookup, with the parser/pre-lowering path as the control. Oracle is the changelog’s file-attribution promise. Result is M-F-1. No runtime witness.
- **M-A-2 · CONFIRMED_FINDING.** Compared Git producer locator with diagnostic locator for absolute and repository-root-relative path spelling. Oracle is that historical bytes and historical label refer to the same Git tree path. Result is M-F-2. No runtime witness.
- **M-A-3 · CONFIRMED_FINDING.** Compared both operation subcommands that consume the shared parser. Oracle is the changelog’s universal wording when applied to operation input. Result is M-F-3. The narrower PR-body claim concerns schema inputs.
- **M-A-4 · CONFIRMED_FINDING.** Traced test scratch setup against the wall-clock and ownership requirements. Result is M-F-4. Actual collision or clock failure was not measured.
- **M-A-5 · NOT_REPRODUCED by source inspection.** The exact old/new path-swapping hypothesis did not hold for explicit files: the reader pairs each path with its content and the parser attaches its own pair. The old then new lowering order is preserved from `diff_schema_sdl`. The new CLI test only supplies malformed `--old` with a good `--new`, so there is no added runtime oracle for the flipped pair or either revision-side diagnostic. Evidence at the sealed head: `repo:crates/wesley-cli/src/main.rs#L324-L331@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/src/main.rs#L1345-L1388@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L77-L84@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/tests/schema_parse_location.rs#L31-L60@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.
- **M-A-6 · NOT_REPRODUCED by source inspection.** The hypothesized change to serialized error fields did not appear in the delta. `Display` uses coordinates when both are present. The CLI matches the same pair and delegates other formatting to core. The integration tests cover known coordinates and the core unit tests cover absent coordinates, while partial coordinates and CLI fallback remain unexecuted here. Evidence at the sealed head: `repo:crates/wesley-core/src/domain/error.rs#L6-L89@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/domain/error.rs#L92-L116@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-cli/src/error.rs#L75-L87@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.
- **M-A-7 · NOT_ATTEMPTED.** Runtime cost of schema-aware selections. Source confirms one extra full parse and lowering pass for schema input that passes the first check. The resolver then still parses to extract root types. This is a work-count observation, with the elapsed-time effect UNKNOWN. Evidence at the sealed head: `repo:crates/wesley-cli/src/main.rs#L469-L483@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L53-L56@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L1157-L1166@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/adapters/apollo.rs#L3298-L3306@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.

The PR’s behavior-page checklist is marked complete, but the sealed file list adds a changelog entry and type-level Rustdoc with no change to `docs/cli.md` or its help source. The reference’s existing exit-status section has no diagnostic format. Wesley `AGENTS.md` separately asks for the page describing behavior to change. The rustdoc is adequate to document the library format at its type. The CLI reference and changelog serve different reader jobs. Evidence at the sealed head: `repo:AGENTS.md#L26-L33@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:AGENTS.md#L45-L54@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:docs/cli.md#L177-L180@938f89fdc1b965b97b831a9c01b728a1df5ebe53`, `repo:crates/wesley-core/src/domain/error.rs#L8-L22@938f89fdc1b965b97b831a9c01b728a1df5ebe53`.

## Coverage matrix

Only the rows relevant to public command wiring, source identity, and standards apply. The scope has no changed polling, deadlines, saved trust receipts, or generated recovery commands.

| Stateful review row | Status | Evidence and limit |
| --- | --- | --- |
| Polling or retry loops | INAPPLICABLE | No changed loop or retry behavior. |
| Saved positive evidence | INAPPLICABLE | No saved acceptance or revocation contract. |
| Identity, switch, or readiness decisions | NOT_EXERCISED | Historical source identity compared in M-A-2 by inspection. Real producer-path agreement remains unexecuted. |
| CLI and recovery commands | NOT_EXERCISED | M-A-1, M-A-3, and M-A-5 trace the parser-to-stderr flow. No real command execution was assigned. |
| Repository conventions | NOT_EXERCISED | M-A-4 gives a source-level standards violation. No native checks were run in this inquiry. |

_Table 1. Command and source-identity coverage for this source-only inquiry._

No faulty runtime witness requires correction. Live Git, formatter and preflight results, historical RED and load-bearing assertion calibration, line-ending variations, CLI fallback, and performance remain outside this testimony.
