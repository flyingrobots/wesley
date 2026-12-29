//! Standalone `wesley-ir` wire-contract checks for the KEN M02 fixture
//! (`flyingrobots/wesley#1244`, KEN RFC 11 J02).
//!
//! Oracle: specified (RFC 11 J02) and change-detection (class 5 golden fixture).
//! `wesley-ir` must decode the committed Customer/Order IR and semantic-IR
//! exports without `wesley-core` and preserve buyer nullability, role
//! applications, and directed key order across JSON round-trips.

use serde_json::{Value, json};
use wesley_ir::{
    IR_SCHEMA_VERSION, SemanticIrV1, SemanticProfileId, TypeDefinition, TypeKind, WesleyIR,
};

const GOLDEN_IR_JSON: &str = include_str!("fixtures/ken-m02/customer_order.ir.json");
const GOLDEN_SEMANTIC_IR_JSON: &str =
    include_str!("fixtures/ken-m02/customer_order.semantic-ir.json");

fn find_object_type<'a>(ir: &'a WesleyIR, name: &str) -> &'a TypeDefinition {
    ir.types
        .iter()
        .find(|ty| ty.name == name && ty.kind == TypeKind::Object)
        .unwrap_or_else(|| panic!("expected object type '{name}' in IR"))
}

fn find_field<'a>(ty: &'a TypeDefinition, name: &str) -> &'a wesley_ir::Field {
    ty.fields
        .iter()
        .find(|field| field.name == name)
        .unwrap_or_else(|| panic!("expected field '{}.{name}' in IR", ty.name))
}

