---
title: Pilot a bounded TOML profile
subtitle: Proposal for RFC 0004
summary: Defines how to derive a closed JSON Schema and a commented TOML starter from a Wesley schema.
type: decision
status: draft
visibility: public
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T15:40:00-08:00
related: [../rfc/0004-toml-contracts.md]
---

# ADR 0004 — Pilot a bounded TOML profile

**Proposed · RC-3 WT · 2026-12-20.** [RFC 0004](../rfc/0004-toml-contracts.md) awaits ratification. Compile a bounded semantic profile through Wesley to a deterministic JSON Schema and commented TOML starter. Publish the decoding rules, semantic checks and language-neutral fixtures with the bundle.

## Rationale

Editors, CI and the native reader may disagree about the same manifest. Generating a parser for every target would multiply those interpretations. One validator could mask disagreements with the real consumer. Compare two independent decoders on the original text and exercise the real consumer.

The profile rejects ambiguous mappings and unsupported shapes before emission. Consumers need both a TOML decoder and the semantic checks beyond JSON Schema. Defer bindings, package publication and command naming until needed. Track both artifacts under [generation verification](../rfc/0002-generation-integrity.md#5-wg05-verification).

## Adoption and ratification

Pilot the bundle against a frozen vendor corpus. Keep the preceding validator until parity is demonstrated and revert emitter and bundle together on disagreement. Structural validity confers no vendor approval. Taskalisk release prerequisites stay unchanged.

Ratification would adopt the complete reviewed RFC 0004. Record the decision maker, date, disposition, reviewed revision and document digest, amendments and any superseded decision. Implementation acceptance separately requires the [delivery evidence](../rfc/rc3-plan.md) for WT01 through WT04. This draft grants no operational or release authority.
