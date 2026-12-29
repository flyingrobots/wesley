---
title: KEN M02 Structural Transport Fixture
summary: Pins lossless Wesley IR transport of the KEN RFC 11 J02 Customer and Order annotation fixture.
type: reference
created: 2026-12-29T23:05:00Z
visibility: public
related:
  - flyingrobots/wesley#1244
  - flyingrobots/ken#78
  - flyingrobots/ken#82
---

# KEN M02 Structural Transport Fixture

This directory pins the cross-repository structural transport fixture for KEN RFC 11 J02 (`flyingrobots/wesley#1244`), demonstrating that Wesley carries KEN type and field annotations without losing buyer nullability, role applications, or directed key tuple order.

## Files and Ownership

Wesley owns structural lowering and wire transport; KEN owns annotation normalization into `ken.evidence-catalog/v1` (`flyingrobots/ken#82`) and disclosure policy loading (`flyingrobots/ken#106`).

| File                                                               | Role                                                                       | Producer / Consumer                       |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------- | ----------------------------------------- |
| [customer_order.graphql](customer_order.graphql)                   | RFC 11 J02 `Customer` and `Order` SDL with directive and enum declarations | Lowered by `wesley-core`                  |
| [customer_order.ir.json](customer_order.ir.json)                   | Normalized `WesleyIR` wire version `1.2.0` export (class-5 golden)         | Verified by `wesley-ir` and `wesley-core` |
| [customer_order.semantic-ir.json](customer_order.semantic-ir.json) | Normalized `SemanticIrV1` export for test profile `ken.m02.transport/v1`   | Verified by `wesley-ir` and `wesley-core` |

_Table 1. Fixture artifacts in this directory and the crate boundaries that verify them._

The fixture runs independently of KEN with no sibling checkout requirement, and carries no new external dependencies.

## Compatibility and Verification

The committed exports target `wesley-ir` `0.4.0` and `wesley-core` `0.4.0` on IR wire version `1.2.0` with registry hash `fa1cdc3ec20baeaf67464084b17082163af1f4e1a38729976a5966f594614f71`.

```bash
cargo test --locked -p wesley-ir --test ken_m02_fixture
cargo test --locked -p wesley-core --test ken_m02_contract
cargo test --locked -p wesley-core --no-default-features --test ken_m02_contract
```

_Listing 1. Standalone IR wire check and full consumer-profile contract commands._

Any Wesley upgrade that changes [customer_order.ir.json](customer_order.ir.json) or [customer_order.semantic-ir.json](customer_order.semantic-ir.json) is a transport contract diff and must be reviewed before consumer promotion rather than re-baselined in bulk.