#[test]
#[ignore = "RED bisect-safe checkpoint: awaiting M02 normalized fixture export"]
fn standalone_ir_fixture_decodes_and_preserves_customer_order_coordinates() {
    let ir: WesleyIR =
        serde_json::from_str(GOLDEN_IR_JSON).expect("committed M02 IR fixture decodes");
    assert_eq!(ir.version, IR_SCHEMA_VERSION);
    assert_eq!(ir.ensure_supported_version(), Ok(()));

    let customer = find_object_type(&ir, "Customer");
    assert_eq!(
        customer.directives.get("kenUnit"),
        Some(&json!({ "domain": "storeA.customer/v1", "key": ["id"] }))
    );
    let customer_id = find_field(customer, "id");
    assert!(!customer_id.r#type.nullable);
    assert_eq!(
        customer_id.directives.get("kenField"),
        Some(&json!({ "domain": "storeA.customer/v1", "roles": ["PSEUDONYMOUS"] }))
    );
    let customer_region = find_field(customer, "region");
    assert!(!customer_region.r#type.nullable);
    assert_eq!(
        customer_region.directives.get("kenField"),
        Some(&json!({ "roles": ["QUASI"] }))
    );

    let order = find_object_type(&ir, "Order");
    assert_eq!(
        order.directives.get("kenUnit"),
        Some(&json!({ "domain": "storeA.customer/v1", "key": ["buyer"] }))
    );
    assert_eq!(
        order.directives.get("kenLink"),
        Some(&json!({
            "name": "purchase",
            "key": ["buyer"],
            "to": "Customer",
            "target": ["id"],
            "cardinality": "MANY_TO_ONE",
            "alignment": "SAME_CUT",
            "roles": ["SENSITIVE"]
        }))
    );

    let order_buyer = find_field(order, "buyer");
    assert!(
        order_buyer.r#type.nullable,
        "Order.buyer must remain nullable in WesleyIR"
    );
    assert_eq!(
        order_buyer.directives.get("kenField"),
        Some(&json!({ "domain": "storeA.customer/v1", "roles": ["PSEUDONYMOUS"] }))
    );

    let order_id = find_field(order, "id");
    assert!(!order_id.r#type.nullable);
    let order_cents = find_field(order, "cents");
    assert!(!order_cents.r#type.nullable);
    assert_eq!(
        order_cents.directives.get("kenField"),
        Some(&json!({ "roles": ["SENSITIVE"] }))
    );

    let round_tripped: WesleyIR =
        serde_json::from_str(&serde_json::to_string(&ir).expect("WesleyIR serializes"))
            .expect("WesleyIR round-trips");
    assert_eq!(round_tripped, ir);
}

#[test]
#[ignore = "RED bisect-safe checkpoint: awaiting M02 normalized fixture export"]
fn standalone_semantic_ir_fixture_decodes_with_expected_profile_identity() {
    let envelope: SemanticIrV1<Value> = serde_json::from_str(GOLDEN_SEMANTIC_IR_JSON)
        .expect("committed M02 semantic IR fixture decodes");
    let expected_profile = SemanticProfileId::try_from("ken.m02.transport/v1".to_owned())
        .expect("valid profile identity");
    let model = envelope
        .model_for(&expected_profile)
        .expect("envelope carries the expected profile identity");

    let expected_ir: WesleyIR =
        serde_json::from_str(GOLDEN_IR_JSON).expect("committed M02 IR fixture decodes");
    assert_eq!(envelope.shape_ir(), &expected_ir);
    assert_eq!(
        model.pointer("/relations/Order/fields/buyer/nullable"),
        Some(&json!(true))
    );
    assert_eq!(model.pointer("/links/0/key"), Some(&json!(["buyer"])));
    assert_eq!(model.pointer("/links/0/target"), Some(&json!(["id"])));
}

#[test]
#[ignore = "RED bisect-safe checkpoint: awaiting M02 normalized fixture export"]
fn standalone_ir_wire_round_trip_preserves_swapped_tuple_order_and_missing_roles() {
    let mut base: WesleyIR =
        serde_json::from_str(GOLDEN_IR_JSON).expect("committed M02 IR fixture decodes");
    let order = base
        .types
        .iter_mut()
        .find(|ty| ty.name == "Order")
        .expect("Order object present");

    order.directives.insert(
        "kenLink".to_owned(),
        json!({
            "name": "purchase",
            "key": ["tenant_id", "buyer"],
            "to": "Customer",
            "target": ["tenant_id", "id"],
            "cardinality": "MANY_TO_ONE",
            "alignment": "SAME_CUT",
            "roles": ["SENSITIVE"]
        }),
    );

    let mut swapped = base.clone();
    let swapped_order = swapped
        .types
        .iter_mut()
        .find(|ty| ty.name == "Order")
        .expect("Order object present");
    swapped_order.directives.insert(
        "kenLink".to_owned(),
        json!({
            "name": "purchase",
            "key": ["buyer", "tenant_id"],
            "to": "Customer",
            "target": ["id", "tenant_id"],
            "cardinality": "MANY_TO_ONE",
            "alignment": "SAME_CUT",
            "roles": ["SENSITIVE"]
        }),
    );

    let decoded_base: WesleyIR =
        serde_json::from_str(&serde_json::to_string(&base).expect("base serializes"))
            .expect("base decodes");
    let decoded_swapped: WesleyIR =
        serde_json::from_str(&serde_json::to_string(&swapped).expect("swapped serializes"))
            .expect("swapped decodes");

    assert_ne!(decoded_base, decoded_swapped);
    assert_eq!(
        find_object_type(&decoded_base, "Order")
            .directives
            .get("kenLink")
            .and_then(|value| value.get("key")),
        Some(&json!(["tenant_id", "buyer"]))
    );
    assert_eq!(
        find_object_type(&decoded_swapped, "Order")
            .directives
            .get("kenLink")
            .and_then(|value| value.get("key")),
        Some(&json!(["buyer", "tenant_id"]))
    );

    let mut unclassified = base;
    let unclassified_order = unclassified
        .types
        .iter_mut()
        .find(|ty| ty.name == "Order")
        .expect("Order object present");
    let buyer = unclassified_order
        .fields
        .iter_mut()
        .find(|field| field.name == "buyer")
        .expect("Order.buyer present");
    buyer.directives.clear();

    let decoded_unclassified: WesleyIR = serde_json::from_str(
        &serde_json::to_string(&unclassified).expect("unclassified serializes"),
    )
    .expect("unclassified decodes");
    assert!(
        find_field(find_object_type(&decoded_unclassified, "Order"), "buyer")
            .directives
            .is_empty(),
        "missing directives stay absent across WesleyIR round-trip"
    );
}
