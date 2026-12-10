# Watson: first deposition

Case: bs-wesley-1107-r1. Phase: initial inquiry, first deposition. Plain voice.
Target: flyingrobots/wesley PR #1107, base 4a9b8a91c79142d504bec45305dccf5e326c4072, head 7d7e6ad36c3dda8dc49eabfae3a5340c3c59a2c3.

## Prior exposure and what I read

- Prior exposure: none to this repository or PR beyond the role packet and the task prompt from the front office. The prompt listed files to read; it did not state any conclusion.
- Read: the role packet; the PR snapshot (title, body, base and head IDs) at `CASE/evidence/front_office/pr-1107-snapshot.json`; the issue at `CASE/evidence/front_office/issue-1052.json`; the full diff at `CASE/evidence/front_office/pr.diff`. From the head export `CASE/copy` I read: `schemas/wesley-target-descriptor-v1.schema.json` (whole), the Unreleased part of `CHANGELOG.md`, `test/fixtures/external-targets/hello-wesley-target/README.md`, `test/fixtures/external-targets/README.md`, the `target` section of `docs/cli.md`, the lines of `crates/wesley-bin/README.md` that mention targets, `crates/wesley-bin/src/target.rs` (capability checks and the `ExternalTargetCapabilities` struct), and part of `crates/wesley-bin/tests/cli/target.rs` (the all-diagnostics test, which asserts exit code 2). I also ran a repository-wide grep in the export for `requiresNetwork`, `requiresAmbientFilesystem`, `target verify` and `descriptor` to find every page that a reader of the descriptor format could consult.
- Not read: HOLMES.md, MORIARTY.md, other roles' evidence, the pilot test log, the PR comments (the RED/GREEN evidence they hold is REPORTED in the body, and I did not check it).
- Ran: no probes, no builds, no tests. Read-only grep and file reads only. Every observation below is SOURCE (reading bytes) or INFERENCE.

## Audiences

1. Maintainer deciding whether to merge.
2. Consumers of `schemas/wesley-target-descriptor-v1.schema.json`: tools that validate descriptors with the schema, and tools that read descriptors after validating them.
3. External target authors who write a `target-descriptor.json`.

## Per-perspective answers

### Maintainer deciding merge

Can I tell what changed and why? Yes. The PR body states the problem (schema requires two flags; `target verify` defaults them to `false` through `#[serde(default)]`), the chosen direction (change the schema, not the CLI), the rejected alternatives, and the compatibility effect (widening only; `$id` unchanged). The diff matches that description: two names leave `capabilities.required`, and each flag keeps `"const": false` and gains `"type": "boolean"` and `"default": false`. I confirmed in `crates/wesley-bin/src/target.rs` that both fields carry `#[serde(default)]` and that `true` produces `target.capability.network_denied` / `target.capability.ambient_filesystem_denied`.

Can I map it to the issue's acceptance? Mostly yes. Item 1, "match descriptor schema, target verifier and documented defaults": the schema and the verifier now agree on the two flags, and the hello target README now documents the default. Item 2, "preserve explicit refusal ... and add a consistent omitted-field fixture": `const: false` remains, and the new fixture `crates/wesley-bin/tests/fixtures/omitted_capabilities_target_descriptor.json` is used by both a schema test and a CLI test.

Do I need to do anything? Nothing in the material asks the maintainer to act beyond the merge. The test evidence (RED at `e010b423`, GREEN at `c306d9b5`, mutation results) is REPORTED by the author; I did not see it run.

One point I could not settle as a reader: the PR body's "Invariant affected" says "A target descriptor is accepted by the published schema if and only if `target verify` reports no capability diagnostics for it." Read literally, this is a much wider claim than the change supports. It is about the whole descriptor, not only the two flags, and "reports no capability diagnostics" is also true for a descriptor that fails to parse, or that `target verify` rejects for a non-capability reason. The next sentence narrows it ("Both treat an omitted capability flag as `false`, and both refuse either flag set to `true`"), and that narrower statement is what the change and tests address. A maintainer who takes the first sentence as a stated, tested invariant would over-read the coverage. See W-F-3.

### Consumers of the schema

