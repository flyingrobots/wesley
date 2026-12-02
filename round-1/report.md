## Two misleading diagnostics

<a name="historical-schema-diff"></a>

### F-2 · Historical schema diff names the wrong Git path

> “I asked for the volume under the mark upon the notice,” _said Moriarty._ “The librarian brought me nothing. The volume was there all the while, under another mark.”

#### Finding

When `schema diff --against` encounters malformed SDL in an old revision, its diagnostic includes the revision and a path. From the repository root the label worked. From a nested directory, Wesley printed `938f89fdc1b965b97b831a9c01b728a1df5ebe53:parser-syntax-error.graphql`, and `git show` rejected it with exit 128. Git had read the file at `test/fixtures/parser-diagnostics/parser-syntax-error.graphql`. An absolute `--schema` argument also produced a label that differed from the repository-relative path Git read. [CLI trial A-4 through A-6](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/cli-diagnostics.log)

#### Suggested repair

**R-2.** Carry the exact revision and repository-relative path used by the Git reader into the diagnostic. A regression test should show that the locator printed from a nested directory or with an absolute argument opens the malformed blob and identifies the correct line and column. Retain the check that a bad explicit `--new` file gets its own label.

<a name="operation-selections"></a>

### F-3 · Operation selections blames a valid operation

> “The enclosure is perfectly sound,” _said Moriarty._ “Will you oblige me by looking for the missing entry in the register itself?”

#### Finding

A schema named `Missing` as its query root without defining that type. The operation itself was valid, but Wesley printed `good-operation.graphql: Lowering error: Unknown selection parent type 'Missing' in operation`. A reader following the filename would open the wrong file. The opposite control, a malformed operation with a sound schema, correctly named the operation file. [CLI trials A-2 and A-7](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/cli-diagnostics.log)

#### Suggested repair

**R-3.** Preserve the origin of each error through schema preparation and operation resolution. Require the schema filename for an undefined schema root and the operation filename for an operation syntax error. Use both filenames when a failure genuinely depends on both inputs. Check a valid pair and a genuine operation selection error with a valid schema. These are proposed regression controls.

## Remaining repairs

Complete these items alongside R-2 and R-3 before asking for a fresh decision.

### F-4 · Formatting stops preflight

> _The clerk halted at the first leaf. Until the hand was set to rights, the remaining papers could not be examined._

**R-4.** Format the two Rust hunks. Run `cargo xtask preflight` on the final commit and record its result. The fresh reviewed-head run stopped at formatting and the base formatting check passed.

### F-1 · The release note leaves command coverage unclear

> “When an announcement says every door, Watson,” _said SHA-lock HOLMES,_ “a visitor may reasonably suppose that the side entrance is included.”

**R-1.** Name the commands that add filenames, and credit Wesley with converting Apollo’s byte index into line and column. The wording can lead readers to expect both operation commands to do so, but `operation directive-args` printed bare coordinates. If the repair adds coverage for that command, include a regression test for it.

### F-5 · The PR leaves the earlier test failures unspecified

> “We have the account of a trial,” _said my companion._ “I should like to know which assertion the trial put to proof.”

**R-5.** Inventory the tests in the PR description and name the assertions observed to fail before the fix and pass after it. Identify any missing results from when the tests were written and distinguish those from the later run in this case.

### F-6 · The CLI guide omits the new diagnostic forms

> _I had read the new circular. When I turned to the directions upon the counter, there was still no word of how I was to find the old volume._

**R-6.** Update the maintained CLI instructions and the PR checklist. Explain historical source labels and that these errors are printed as text on stderr even when a command’s result is requested as JSON.

### F-7 · Operation selections lowers the schema twice

> _I found the same folio upon the clerk’s desk a second time. He had already made his examination of it._

**R-7, follow-up.** The review found a second full schema lowering on the successful selection path. Its cost was not measured. Share the lowered schema if it fits the attribution repair.

### F-8 · CLI test fixtures survive a failed assertion

> “Interrupt the trial,” _said Moriarty,_ “and see who comes to clear the desk.”

**R-8.** Give each CLI test an exclusively owned temporary directory with cleanup on failure, and remove the test’s direct wall-clock dependency. The two failed tests in this review’s fresh base run left their fixtures in scratch. [Scratch inventory](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/base-scratch.txt)

## What the checks establish

The two demonstrated attribution failures are marked in the formal review. The duplicate lowering remains a follow-up. The remaining requirements concern formatting, test evidence, fixture cleanup, and guidance.

At the reviewed commit, the two CLI and three core integration tests passed. In an independently built base copy, two CLI path assertions and the core `Display` assertion failed. The other two core coordinate tests passed there. The CLI sweep stopped at its first failed assertion on base, so that result cannot establish whether each later route would have failed. The two in-module formatter tests were outside these integration targets. The author’s earlier test run was reported in the PR. The archive records the new review-time run. [Head tests](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/cargo-test.log) · [Base replay](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/cargo-test-base.log) · [Preflight](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/moriarty/preflight.log)

Source inspection found that the structured library error fields were unchanged. The review covers the recorded commit and the observed macOS runs. Windows, arbitrary Git path forms, and performance were outside those runs. Reassess the affected findings when the PR changes. [Sealed basis](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/case/SEALED-BASIS.md) · [Evidence manifest](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/case/MANIFEST.md) · [Decision check](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/checker.md) · [Errata](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-1/evidence/case/ERRATA.md)
