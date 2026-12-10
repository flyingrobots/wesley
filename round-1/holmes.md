# HOLMES report: bs-wesley-pr1109-r1 (triage, plain voice)

## Reading and execution basis

- Read: `git diff 82a8d418..eb478b84` (3 files, +7 lines: README.md, crates/wesley-bin/README.md, CHANGELOG.md); crates/wesley-bin/Cargo.toml; CHANGELOG.md sections; docs/rfc/0001-wesley-cli.md (lines 60-125, 545, 574); xtask docs_check.rs and docs_replay.rs (headers only); the flyingrobots/wesley-cli repo through `gh api` (README, workspace Cargo.toml, crates/wesley-cli/Cargo.toml, wesley-cli-typescript Cargo.toml, CHANGELOG, AGENTS.md, crates list).
- Queried: crates.io API for `wesley-cli` and `wesley-bin` (generic user agent, read-only); `gh pr view 1109` for draft/mergeable/check names.
- Not run: no builds, tests or xtask. Did not read PR review or bot comments. Check conclusions shown by `gh` were empty strings for most checks (not read as pass or fail).
- Prior knowledge: none of the target beyond the packet.

## Claims

H-C-1 "`wesley-bin` is the Wesley compiler and installs the `wesley` executable." SUPPORTED, SOURCE. crates/wesley-bin/Cargo.toml: package `wesley-bin`, `[[bin]] name = "wesley"`.

H-C-2 "Releases up to `0.4.0-alpha.2` published it as `wesley-cli`." SUPPORTED, SOURCE + REPORTED (crates.io). crates.io lists `wesley-cli` versions 0.0.2 through 0.4.0-alpha.2, none yanked, 0.4.0-alpha.2 created 2026-12-03; description "Wesley native CLI" matches wesley-bin's description. I did not diff the earlier crate contents. Limit: "up to" covers all versions only if every earlier `wesley-cli` release came from this crate; description and CHANGELOG are consistent with that but not proof.