Do I need to change anything? The CHANGELOG entry and the PR body both say the schema now accepts descriptors that omit the two flags. For a consumer that only validates descriptors, there is nothing to do: everything valid before is still valid. The PR body says so directly ("Every descriptor that was valid before is still valid"). The CHANGELOG entry implies it ("making both optional") but does not say it.

For a consumer that validates a descriptor and then reads `capabilities.requiresNetwork` or `capabilities.requiresAmbientFilesystem`, there may be something to do, and I could not tell that from the CHANGELOG. Before this change, schema validity guaranteed both keys were present. After it, a valid descriptor can lack them. JSON Schema draft-07 `default` is an annotation; a standard validator does not insert the value. A consumer that relied on presence must now treat absence as `false`. The CHANGELOG entry says "optional with `\"default\": false`", which a reader can take as "the validator will fill in false", or as "nothing changes for me". Neither the CHANGELOG nor the PR body tells readers of descriptors to apply the default themselves. See W-F-1.

Can I tell which copy of the schema I have? The PR body's "Failure modes" says the `$id` and `v1` name are unchanged, so two copies cannot be told apart by identifier, and that a tool holding the older copy will still reject descriptors that omit the flags. That is useful, but it appears only in the PR body. The CHANGELOG entry, which is the place a schema consumer reads, does not mention that the published schema's meaning changed under the same `$id`, nor that an author must keep writing `false` explicitly to satisfy validators that still hold the old copy. The entry is filed under "Fixed", not "Changed". A consumer scanning "Changed" for format changes would miss it. See W-F-2.

### External target authors

Do I need to change anything? No. An existing descriptor that writes both flags as `false` (as the hello fixture still does) stays valid under both schema copies and under `target verify`. The hello target README now says the flags are optional, default to `false` in both the schema and `target verify`, and that `true` is refused, naming the two diagnostic codes and exit status 2. That is clear and I could follow it.

Can I tell this from where I would look? Partly. The only page that describes the descriptor fields is the hello target README, reached from `test/fixtures/external-targets/README.md` and from `crates/wesley-bin/README.md`. `docs/cli.md` lists `target verify <descriptor> [--json]` with no field description. No other maintained page mentions the two flags. So the hello README is the de facto reference, and it is correct as far as I can read it.

Two small reader points, neither of which I judge would lead an author to a wrong action:

- The hello README says "The descriptor's ... flags are optional", while the hello `target-descriptor.json` it describes still sets both to `false`. A reader can reconcile this ("optional, and this example writes them anyway"), but the README does not say whether writing them explicitly is recommended. Given the PR body's note that older schema copies still require them, an author who wants to be valid everywhere should keep writing them; only the PR body says so.
- The README's "exits with status 2" for a descriptor whose only problem is `true` in one flag: I saw the existing test assert status 2 for a descriptor with many errors at once, including both denials. I did not see a test of a descriptor whose only error is one denial. I read this as plausible (the verifier returns invalid, and invalid maps to 2), not confirmed. UNRESOLVED as a doc claim; it is a check for another role, not a reader confusion.

## Cited observations

| ID | Observation | Basis | Evidence |
| --- | --- | --- | --- |
| W-C-1 | The schema now lists only `inputs` and `outputs` in `capabilities.required`; both flags keep `"const": false` and add `"type": "boolean"`, `"default": false`. | SOURCE | `CASE/copy/schemas/wesley-target-descriptor-v1.schema.json` lines 45-70; diff hunk on that file |
| W-C-2 | `target verify` deserializes both flags with `#[serde(default)]` and emits a denial diagnostic for `true`. | SOURCE | `CASE/copy/crates/wesley-bin/src/target.rs` lines 245-262, 364-372 |
| W-C-3 | The CHANGELOG entry is under Unreleased, Fixed, and does not mention that the schema's `$id` is unchanged, that older copies still reject omission, or that readers of descriptors must supply the default. | SOURCE | `CASE/copy/CHANGELOG.md` line 70 |
| W-C-4 | The PR body discloses the unchanged `$id` and the old-copy rejection under "Failure modes". | SOURCE | PR snapshot body, "Failure modes" |
| W-C-5 | The hello target README is the only maintained page describing the two flags; `docs/cli.md` gives usage only. | SOURCE (grep of head export) | `CASE/copy/test/fixtures/external-targets/hello-wesley-target/README.md` line 5; `CASE/copy/docs/cli.md` lines 107-123 |
| W-C-6 | The PR body's stated invariant ("accepted by the published schema if and only if `target verify` reports no capability diagnostics") is broader than what the change and its tests address (the two flags). | SOURCE, INFERENCE | PR snapshot body, "Invariant affected"; diff |

