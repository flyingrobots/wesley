---
title: TOML contracts
subtitle: A bounded value profile for schemas and starter files
summary: Defines how to derive a closed JSON Schema and a commented TOML starter from a Wesley schema.
type: decision
status: draft
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T15:41:00-08:00
related: [../README.md, rc3-plan.md, ../adr/ADR-0004-toml-contracts.md]
---

# RFC 0004 — TOML contracts

**Proposed · RC-3 WT · 2026-12-20.** [Draft ADR 0004](../adr/ADR-0004-toml-contracts.md). Review [lowering](#1-wt01-lowering), [bundle generation](#2-wt02-bundle), [decoding](#3-wt03-decoding) and [the pilot](#4-wt04-vendor-pilot).

## Executive summary

Use Wesley to compile a bounded GraphQL schema into a closed JSON Schema and a commented TOML starter. Publish decoding rules and language-neutral fixtures so an editor, a continuous integration (CI) validator and a native reader can agree on the same text. Keep the experiment off Taskalisk’s release path. The [plan](rc3-plan.md) identifies the evidence each proposed requirement needs.

## 1. WT01 Lowering

Compilation MUST reject ambiguous or unsupported mappings before writing. Apply a versioned [semantic profile](../architecture.md#semantic-profiles) above structural lowering. Keep the emitter independent of SDL parsing. Wesley alone compiles first-party GraphQL schema definition language (SDL). Amend RC-3 to leave package naming and command spelling open. The native [emit command](../../crates/wesley-bin/src/emit.rs) has no TOML target. A new publishable crate would require a dependency boundary, registry ownership, exact sibling pins and a [release plan](../../RELEASE.md).

Select one object or input object root by exact name. Reject missing or ambiguous roots, recursive references, argument-bearing fields, unsupported defaults and unsupported shapes with a schema coordinate and source location. Bound graph traversal and expansion before allocation. Require exact directive definitions or equivalent explicit profile validation. The [kernel](../architecture.md#wesley-core) can carry undeclared reserved directives without validating their arguments.

Apply `@wes_toml(key: "...")` only to fields and `@wes_toml(value: "...")` only to enum members. Require one nonempty string argument of the correct name. Refuse unknown arguments, repeated applications and incompatible definitions. Preserve literal kinds through validation. Split field names before capitals following lowercase letters or digits and before the last capital of an acronym followed by lowercase. Retain existing underscores, join new tokens with underscores and lowercase ASCII letters. Uppercase the same tokens for default enum strings.

Apply explicit overrides verbatim before checking uniqueness within each table or enum. Require keys to match `^[A-Za-z0-9_-]+$`. Enum values are quoted strings. Illustratively, `treeDigest` becomes `tree_digest`, `HTTPServer` becomes `http_server` and `APACHE_2 @wes_toml(value: "Apache-2.0")` yields `"Apache-2.0"`. Report both declarations on collision.

| Shape                                                      | TOML profile v1                                               |
| ---------------------------------------------------------- | ------------------------------------------------------------- |
| Non-null field                                             | Key required                                                  |
| Nullable field                                             | Omit when absent                                              |
| Int                                                        | Native integer in the signed 32-bit range                     |
| String, ID, enum                                           | String with exact wire spelling for enums                     |
| Boolean                                                    | Native boolean                                                |
| Object or input object                                     | Closed table at every depth                                   |
| List of non-null elements                                  | Homogeneous array, using arrays of tables for object elements |
| Empty list                                                 | Explicit empty array                                          |
| Nullable elements, nested lists, Float, union or interface | Refuse at compilation                                         |

_Table 1.1. Requiredness governs key presence. Each present value must satisfy its own wire type._

Require `IsoDate` as a quoted Gregorian date in `YYYY-MM-DD` form with a real calendar day and year 0001 through 9999. Require `Sha256` as exactly 64 lowercase hexadecimal characters. Require `RelativePosixPath` as a nonempty slash-separated string without empty, dot or parent components, leading slash, backslash, colon or control characters. The consumer checks actual filesystem containment. Other custom scalars require versioned mappings.

## 2. WT02 Bundle

Outputs MUST be deterministic and tracked. For the illustrative root `VendorManifest`, record `VendorManifest.toml.schema.json` and `VendorManifest.template.toml` under [WG05](0002-generation-integrity.md#5-wg05-verification). Emit JSON Schema draft 2020-12 with recursive closure, required key arrays, bounds, enum values and array item rules. Publish the semantic checks that remain after structural validation.

Group scalar values and ordinary arrays before child tables and then arrays of tables. Sort each group by wire name. Keep nested sections with their owning table. Escape strings and prefix every description line as a comment. Use UTF-8, LF and exactly one trailing newline. Choose deterministic sample values and mark placeholders in comments. Require a valid starter under the profile and compare both files from two clean generations. A sample value establishes no approval.

## 3. WT03 Decoding

Independent consumers MUST agree on the documented profile. Run two independent TOML decoders against identical text. Reject malformed TOML and duplicate keys before conversion. Preserve token kinds through profile checks so a native date, an integral float or a boolean cannot masquerade as a string or integer. Reject native dates and times throughout the tree. A JavaScript object alone loses evidence of original tokens and duplicate keys.

Compare normalized values on success and distinguish syntax, structural and semantic failures on rejection. Check calendar validity independently of structural patterns. Explicitly associate the generated schema with the target file in the selected editor and CI validator. Demonstrate association using a nested unknown key and document which semantic checks each environment runs. Preserve disagreements and unsupported checks in the report. Defer native bindings until a real consumer needs them.

## 4. WT04 Vendor pilot

The pilot MUST distinguish valid structure from external approval. Freeze a vendor corpus and exercise the actual consumer with both the preceding validator and the generated bundle, including the semantic pass. Demonstrate acceptance of a complete synthetic entry for validation and refusal of eligibility for a structurally correct entry lacking current independent review. Keep path containment, tree identity, license policy and approval with the consumer.

Retain the preceding validator until parity is established. Revert emitter and generated bundle together on disagreement. The pilot introduces no Taskalisk release requirement and authorizes no vendor change.

### Colophon

OpenAI Codex drafted this proposal on 2026-12-20 from RC-3 and Wesley at `daefc38d061dc3e4852f945c265edf44e221a26b`. Editorial checks cover line wrapping with `wide-md --check` and local links rendered with Bun. Human review and implementation evidence are pending.
