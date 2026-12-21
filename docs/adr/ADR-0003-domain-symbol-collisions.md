---
title: Keep domain symbol diagnostics advisory
subtitle: Proposal for RFC 0003
summary: Defines how to measure the usefulness and coverage of name matches against schema declarations.
type: decision
status: draft
visibility: public
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T15:40:00-08:00
related: [../rfc/0003-domain-symbol-collisions.md]
---

# ADR 0003 — Keep domain symbol diagnostics advisory

**Proposed · RC-3 WS · 2026-12-20.** [RFC 0003](../rfc/0003-domain-symbol-collisions.md) awaits ratification. Measure exact-name collisions against schema declarations through an opt-in Rust scanner. Require explicit coverage and independently reviewed exceptions. Keep findings advisory.

## Rationale

A wrapper can share a model’s name. A copied model can have a different name. A textual fallback can identify leads but cannot establish parser coverage or ownership. Full semantic equivalence exceeds the scope of this experiment.

Keep source locations separate from structural hashes. Require [verified ownership](../rfc/0002-generation-integrity.md#5-wg05-verification) before excluding generated files. Report unknown ownership and scan conservatively when proof is missing. Reviewers need labeled examples and an independent evaluation to understand both false positives and missed copies.

## Adoption and ratification

Start with Rust consumers. Disable the scanner independently of generation and integrity verification. Review measured errors and coverage gaps before adding languages. Enforcement requires a separate decision even after successful reproduction.

Ratification would adopt the complete reviewed RFC 0003. Record the decision maker, date, disposition, reviewed revision and document digest, amendments and any superseded decision. Implementation acceptance separately requires the [delivery evidence](../rfc/rc3-plan.md) for WS01 through WS04. This draft grants no operational or release authority.
