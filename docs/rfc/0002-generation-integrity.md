---
title: Generation integrity
subtitle: Ownership and reproducibility of generated artifacts
summary: Defines how to compare recorded, observed and regenerated files before publication and how to recover an interruption.
type: decision
status: draft
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T16:35:00-08:00
related: [../README.md, rc3-plan.md, ../adr/ADR-0002-generation-integrity.md]
---

# RFC 0002 — Generation integrity

**Proposed · RC-3 WG · 2026-12-20.** [Draft ADR 0002](../adr/ADR-0002-generation-integrity.md). Review [input identity](#1-wg01-generation-inputs), [ownership](#2-wg02-ownership), [publication](#3-wg03-publication), [recovery](#4-wg04-recovery), [verification](#5-wg05-verification) and [overrides](#6-wg06-overrides).

## Executive summary

Wesley should plan the entire output set in isolation before replacing any file. A generator upgrade, a local edit and an obsolete record need different remedies. A Git diff after generation comes too late to preserve overwritten work.

For example, changing only `--codec-import` can change the TypeScript import while leaving the metadata identical. [EmitMetadata](../../crates/wesley-bin/src/emit.rs) records the registry hash, generator, version and execution mode. The [extension provenance contract](../../crates/wesley-core/src/domain/extension_generation/provenance.rs) can verify supplied materials. Neither establishes that every consumed file came from a complete regeneration.

This proposal adds the separate versioned sidecar allowed by [RFC 0001 §8.2](0001-wesley-cli.md#82-reproducibility-and-manifests). It leaves existing provenance, the structural kernel, CLI Canon semantics and existing command behavior intact. Each numbered section is a proposed requirement. The [plan](rc3-plan.md) identifies its minimum controls and required evidence.

## 1. WG01 Generation inputs

Generation MUST account for every material input. Wesley alone compiles first-party GraphQL schema definition language (SDL). Collect the complete declared import graph before lowering. Resolve logical names against independently configured roots. Refuse missing, cyclic or undeclared inputs and dependencies on the ambient environment. Compare the files read with the declared closure. A reader of [one schema file](../../crates/wesley-bin/src/schema_sdl_input.rs) cannot infer that closure.

Write `.wesley/manifest.json` as a closed JSON object with four members. Publish a versioned JSON Schema, limits and independent canonical vectors under the [format rules](../rust-standard.md#14-formats-are-protocols) before admitting v1. Reject duplicate keys at any level, unsupported versions, malformed or noncanonical encodings and over-limit inputs.

| Member            | Required value                                                                                                                                                                                                                                                                                                                                            |
| ----------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `manifestVersion` | Integer 1                                                                                                                                                                                                                                                                                                                                                 |
| `sdlDigest`       | SHA-256 of the canonical array of pairs of logical path and normalized text, sorted by unique path, including every imported document                                                                                                                                                                                                                     |
| `inputs`          | Generator, build revision, emitters, dependencies, templates, formatters and other processing steps with versions and content identities. Include selected roots, declared imports and exact source identities, targets, normalized options including defaults, scalar mappings, modes, profiles, formats and applicable L1, Canon and corpus identities. |
| `files`           | Map from unique project-relative slash paths to records containing `target` and `sha256` over final bytes. Include generated metadata and transformed copies. Exclude the manifest itself.                                                                                                                                                                |

_Table 1.1. Input identity survives even if new options happen to produce the same files._

Use UTF-8 without a byte order mark. Normalize CRLF and CR in SDL to LF and preserve all other whitespace and comments. Canonical JSON uses recursive unsigned UTF-8 key order, literal Unicode, no insignificant whitespace, one final LF and nonnegative integers up to 9007199254740991. Escape only double quotes, backslashes and U+0000 through U+001F, using short escapes where available and lowercase four-digit Unicode escapes otherwise. Apply the same encoding including LF to the digest array. Retain order where meaningful and sort set members by canonical bytes. Omit machine paths, clocks, users and random IDs. Emit generated text with LF.

Represent each sidecar SHA-256 value with 64 lowercase hexadecimal digits. Retain native `sha256:` values in native provenance. Source identity, registry hash, Canon fingerprint, generator identity and behavioral compatibility answer separate questions. No checksum establishes who approved the inputs.

## 2. WG02 Ownership

Planning MUST compare three independently obtained sets. M is the prior manifest, D is observed disk content and R is clean regeneration from a trusted recipe. Compare exact byte digests for every path in their union, including every unexpected entry in dedicated roots. Validate the complete records, input identities and target assignments separately. Changed inputs constitute drift even when every byte matches.

Treat M as untrusted. Validate against independent ownership policy before accessing a destination. Reject absolute paths, empty or dot segments, traversal, separator ambiguities, links, special files, aliases, case collisions and duplicate destinations. Check each ancestor without following links. Reserve state, input and journal paths. A candidate manifest cannot grant ownership of an arbitrary local file. Stop on an unverifiable prior record or unstable snapshot.

| Present paths | Relation                | Disposition                                                   |
| ------------- | ----------------------- | ------------------------------------------------------------- |
| M D R         | M = D = R               | Preserve clean content.                                       |
| M D R         | M = D ≠ R               | Replace stale content.                                        |
| M D R         | M = R ≠ D               | Stop on local edit.                                           |
| M D R         | D = R ≠ M               | Reconcile the stale record only after explicit review.        |
| M D R         | All differ              | Stop on conflict.                                             |
| D R           | D = R                   | Require explicit adoption.                                    |
| D R           | D ≠ R                   | Refuse the unowned overwrite.                                 |
| M R           | Any                     | Require explicit restoration of the missing tracked file.     |
| M D           | M = D                   | Report obsolete and require explicit prune to delete.         |
| M D           | M ≠ D                   | Stop on an edited retired file.                               |
| M             | Only the record remains | Retire the record.                                            |
| D             | Unexpected entry        | Leave untouched and block verification of the dedicated root. |
| R             | New path                | Create after the whole plan is admitted.                      |
| None          | Outside the union       | Take no action.                                               |

_Table 2.1. Absence is a separate observation. A missing manifest on first use leaves every existing file unowned._

A missing file differs from a failed read. Resolve every blocking row before applying even one safe replacement. Emit sorted per-path reasons, input deltas and prior and proposed identities.

## 3. WG03 Publication

Conflicts MUST stop publication before the first destination change. Generate privately, validate the complete plan, then acquire an exclusive writer lock. Recheck inputs, root membership, prior manifest, destinations and approvals under the lock immediately before committing. Restart review if any fact changed.

Stage complete sibling files for same-filesystem replacement. Preserve durable backups and a durable journal identifying old and new digests, absent paths and each planned operation before changing destinations. Record provisional staging so interruption cannot hide unknown files. Publish outputs and approved removals first, the manifest last. Flush files and affected directories before clearing recovery state. Reject a platform that cannot meet the required guarantees. Individual [file replacement](../../crates/wesley-bin/src/artifact.rs) alone cannot commit the set.

## 4. WG04 Recovery

Interrupted publication MUST be detectable and recoverable. Cooperating readers refuse unfinished journals and check for concurrent changes across the read. Cooperating writers serialize recovery and publication. Readers outside the protocol can still see intermediate files.

Validate journal paths against policy and verify every backup, staged and live digest before restoring the old set or finishing a fully staged plan. Restore prior absence as well as prior bytes. An unexplained edit, missing recovery material or ambiguous state stops automatic recovery and preserves evidence for review. Make each recovery step restartable. Remove the journal last, after the selected set is durable and verified.

Amend [cleanup](../../scripts/clean.mjs) to preserve ownership state and refuse active publication or recovery before rollout. Exercise interruption at every replacement, durability and journal boundary, including during recovery, under the [seeded fault rule](../testing-standard.md#15-durability-and-recovery-promises-are-tested-by-seeded-fault-injection).

## 5. WG05 Verification

Both verification tiers MUST leave the inspected checkout unchanged. Keep the distinction in [RFC 0001 §8.4](0001-wesley-cli.md#84-bootstrap-stale-generation-and-pilot).

**Tier 1** checks inventory, sources and manifest consistency offline without invoking a generator. A coordinated edit to an output and its recorded digest can pass this check.

**Tier 2** MUST detect that coordinated edit. Pin the entire toolchain, regenerate twice offline from trusted inputs in separate clean roots and compare both complete output sets and canonical manifests with each other and with the checkout. Fail this gate if the generator is unavailable or its version differs from the pin.

The illustrative new modes `verify` and `generate --dry-run` inspect the same plan as publication. Route receipts, local ignore files, locks, caches and staging outside the inspected tree before [receipt reservation](../../crates/wesley-bin/src/parley/storage.rs). Verify the tree including ignored bookkeeping before and after each run. Register modes and effects in the [command catalog](../../crates/wesley-bin/src/parley/catalog.rs). Existing [target verification](../../crates/wesley-bin/src/target.rs) checks a descriptor.

Amend the RC-3 exit proposal to preserve [Parley startup and output failures](../../crates/wesley-bin/src/parley/mod.rs). Reserve 3 for failure to start and 4 for output failure. A completed report distinguishes clean verification or successful generation (0) from drift or ownership conflict (2). A dry run reports pending changes as drift. A started but incomplete evaluation takes precedence over drift and returns 2 with a distinct typed error. Require a complete result and terminal event before interpreting a machine status. Review these proposed mappings before freezing fixtures.

## 6. WG06 Overrides

Explicit overrides MUST identify every affected path and observed digest. A reviewed `--force` may replace only a listed, modified, tracked destination with a planned replacement. Bind review to the prior manifest, proposed plan and observed bytes. Recheck the binding under the writer lock and retain a receipt. Refuse drift since review, unowned paths, escapes, invalid inputs and deletion. Keep adoption, restoration, reconciliation and pruning explicit and separate.

Bootstrap in a disposable tree and review collisions before adoption. Retain prior outputs and manifest together for rollback. Demonstrate consumption of published artifacts without Wesley or source regeneration. Apply the verifier independently to the actual downstream build inputs before claiming integration.

### Colophon

OpenAI Codex drafted this proposal on 2026-12-20 from RC-3 and Wesley at `daefc38d061dc3e4852f945c265edf44e221a26b`. Editorial checks cover line wrapping with `wide-md --check` and local links rendered with Bun. Human review and implementation evidence are pending.
