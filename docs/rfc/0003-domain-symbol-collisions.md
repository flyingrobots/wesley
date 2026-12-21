---
title: Domain symbol collisions
subtitle: Advisory diagnostics for Rust consumers
summary: Defines how to measure the usefulness and coverage of name matches against schema declarations.
type: decision
status: draft
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T15:41:00-08:00
related: [../README.md, rc3-plan.md, ../adr/ADR-0003-domain-symbol-collisions.md]
---

# RFC 0003 — Domain symbol collisions

**Proposed · RC-3 WS · 2026-12-20.** [Draft ADR 0003](../adr/ADR-0003-domain-symbol-collisions.md). Review [labels](#1-ws01-ground-truth), [coverage](#2-ws02-coverage), [exceptions](#3-ws03-reviewed-exceptions) and [adoption](#4-ws04-adoption).

## Executive summary

Measure whether exact names help a reviewer find duplicate models in Rust. A local `Plan` might wrap the generated type for display. A copied `Plan` renamed `Blueprint` escapes an exact match. The proposed opt-in scanner can flag the wrapper and miss the copy. Its report cannot establish uniqueness.

Keep this experiment independent of ordinary generation and Taskalisk release checks. The [delivery plan](rc3-plan.md) sets minimum evidence for each proposed requirement.

## 1. WS01 Ground truth

The corpus MUST distinguish syntactic collisions from domain duplication. Before tuning, freeze a reviewed Rust corpus and reserve a separate repository for independent evaluation. Record the revision, files, declaration identities, intended roles, exact-name labels and duplication labels with rationale and reviewer disagreements. Keep unresolved labels visible. Include wrappers, true and renamed copies, comments, strings, generated files, aliases and parser failures.

Collect object, input object, enum and interface names and source spans from Wesley’s GraphQL compiler. Capture coordinates in its [Apollo adapter](../architecture.md#wesley-core) and retain a separate location map tied to the exact input bytes. [L1 type definitions](../../crates/wesley-ir/src/ir.rs) carry names without declaration spans. Adding locations to the registry hash would make a line move change schema identity. Leave the wire and hash unchanged.

## 2. WS02 Coverage

Every inspected or skipped candidate MUST receive a disposition. Freeze the root, revision, language selection, ignore rules and candidate inventory. Account for ignored paths and excluded subtrees without traversing outside the root. Exclude generated files only when [trusted regeneration](0002-generation-integrity.md#5-wg05-verification) verifies ownership and observed bytes. Missing, inconsistent or unverifiable ownership means unknown. Scan those candidates conservatively and report why exclusion was unavailable.

Parse top-level Rust structs, enums and type aliases, including public and generic declarations. Match exact case-sensitive names. Exclude strings and comments. Report nested scopes, macros and unresolved expansions as limits. A deterministic textual fallback may suggest leads only. Record the failed parser outcome even if fallback returns a match.

| Report v1 axis | Required evidence                                                                                                                      |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Candidate      | Relative path, language, parser identity and version, ownership status, ignore or exclusion reason and input identity                  |
| Coverage       | Parsed, fallback, unsupported, failed or excluded, with limitations and parser diagnostics                                             |
| Finding        | Symbol, declaration kind, local span, canonical declaration location, disposition and exception reference when applicable              |
| Accounting     | Total candidates per language, counts by coverage class, analyzed declarations, skipped files and findings with their own denominators |

_Table 2.1. A file with no finding still contributes a coverage observation._

Use half-open UTF-8 byte offsets in the exact source identified by the report. Sort by unsigned UTF-8 path, numeric span, symbol and canonical location. Keep a file record even when no declaration span is available. Report incomplete syntax coverage explicitly. Unknown ownership can support development of the inventory, but closing WS02 requires a demonstrated verified exclusion.

## 3. WS03 Reviewed exceptions

Suppression MUST be scoped to reviewed declarations. Each `[[allow]]` entry in `.wesley-allowlist.toml` names `path`, `symbol`, `reason` and `approval_ref`. Resolve the reference outside the candidate against trusted review state. Verify reviewer authority and currency and bind the approval to the path, symbol, declaration digest and reason.

Retain suppressed findings with their references. A changed declaration, ambiguous match, invented reviewer or unavailable review leaves the finding visible. Report expired, invalid and unused entries separately. Present measured error counts both before and after suppression.

## 4. WS04 Adoption

The experiment MUST disclose measured errors and remain advisory. Compare the frozen labels with the report for each language. Give raw counts of true positives, false positives, missed labeled duplicates, unanalyzed files, uncertain labels and disagreements. Report precision and recall with explicit denominators, marking a zero denominator undefined. Show which misses were renamed and which cases lacked parser coverage. Preserve tool and corpus identities for an independent rerun on the held-out repository after freezing the scanner.

The illustrative `verify --domain-symbol-collisions --warn-only` would allow findings and reported partial syntax coverage on an otherwise successful run (0). Preserve [verification outcomes](0002-generation-integrity.md#5-wg05-verification) including typed drift and incomplete execution, startup failure and output failure. An inability to finish the report differs from a recorded parser limitation. Disabling diagnostics leaves generation and ownership checks unchanged.

Review the measurements before extending coverage to TypeScript interfaces, aliases, enums and classes or JavaScript and Python classes. A strict mode returning 1 for findings and refusing incomplete required coverage would require a separate decision. No metric automatically enables enforcement.

### Colophon

OpenAI Codex drafted this proposal on 2026-12-20 from RC-3 and Wesley at `daefc38d061dc3e4852f945c265edf44e221a26b`. Editorial checks cover line wrapping with `wide-md --check` and local links rendered with Bun. Human review and implementation evidence are pending.
