---
title: Manage generation as a complete set
subtitle: Proposal for RFC 0002
summary: Defines how to compare recorded, observed and regenerated files before publication and how to recover an interruption.
type: decision
status: draft
visibility: public
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T15:40:00-08:00
related: [../rfc/0002-generation-integrity.md]
---

# ADR 0002 — Manage generation as a complete set

**Proposed · RC-3 WG · 2026-12-20.** [RFC 0002](../rfc/0002-generation-integrity.md) awaits ratification. Plan and verify all generated artifacts together. Compare the previous manifest, observed files and clean regeneration before any replacement. Publish the manifest last and retain enough durable state to recover an interruption.

## Rationale

A late conflict can expose an earlier local edit to loss. A post-generation Git diff misses the lost bytes and untracked destinations. A file-hash ledger alone can agree with modified outputs after both have been edited. Clean regeneration from independently pinned inputs provides the missing comparison.

Adopt a separate versioned ownership manifest as allowed by [RFC 0001 §8.2](../rfc/0001-wesley-cli.md#82-reproducibility-and-manifests). Preserve native provenance, CLI Canon and existing exit semantics. Route read-only receipts outside the subject tree and protect recovery state from cleanup. Staging and backups consume space. The guarantee depends on cooperating writers. Matching bytes establish consistency under the tested recipe and leave authorship to independent review.

## Adoption and ratification

Bootstrap from clean regeneration in a disposable tree. Review each collision before adopting existing outputs. Demonstrate interruption and recovery, retain prior artifacts with their matching manifest for rollback and show an external consumer using published files alone. Preserve the independent release gates in [ADR 0001](ADR-0001-adopt-wesley-cli-canon.md).

Ratification would adopt the complete reviewed RFC 0002. Record the decision maker, date, disposition, reviewed revision and document digest, amendments and any superseded decision. Implementation acceptance separately requires the [delivery evidence](../rfc/rc3-plan.md) for WG01 through WG06. This draft grants no operational or release authority.