H-C-3 `wesley-bin` is not on crates.io (implied by "its first crates.io release" and by the README's existing sentence about the rename on `main`). SUPPORTED, REPORTED. The crates.io API returns "crate `wesley-bin` does not exist".

H-C-4 "Wesley CLI [flyingrobots/wesley-cli] ... will take over the `wesley-cli` name" with the extension's first crates.io release. UNRESOLVED as a plan; correctly framed as future ("will"), so not a false present-tense claim. Basis SOURCE. Support found: the other repo's README lists a package `wesley-cli`, and its AGENTS.md calls the family `wesley-cli`. Contrary or complicating evidence: (a) the other repo's `crates/wesley-cli/Cargo.toml` has `name = "wesley-cli-family"`, version 0.1.0-alpha.1, so no crate there is currently named `wesley-cli`; (b) wesley's RFC 0001 (line 120) says renaming "does not free or transfer" the old crate identity and allows "a scoped or distinct registry identity" for the new component, and line 118 says published identifiers "MAY be scoped ... record the mapping". I found no decision record, issue or ADR in the two repos that commits to publishing under `wesley-cli`. The plan may live in #1108 or elsewhere I was not asked to read; I did not look. Same owner publishes both, so the takeover is mechanically possible on crates.io (publish a new version of the existing crate; the version must not already exist).

H-C-5 "Wesley CLI is a separate Wesley extension that compiles command-line parsers." SUPPORTED, SOURCE (loosely). The other repo's description: "Language-neutral CLI semantic compiler, conformance corpus, and TypeScript emitter"; it lowers L1 IR to a CLI canon and emits TypeScript parsers. "Extension" is the author's term; the RFC calls it an "external semantic family", the repo description does not use "extension".

H-C-6 "TypeScript today." SUPPORTED, SOURCE. wesley-cli-typescript crate exists (0.1.0-alpha.1) and CHANGELOG lists its emitters. Limit: unreleased and unpublished; "today" refers to the repo, not a release, which matches the surrounding future-tense framing.

H-C-7 "with other languages planned." SUPPORTED, SOURCE. RFC 0001 lines 74, 106, 545: Rust and Python backends are "future work" and "COULD" items; "not implied acceptance criteria for v1". "Planned" is somewhat stronger than "possible future work" in the RFC; the other repo's README says "native target emitters" without naming languages.

H-C-8 "Linked target https://github.com/flyingrobots/wesley-cli exists." SUPPORTED, REPORTED (gh api: public repo, not private). The CHANGELOG link points to the same URL.

H-C-9 The CHANGELOG entry is placed under Unreleased > Changed and cites #1108. SUPPORTED, SOURCE for placement. The issue number #1108 was not looked up. The entry is separated by a blank line from the rest of the list as other entries are; format consistent with neighbors.

H-C-10 The change leaves the default branch building and its docs checks passing. SUPPORTED by inference only, no execution. Diff is Markdown only; no Cargo, source, or script change. xtask docs_check skips http(s) links (docs_check.rs line 33-34), checks forbidden machine-local path literals (none added; no paths in the new text), and checks packaged READMEs. docs_replay replays shell sessions in README.md; the added text contains no code fence. The pre-existing `cargo install --locked wesley-cli --version 0.4.0-alpha.2` line remains true on crates.io. Limit: I did not run `cargo xtask docs-check`, and I did not read the changed-line interaction with any markdown linter beyond finding none configured.

## Findings

H-F-1 GitHub alert syntax in a crate README that crates.io renders
- Related claims: audience requirement "readers of the crates.io pages".
- Status: HYPOTHESIS. Basis: INFERENCE (no crates.io page for this crate yet; behavior of crates.io rendering of `> [!IMPORTANT]` is from my general knowledge, not checked in this case).
- Evidence: repo:crates/wesley-bin/README.md#L3-L5@eb478b84dbc7e49c8a66d417233f43d22e53f3ee. Also README.md#L54-L56 (GitHub renders it; fine there).
- Impact: crates.io readers of wesley-bin -> may see a plain blockquote that starts with the literal text `[!IMPORTANT]` -> small cosmetic noise at the top of the page. The content stays readable.
- Severity: LOW (cosmetic). Prevalence: UNKNOWN. Origin: INTRODUCED. Intentionality: UNKNOWN. Disclosure: UNDISCLOSED. 
- Disposition: FOLLOW_UP (kept below REQUIRED_REPAIR by the adverse-consequence rule since unconfirmed and cosmetic). Decision relevance: does not prevent the scoped decision.
- Next check: look at how another published crate README with alert syntax renders on crates.io, or change to a plain `**Note:**` paragraph.

H-F-2 The name-takeover plan is stated to readers but not backed by a decision record I could find, and the other repo's crate is not named `wesley-cli` yet
- Related claims: H-C-4. Related contract: acceptance criterion 1 (claims true at head or framed as planned).
- Status: HYPOTHESIS. Basis: SOURCE. 
- Evidence: repo:docs/rfc/0001-wesley-cli.md#L118-L120@eb478b84dbc7e49c8a66d417233f43d22e53f3ee (identity may be scoped or distinct; renaming does not transfer an old identity); flyingrobots/wesley-cli crates/wesley-cli/Cargo.toml (`name = "wesley-cli-family"`, 0.1.0-alpha.1), same repo README ("Packages: `wesley-cli`").
- Impact: readers (README, crates.io, changelog) -> told the name will move to the extension -> if the extension later publishes under another name (`wesley-cli-family` is what its manifest says), the note will be wrong, and users who read it will have been told to expect a name change that does not happen. The text is future tense and so is not false today.
- Severity: LOW. Prevalence: N/A (documentation reader). Origin: INTRODUCED. Intentionality: NO (stated as planned). Disclosure: DISCLOSED (as plan, in the note itself). 
- Disposition: INVESTIGATE (maintainer confirms the plan is decided; if the plan is not decided, soften "will take over" to "is planned to" or "is intended to"). Not REQUIRED_REPAIR, status is HYPOTHESIS and the wording is already future tense.
- Decision relevance: bears on acceptance criterion 1 only if the maintainer says the plan is undecided. Does not prevent READY if the maintainer confirms.
- Next check: ask the maintainer or read #1108 and the wesley-cli issue tracker for the decision.

H-F-3 Note could mislead users who run the documented install command after the extension publishes
- Related claims: H-C-2, H-C-4.
- Status: HYPOTHESIS about a future event. Basis: INFERENCE.
- Evidence: README.md#L57-L58 install command pins `--version 0.4.0-alpha.2`, so it stays correct. `cargo install wesley-cli` without a version, or with a floating requirement, would change meaning when the extension publishes (cargo picks the highest stable version, or fails for prereleases only).
- Impact: users reading older docs/blog posts -> run `cargo install wesley-cli` -> get a different tool after takeover. The new note is the mitigation, so this is context, not a defect in the diff.
- Severity: INFORMATIONAL. Disposition: ACCEPTED (it is what the note is for). No action.

## Material omissions

- The note does not say that `wesley-bin` itself is not yet published, so `cargo install wesley-bin` currently fails. The existing README paragraph directly after it does say the CLI was published as `wesley-cli` at `0.4.0-alpha.2` and renamed on `main`, so a reader can get the correct command. Not recorded as a finding.
- The `wesley-bin` README says "published as `wesley-cli` at `0.4.0-alpha.2`" (line 6 unchanged) while the new note says "Releases up to `0.4.0-alpha.2`". Consistent.

## Coverage limits

- No execution: docs-check, docs-replay, CI results not read (the `gh` check conclusions came back empty for most checks; only dependency-review, Minimum supported Rust SUCCESS and CodeQL NEUTRAL showed). PR is not draft and `MERGEABLE` per gh.
- Did not read issue #1108, #1089 or PR comments; did not diff old `wesley-cli` crate contents on crates.io.
- Did not verify crates.io rendering behavior for alert syntax.
- Did not check the wesley-cli repo's CI or whether its crates are releasable.

## Next checks

1. Maintainer confirms that the extension will publish its crate under `wesley-cli` (H-F-2).
2. Run `cargo xtask docs-check` and `docs-replay` at head, or read the CI result for the PR (acceptance criterion 3).
3. Decide on alert syntax in crates/wesley-bin/README.md (H-F-1).

## Assessment summary (not the Agency's decision)

No claim in the diff is refuted. The single material uncertainty is whether the name takeover is decided (H-F-2); the text frames it as future. No finding exceeds LOW.