## Reader findings (provisional, for adjudication)

These are reader-comprehension findings. I assign no repair and no final disposition; status and severity are my reading only.

**W-F-1. Readers of descriptors are not told that a schema-valid descriptor may now lack the two flags and that they must treat absence as `false`.**
- Status: HYPOTHESIS (that any consumer reads these fields after schema validation is unknown to me).
- Basis: SOURCE (CHANGELOG, PR body), INFERENCE (draft-07 `default` is an annotation).
- Impact if triggered: a downstream tool that validates with the published schema and then reads `capabilities.requiresNetwork` → meets a missing key in a now-valid descriptor → may error, or may treat `undefined` as something other than `false`.
- Severity (reader view): UNKNOWN; depends on whether such consumers exist. Prevalence: UNKNOWN.
- Origin: INTRODUCED (the guarantee of presence is removed by this change).
- Disclosure: the widening is DISCLOSED to maintainers in the PR body and to consumers in the CHANGELOG; the consequence for readers of the fields is UNDISCLOSED to both.
- Next check: look for in-repo or documented consumers that read these keys from a validated descriptor without a default (for example JavaScript or TypeScript tooling in the repo).

**W-F-2. The CHANGELOG entry does not carry the compatibility notes that the PR body gives.**
- Status: CONFIRMED as a fact about the text (W-C-3, W-C-4); whether it misleads a reader into a wrong action is my judgment.
- Basis: SOURCE.
- Impact chain: a schema consumer reading the CHANGELOG (filed under Fixed) → does not learn that the same `$id` now has different meaning and that older cached copies still reject omitted flags → may publish or accept descriptors that omit the flags while another party validates with the older copy, and see unexplained rejections.
- Severity (reader view): LOW to MODERATE; the effect is a rejection, not a silent acceptance of a granted capability.
- Origin: INTRODUCED. Disclosure: DISCLOSED in the PR body (maintainers); UNDISCLOSED in the CHANGELOG (schema consumers, target authors).
- Relevance: acceptance criterion "Docs and CHANGELOG match the behavior". The entry is accurate about behavior; what it omits is migration guidance, so whether this criterion is met is a judgment for the front office.

**W-F-3. The PR body's "Invariant affected" sentence overstates the scope of what is aligned and tested.**
- Status: CONFIRMED as a reading of the text (W-C-6). Whether the broad "if and only if" is in fact false for some descriptor I did not test; that is for Holmes or Moriarty.
- Basis: SOURCE, INFERENCE.
- Impact chain: maintainer reading the invariant → believes schema and verifier are proven equivalent for all descriptors → may skip checking other divergences between the schema and `target verify` (for example name or path patterns, which I did not compare).
- Severity (reader view): LOW. The audience is the merging maintainer only; the PR body is not shipped.
- Origin: INTRODUCED in the PR body. Disclosure: N/A.

## Things I could follow without difficulty

- What changed in the schema, and why the schema and not the CLI was changed.
- That `true` is still refused by both the schema and `target verify`.
- That existing descriptors with explicit `false` need no change.
- The hello target README's new paragraph, which states the default, the refusal, and the diagnostic codes in one place.

## Limits

- No execution. I did not run the new tests, the verifier, or a JSON Schema validator. Every behavioral statement is from reading source.
- I did not verify the author's RED/GREEN or mutation evidence; it is REPORTED.
- I did not compare the schema and `target verify` beyond the `capabilities` object, so I cannot say whether the wider invariant in W-F-3 holds or fails.
- I did not search outside the head export for downstream consumers of the schema (W-F-1's next check).
- I did not read AGENTS.md or the testing and Rust standards, so I make no statement about the repository-rule acceptance criterion.
- This is a simulated reader assessment by one agent, not a usability study.
