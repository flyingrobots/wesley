# Watson, first deposition (reader assessment)

Case: wesley-pr1130-r4. Target: flyingrobots/wesley#1130 at head
9d739797cc3ad0f8ab603abc8055494f3a407575, base
713a6cd0eee2cf7679d3d77de7baad80008f1822. Phase: initial inquiry, first
deposition. Plain voice. No probes run, no repairs proposed.

## Declaration

- Prior exposure: none to this pull request or to earlier rounds of this
  series. Fresh context. I have not read the pull request comments, the
  `baker-street/pr-1130` branch, or any other case directory.
- Read (SOURCE): the packet; `source/pr-1130-body.md`; `source/issue-1120.json`,
  `source/issue-1131.json`, `source/issue-1136.json` (title and body);
  `git diff base..head` for CHANGELOG.md, docs/ci.md,
  crates/wesley-cli-canon/{Cargo.toml,README.md,src/lib.rs,tests/*},
  xtask/src/main.rs, xtask/src/preflight.rs; full head text of
  xtask/src/packaged_tests.rs and xtask/tests/packaged_tests.rs; xtask/src/main.rs
  lines 30-170 (error rendering and command dispatch); CHANGELOG.md heading
  structure; a `git grep` at head for remaining references to the moved
  fixtures (none outside the crate).
- Not read: RELEASE.md, docs/testing-standard.md, docs/rust-standard.md,
  xtask/src/package_archives.rs, rust-native.yml, PR comments (withheld by
  rule). Nothing executed; every behavioural statement below is from source
  reading or the PR body (REPORTED).

## Audience and material

| Audience | Material they would read |
| --- | --- |
| Maintainer deciding the merge | PR body, issues #1120/#1131, diff |
| Contributor running `cargo xtask preflight` | docs/ci.md, `cargo xtask --help`, the command's console output |
| Release operator | CHANGELOG.md, crate Cargo.toml, README, docs/ci.md |
| Downstream consumer or packager | crate README, packaged Cargo.toml, CHANGELOG.md |
| Contributor adding tests or `include_str!` reads to the crate | test-file module docs, Cargo.toml comment, docs/ci.md, gate failure output |

_Table 1. Audiences and what each would read._

## Per-perspective answers

### Maintainer deciding the merge

Can I tell what this does? Yes. The body separates the fix (fixture move,
excluded schema test) from the gate, explains why the scope grew past #1120,
lists rejected alternatives, and is candid about which unit tests were never
shown red and that the gate was never red in branch history (only in throwaway
trees). Failure modes are named, including the residual one (a path that
climbs above the workspace root).

Can I tell whether the issue acceptance is met? Mostly, with two gaps:

- #1131 Acceptance 3 asks that the gate's added time be "measured and stated
  in the pull request, against the 10 minute preflight budget". The body says
  only that the fresh build "compiles the crate's dependencies each time: about
  28 seconds on the author's machine". It does not say whether 28 s is the whole
  step (it also runs `cargo package` with its verification build, `tar`, and the
  tests) or only the dependency compile, and it never names the 10-minute
  budget. It also does not state the cost of the two new integration tests in
  `xtask/tests/packaged_tests.rs`, which run inside `cargo test --workspace` in
  preflight and whose own header says "Size class: large ... Budget: 60 seconds
  per test", each invoking nested `cargo package` + `cargo test` up to twice.
  A maintainer cannot read off the total preflight increase. (W-F-1)
- #1131 Definition of Done asks for "the gate's passing run and the mutant's
  failing run in the pull request". Table 2's head and mutant runs are at
  `642e0475`, with full output "in the pull request comment for `642e0475`".
  At the actual head `9d739797` the evidence is Table 3, whose caption implies a
  passing run "on this branch" and a failing mutant run with the variable set.
  A maintainer can piece this together but has to infer that a plain gate run
  at `9d739797` passed; the body does not state it in one place. (W-F-2)

The "Kind of change" box is ticked as "Bug fix: adds a test that was observed
red on the unfixed code", and the next paragraph qualifies it honestly. A
reader who stops at the checkbox gets a slightly stronger impression than the
history supports; the qualification is adjacent, so I record this as
informational only.

"No library code changes" is true in substance; `src/lib.rs` changes only a
documentation example's include path.

The #1114 interaction is disclosed as not rechecked at `9d739797`.

### Contributor who runs `cargo xtask preflight`

What is new? Clear. docs/ci.md lists `cargo xtask packaged-tests` in the
preflight sequence and has a dedicated bullet; `cargo xtask --help` gains a
one-line description ("Run the wesley-cli-canon tests from its packaged crate,
outside the workspace").

How long? Not stated in docs/ci.md. The bullet says the build directory "is
new on every run", from which an informed reader infers a full dependency
compile each time, but there is no figure. Only the PR body gives one (28 s,
author's machine). Part of W-F-1 for this audience.

What will I see? Source reading of `xtask/src/packaged_tests.rs`:

- `xtask: cargo metadata ...`, then `cargo package` streamed normally, then
  `xtask: tar -xzf wesley-cli-canon-<v>.crate -C <scratch directory>`, then
  `xtask: cargo test --locked --offline (in the unpacked wesley-cli-canon-<v>)`.
- The `cargo test` output is captured (`Command::output`) and replayed only when
  the command finishes (lines 91-92, 194-203). During the fresh dependency
  build there is no progress output at all. A contributor may take the silence
  for a hang. Stdout is replayed before stderr, so they are not interleaved.
  (W-F-3)
- On success: `xtask: packaged wesley-cli-canon-<v>: 17 tests passed from the
  unpacked archive` (count REPORTED, not checked).
- The expected `warning: ignoring test repository_schema ...` from Cargo is
  explained in docs/ci.md and the body, so it will not alarm a reader of the
  docs.

What does a failure look like and what do I do?

- A test reading outside the crate: Cargo's `couldn't read <path>` compile
  error on stderr, followed by ``xtask: `cargo test --locked --offline (in the
  unpacked wesley-cli-canon-<v>)` failed with exit code 101``. The `<path>` is
  inside a scratch directory that `TempDir` deletes when the function returns
  (including on the error path), so the contributor cannot inspect it or rerun
  that exact command; the label is not itself a runnable command. Neither the
  error nor docs/ci.md says what to do: move the file into the crate, or put the
  test in a file excluded from the package as `repository_schema.rs` is. The
  last sentence of the docs/ci.md bullet describes that exclusion as a fact
  about one file; a reader can infer the pattern but is not told it is the
  remedy. (W-F-4)
- Zero tests passed: `xtask: packaged wesley-cli-canon tests failed` /
  ` - cargo test passed without running a test`. Clear.
- Missing `tar` or spawn failure: rendered as `Error::Usage`, which prints
  `failed to spawn ...` followed by "Run `cargo xtask --help` for usage." and
  exits 2. The help hint is beside the point for an environment problem. This
  rendering is the existing xtask convention, not introduced here. (W-F-5,
  informational)
- Dependencies not in Cargo's cache: docs/ci.md says the step needs them; when
  run standalone on a fresh clone, Cargo's own `--offline` error is what the
  contributor sees, with no xtask hint. Inside preflight the workspace build has
  already populated the cache, as the body says. Low.
- Scratch inside the workspace: the refusal names the directory and says "set
  TMPDIR to a directory outside it". Actionable.

docs/ci.md says the gate fails "when no test ran"; the code fails when zero
tests *passed* (`require_tests_ran`). These coincide unless every test is
ignored. Informational.

docs/ci.md does not mention `--allow-dirty`. A contributor may not realise the
gate packages their working tree as it is, uncommitted edits included. Whether
untracked, non-ignored files in the crate directory are also packaged (which
would let a local run pass on a fixture the contributor forgot to add, with CI
then failing) is a Cargo behaviour I did not check. The consequence would be a
late CI failure, not a missed defect. Informational; question for Holmes.

### Release operator

Do I need to change anything? Nothing in the material asks for action. The
CHANGELOG Fixed entry names the crate, the fixture move and the excluded test;
the Cargo.toml comment explains the `exclude`. The Cargo warning on every
package of this crate is explained in docs/ci.md, but I did not read RELEASE.md,
and nothing in the diff adds a note there. An operator who works only from
RELEASE.md would meet the warning in `package-crates` / `publish-crates` output
unexplained. Whether any release step treats warnings as failures I cannot tell
from what I read. (W-F-6, low; question for Holmes or Moriarty)

### Downstream consumer or packager

The README now says the schema "is not part of the packaged crate" and links
to it, and says both `qw` fixtures "are in the packaged crate". A packager
running `cargo test` from the `.crate` can expect it to compile (REPORTED by the
body; not executed here). The README does not say the schema-validation test
is absent from the package; a packager comparing counts with the workspace (one
fewer test) gets no explanation in the package itself, only in docs/ci.md in
the repository. Informational.

The README link points at `blob/main`, not at a tagged version. For a `v1`
schema this is unlikely to mislead, but a reader of an older published crate
would be sent to the current file. Informational.

The packaged manifest still declares `jsonschema`, which no packaged test uses;
disclosed in the body and tracked by #1136. A packager pays its compile cost.

### Contributor adding tests or `include_str!` reads to the crate

The guidance exists but is scattered: `tests/canon_vectors.rs` module doc
("Every input is inside the crate directory, so these tests also build from the
packaged crate"), the module doc of `tests/repository_schema.rs`, the comment in
Cargo.toml, and the docs/ci.md bullet. The crate README says nothing about the
rule. In practice the gate itself will stop them, so the risk is a confused
failure (W-F-4), not an undetected defect. A contributor who chooses the
exclusion route gets no warning that an excluded test no longer runs from the
package; that is by design and the Cargo warning names it.

## Claims

| ID | Proposition | Source | Assessment | Basis |
| --- | --- | --- | --- | --- |
| W-C-1 | docs/ci.md lists `cargo xtask packaged-tests` in the preflight sequence, after `lean-core-check`, matching `preflight.rs` | docs/ci.md, preflight.rs | SUPPORTED | SOURCE |
| W-C-2 | `cargo xtask --help` documents the new command | main.rs | SUPPORTED | SOURCE |
| W-C-3 | No tracked file at head still refers to `test/fixtures/cli-canon/qw.canon.*` | git grep at head | SUPPORTED | SOURCE |
| W-C-4 | The PR states the gate's added time against the 10-minute preflight budget (#1131 Acceptance 3) | #1131 | UNRESOLVED: a 28 s figure of unclear scope is given; the budget is not named; integration-test cost not stated | SOURCE |
| W-C-5 | The PR contains the gate's passing run and the mutant's failing run (#1131 DoD) | #1131 | UNRESOLVED at head: Table 2 is at `642e0475`, outputs are in a comment I may not read; Table 3 implies runs at `9d739797` | SOURCE, REPORTED |
| W-C-6 | docs/ci.md tells a contributor how long the step takes | audience question | REFUTED: no duration is stated | SOURCE |
| W-C-7 | The gate's failure output tells a contributor what to do | audience question | REFUTED for the outside-the-crate failure; SUPPORTED for the scratch-in-workspace refusal | SOURCE |
| W-C-8 | The `cargo test` output is shown while it runs | audience question | REFUTED: captured and replayed at the end | SOURCE |

_Table 2. Reader-relevant claims._

## Findings

| ID | Summary | Status | Severity | Origin | Disclosure | Disposition (suggested) |
| --- | --- | --- | --- | --- | --- | --- |
| W-F-1 | Added preflight time is not stated in a form a maintainer or contributor can use: 28 s of unclear scope, no comparison to the 10-minute budget #1131 names, no figure for the two new large integration tests, nothing in docs/ci.md | CONFIRMED (as a reading of the text) | LOW to MODERATE: bears on #1131 Acceptance 3 | INTRODUCED | Partly disclosed (PR body only) | For front-office adjudication against #1131 Acceptance 3 |
| W-F-2 | Passing gate run at the exact head is implied, not stated; Table 2 evidence is at an earlier commit | CONFIRMED (as a reading) | LOW | INTRODUCED | DISCLOSED that Table 2 is at `642e0475` | INVESTIGATE whether a head run is recorded |
| W-F-3 | No output during the captured `cargo test`, including the full dependency build | CONFIRMED (SOURCE) | LOW: contributor may think the step hung | INTRODUCED | UNDISCLOSED | FOLLOW_UP candidate |
| W-F-4 | Outside-the-crate failure gives no remedy; the reported path is in a deleted scratch directory; the failing-command label is not runnable | CONFIRMED (SOURCE) | LOW | INTRODUCED | UNDISCLOSED | FOLLOW_UP candidate |
| W-F-5 | Spawn failure (e.g. missing `tar`) points to `--help` and exits 2 | CONFIRMED (SOURCE) | INFORMATIONAL | PRE_EXISTING convention, EXPOSED by the new step | UNDISCLOSED | ACCEPTED or FOLLOW_UP |
| W-F-6 | The per-package Cargo warning is explained in docs/ci.md but possibly not where a release operator looks (RELEASE.md unread) | HYPOTHESIS | LOW | INTRODUCED | DISCLOSED in docs/ci.md and PR body | INVESTIGATE |

_Table 3. Reader findings. Impact chains: W-F-1 maintainer cannot verify #1131 Acceptance 3 from the body; contributor cannot plan for the step. W-F-4 contributor hits an unfamiliar compile error in a vanished path and must work out the remedy from scattered comments. None of these lets a defect through; the gate itself is the backstop._

## Questions for other roles

- Is 28 s the whole gate or only the dependency compile, and what do the two
  xtask integration tests add to `cargo test --workspace`? (Holmes)
- Does `cargo package --allow-dirty` include untracked, non-ignored files from
  the crate directory? (Holmes)
- Does any release step fail on Cargo warnings, given the new
  `ignoring test repository_schema` warning? (Holmes or Moriarty)
- Is "17 tests" correct at head? (Holmes)

## Result

I can follow the change and, as a maintainer, understand what it does and why.
As a contributor I know the step is new and what it proves, but not how long it
takes, and if it fails on an outside-the-crate read I would have to work out
the remedy myself. As a release operator or downstream packager I see nothing I
must change. The one place where the text may fall short of a recorded
criterion is #1131 Acceptance 3 (time against the 10-minute budget).

## Limits

Source reading only; no command executed. RELEASE.md, the two standards, the
pull request comments and the CI workflow were not read. Severity labels are
suggestions for adjudication, not decisions.
