//! Consumer-profile and structural-transport contract for KEN M02
//! (`flyingrobots/wesley#1244`, KEN RFC 11 J02).
//!
//! Oracle: specified (RFC 11 J02 / ADR 0002), relational (directive-order
//! invariance and key-tuple order sensitivity), and change-detection (class 5
//! committed IR / semantic-IR exports under `crates/wesley-ir/tests/fixtures/ken-m02/`).

#[path = "ken_m02_contract/profile.rs"]
mod profile;

mod ken_m02_contract {
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    use proptest::num::usize::BinarySearch;
    use proptest::test_runner::{Config, RngSeed, TestCaseResult, TestRunner};
    use serde_json::json;
    use wesley_core::{
        Field, SemanticLoweringError, SemanticProfile, TypeDefinition, TypeKind, WesleyError,
        WesleyIR, compute_registry_hash, lower_schema_sdl, lower_schema_sdl_with_profile,
        normalize_schema_sdl, to_canonical_json,
    };
    use wesley_ir::SemanticIrV1;

    use crate::profile::{
        KEN_VOCABULARY_HEADER, KenM02TransportProfile, KenTransportError, KenTransportSnapshot,
        envelope_validator, ir_producer_validator,
    };

    const GOLDEN_SDL: &str =
        include_str!("../../wesley-ir/tests/fixtures/ken-m02/customer_order.graphql");
    const GOLDEN_IR_JSON: &str =
        include_str!("../../wesley-ir/tests/fixtures/ken-m02/customer_order.ir.json");
    const GOLDEN_SEMANTIC_IR_JSON: &str =
        include_str!("../../wesley-ir/tests/fixtures/ken-m02/customer_order.semantic-ir.json");
    const EXPECTED_REGISTRY_HASH: &str =
        "fa1cdc3ec20baeaf67464084b17082163af1f4e1a38729976a5966f594614f71";

    fn find_object<'a>(ir: &'a WesleyIR, name: &str) -> &'a TypeDefinition {
        ir.types
            .iter()
            .find(|ty| ty.name == name && ty.kind == TypeKind::Object)
            .unwrap_or_else(|| panic!("expected object type '{name}'"))
    }

    fn find_field<'a>(ty: &'a TypeDefinition, name: &str) -> &'a Field {
        ty.fields
            .iter()
            .find(|field| field.name == name)
            .unwrap_or_else(|| panic!("expected field '{}.{name}'", ty.name))
    }

    fn composite_sdl(order_key: &[&str], customer_target: &[&str]) -> String {
        let format_tuple = |cols: &[&str]| {
            cols.iter()
                .map(|col| format!("\"{col}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let order_key_list = format_tuple(order_key);
        let target_key_list = format_tuple(customer_target);
        format!(
            r#"{KEN_VOCABULARY_HEADER}
type Customer @kenUnit(domain: "multi.customer/v1", key: [{target_key_list}]) {{
  tenant_id: ID! @kenField(domain: "multi.tenant/v1", roles: [QUASI])
  region_code: String! @kenField(domain: "multi.region/v1", roles: [QUASI])
  id: ID! @kenField(domain: "multi.customer/v1", roles: [PSEUDONYMOUS])
}}

type Order
  @kenUnit(domain: "multi.customer/v1", key: [{order_key_list}])
  @kenLink(
    name: "purchase"
    key: [{order_key_list}]
    to: "Customer"
    target: [{target_key_list}]
    cardinality: MANY_TO_ONE
    alignment: SAME_CUT
    roles: [SENSITIVE]
  ) {{
  tenant_id: ID! @kenField(domain: "multi.tenant/v1", roles: [QUASI])
  region_code: String! @kenField(domain: "multi.region/v1", roles: [QUASI])
  id: ID! @kenField(domain: "multi.order/v1", roles: [PSEUDONYMOUS])
  buyer: ID @kenField(domain: "multi.customer/v1", roles: [PSEUDONYMOUS])
  cents: Int! @kenField(roles: [SENSITIVE])
}}
"#
        )
    }

    fn check_seeds(case_count: usize, property: impl Fn(usize) -> TestCaseResult) {
        let mut runner = TestRunner::new(Config {
            failure_persistence: None,
            max_shrink_iters: 128,
            max_shrink_time: 0,
            rng_seed: RngSeed::Fixed(0),
            ..Config::default()
        });
        for seed in (0..case_count).rev() {
            runner
                .run_one(BinarySearch::new(seed), &property)
                .unwrap_or_else(|error| panic!("initial case seed {seed}; {error}"));
        }
        eprintln!("checked {case_count} generated case seeds (0..{case_count})");
    }

    #[derive(Clone, Copy)]
    enum DirectiveOrder {
        UnitFirst,
        LinkFirst,
    }

    #[derive(Clone, Copy)]
    enum ArgumentOrder {
        Declared,
        Reversed,
    }

    fn tuple_columns(width: usize) -> Vec<&'static str> {
        const COLS: [&str; 4] = ["c0", "c1", "c2", "c3"];
        COLS.iter().take(width).copied().collect()
    }

    fn generated_tuple_sdl(
        order_key: &[&str],
        target_key: &[&str],
        directive_order: DirectiveOrder,
        argument_order: ArgumentOrder,
    ) -> String {
        let render_list = |cols: &[&str]| {
            cols.iter()
                .map(|col| format!("\"{col}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let order_list = render_list(order_key);
        let target_list = render_list(target_key);
        let unit_dir = match argument_order {
            ArgumentOrder::Reversed => {
                format!(r#"@kenUnit(key: [{order_list}], domain: "gen.customer/v1")"#)
            }
            ArgumentOrder::Declared => {
                format!(r#"@kenUnit(domain: "gen.customer/v1", key: [{order_list}])"#)
            }
        };
        let link_dir = match argument_order {
            ArgumentOrder::Reversed => format!(
                r#"@kenLink(roles: [SENSITIVE], alignment: SAME_CUT, cardinality: MANY_TO_ONE, target: [{target_list}], to: "Customer", key: [{order_list}], name: "purchase")"#
            ),
            ArgumentOrder::Declared => format!(
                r#"@kenLink(name: "purchase", key: [{order_list}], to: "Customer", target: [{target_list}], cardinality: MANY_TO_ONE, alignment: SAME_CUT, roles: [SENSITIVE])"#
            ),
        };
        let order_directives = match directive_order {
            DirectiveOrder::LinkFirst => format!("{link_dir} {unit_dir}"),
            DirectiveOrder::UnitFirst => format!("{unit_dir} {link_dir}"),
        };
        format!(
            r#"{KEN_VOCABULARY_HEADER}
type Customer @kenUnit(domain: "gen.customer/v1", key: [{target_list}]) {{
  c0: ID! @kenField(domain: "gen.c0/v1", roles: [PSEUDONYMOUS])
  c1: ID! @kenField(domain: "gen.c1/v1", roles: [QUASI])
  c2: ID! @kenField(domain: "gen.c2/v1", roles: [QUASI])
  c3: ID! @kenField(domain: "gen.c3/v1", roles: [PSEUDONYMOUS])
}}

type Order {order_directives} {{
  id: ID! @kenField(domain: "gen.order/v1", roles: [PSEUDONYMOUS])
  c0: ID @kenField(domain: "gen.c0/v1", roles: [PSEUDONYMOUS])
  c1: ID @kenField(domain: "gen.c1/v1", roles: [QUASI])
  c2: ID @kenField(domain: "gen.c2/v1", roles: [QUASI])
  c3: ID @kenField(domain: "gen.c3/v1", roles: [PSEUDONYMOUS])
}}
"#
        )
    }

    mod golden {
        use super::*;

        #[test]
        fn captured_ir_preserves_customer_order_nullability_roles_and_directed_keys() {
            // Oracle: specified (RFC 11 J02) + class-5 golden IR export.
            let lowered = lower_schema_sdl(GOLDEN_SDL).expect("Customer/Order SDL lowers");
            let lowered_value = serde_json::to_value(&lowered).expect("lowered IR serializes");

            let validator = ir_producer_validator();
            let errors = validator
                .iter_errors(&lowered_value)
                .map(|err| format!("{}: {err}", err.instance_path()))
                .collect::<Vec<_>>();
            assert!(
                errors.is_empty(),
                "producer IR schema violations: {errors:?}"
            );

            let committed_ir: WesleyIR =
                serde_json::from_str(GOLDEN_IR_JSON).expect("committed IR fixture decodes");
            assert_eq!(
                to_canonical_json(&lowered).expect("lowered canonical JSON"),
                to_canonical_json(&committed_ir).expect("committed canonical JSON"),
                "lowered IR must match committed normalized fixture export"
            );
            assert_eq!(lowered, committed_ir);
            assert_eq!(
                compute_registry_hash(&lowered).expect("lowered hash"),
                EXPECTED_REGISTRY_HASH
            );

            let customer = find_object(&lowered, "Customer");
            assert_eq!(
                customer.directives.get("kenUnit"),
                Some(&json!({ "domain": "storeA.customer/v1", "key": ["id"] }))
            );
            assert!(!find_field(customer, "id").r#type.nullable);
            assert_eq!(
                find_field(customer, "id").directives.get("kenField"),
                Some(&json!({ "domain": "storeA.customer/v1", "roles": ["PSEUDONYMOUS"] }))
            );
            assert!(!find_field(customer, "region").r#type.nullable);
            assert_eq!(
                find_field(customer, "region").directives.get("kenField"),
                Some(&json!({ "roles": ["QUASI"] }))
            );

            let order = find_object(&lowered, "Order");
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
            assert!(!find_field(order, "id").r#type.nullable);
            assert!(
                find_field(order, "buyer").r#type.nullable,
                "Order.buyer must be nullable"
            );
            assert_eq!(
                find_field(order, "buyer").directives.get("kenField"),
                Some(&json!({ "domain": "storeA.customer/v1", "roles": ["PSEUDONYMOUS"] }))
            );
            assert!(!find_field(order, "cents").r#type.nullable);
            assert_eq!(
                find_field(order, "cents").directives.get("kenField"),
                Some(&json!({ "roles": ["SENSITIVE"] }))
            );

            let normalized_sdl =
                normalize_schema_sdl(GOLDEN_SDL).expect("Customer/Order SDL normalizes");
            assert_eq!(
                normalize_schema_sdl(&normalized_sdl).expect("normalization is idempotent"),
                normalized_sdl
            );
            let reparsed =
                lower_schema_sdl(&normalized_sdl).expect("normalized SDL lowers cleanly");
            let reparsed_order = find_object(&reparsed, "Order");
            assert!(find_field(reparsed_order, "buyer").r#type.nullable);
            assert_eq!(
                reparsed_order.directives.get("kenLink"),
                order.directives.get("kenLink")
            );
            let profile = KenM02TransportProfile::new();
            let direct_env =
                lower_schema_sdl_with_profile(GOLDEN_SDL, &profile).expect("direct profile lowers");
            let norm_env = lower_schema_sdl_with_profile(&normalized_sdl, &profile)
                .expect("normalized profile lowers");
            assert_eq!(
                norm_env.model_for(profile.identity()).expect("norm model"),
                direct_env
                    .model_for(profile.identity())
                    .expect("direct model"),
                "consumer transport model must be invariant under SDL normalization"
            );
        }

        #[test]
        fn consumer_profile_lowers_fixture_and_matches_normalized_export() {
            // Oracle: specified (RFC 11 J02 SemanticProfile boundary) + class-5 semantic export.
            let profile = KenM02TransportProfile::new();
            let envelope = lower_schema_sdl_with_profile(GOLDEN_SDL, &profile)
                .expect("consumer profile lowers Customer/Order fixture");
            assert_eq!(profile.call_count(), 1, "profile runs exactly once");

            let envelope_value =
                serde_json::to_value(&envelope).expect("semantic envelope serializes");
            let validator = envelope_validator();
            let errors = validator
                .iter_errors(&envelope_value)
                .map(|err| format!("{}: {err}", err.instance_path()))
                .collect::<Vec<_>>();
            assert!(
                errors.is_empty(),
                "semantic envelope schema violations: {errors:?}"
            );

            let committed: SemanticIrV1<KenTransportSnapshot> =
                serde_json::from_str(GOLDEN_SEMANTIC_IR_JSON)
                    .expect("committed semantic IR fixture decodes");
            assert_eq!(envelope, committed);

            let plain = lower_schema_sdl(GOLDEN_SDL).expect("plain SDL lowers");
            assert_eq!(envelope.shape_ir(), &plain);
            assert_eq!(
                compute_registry_hash(envelope.shape_ir()).expect("wrapped hash"),
                compute_registry_hash(&plain).expect("plain hash")
            );

            let snapshot = envelope
                .model_for(profile.identity())
                .expect("profile identity matches");
            assert!(snapshot.relations["Order"].fields["buyer"].nullable);
            assert!(!snapshot.relations["Customer"].fields["id"].nullable);
            assert_eq!(snapshot.links.len(), 1);
            assert_eq!(snapshot.links[0].key, vec!["buyer".to_owned()]);
            assert_eq!(snapshot.links[0].target, vec!["id".to_owned()]);
        }
    }

    mod boundary {
        use super::*;

        #[test]
        fn swapping_second_tuple_component_changes_captured_key_order() {
            // Oracle: specified (flyingrobots/wesley#1244 boundary + RFC 11 J02).
            let profile = KenM02TransportProfile::new();

            let forward_two = composite_sdl(&["tenant_id", "buyer"], &["tenant_id", "id"]);
            let reversed_two = composite_sdl(&["buyer", "tenant_id"], &["id", "tenant_id"]);

            let env_fwd = lower_schema_sdl_with_profile(&forward_two, &profile)
                .expect("forward two-column composite key lowers");
            let env_rev = lower_schema_sdl_with_profile(&reversed_two, &profile)
                .expect("reversed two-column composite key lowers");

            let fwd_key = find_object(env_fwd.shape_ir(), "Order")
                .directives
                .get("kenLink")
                .and_then(|link| link.get("key"));
            let rev_key = find_object(env_rev.shape_ir(), "Order")
                .directives
                .get("kenLink")
                .and_then(|link| link.get("key"));
            assert_eq!(fwd_key, Some(&json!(["tenant_id", "buyer"])));
            assert_eq!(rev_key, Some(&json!(["buyer", "tenant_id"])));
            assert_ne!(fwd_key, rev_key);
            assert_ne!(
                compute_registry_hash(env_fwd.shape_ir()).expect("forward hash"),
                compute_registry_hash(env_rev.shape_ir()).expect("reversed hash")
            );

            for (label, sdl, expected_key, expected_target) in [
                (
                    "forward",
                    &forward_two,
                    json!(["tenant_id", "buyer"]),
                    json!(["tenant_id", "id"]),
                ),
                (
                    "reversed",
                    &reversed_two,
                    json!(["buyer", "tenant_id"]),
                    json!(["id", "tenant_id"]),
                ),
            ] {
                let normalized = normalize_schema_sdl(sdl)
                    .unwrap_or_else(|err| panic!("{label} SDL normalizes: {err}"));
                let reparsed = lower_schema_sdl(&normalized)
                    .unwrap_or_else(|err| panic!("normalized {label} SDL lowers: {err}"));
                let link = find_object(&reparsed, "Order")
                    .directives
                    .get("kenLink")
                    .expect("Order.@kenLink present after normalization");
                assert_eq!(
                    link.get("key"),
                    Some(&expected_key),
                    "normalize_schema_sdl must not sort {label} key tuple"
                );
                assert_eq!(
                    link.get("target"),
                    Some(&expected_target),
                    "normalize_schema_sdl must not sort {label} target tuple"
                );
            }

            let triple_a = composite_sdl(
                &["tenant_id", "region_code", "buyer"],
                &["tenant_id", "region_code", "id"],
            );
            let triple_b = composite_sdl(
                &["tenant_id", "buyer", "region_code"],
                &["tenant_id", "id", "region_code"],
            );
            let env_a =
                lower_schema_sdl_with_profile(&triple_a, &profile).expect("triple_a lowers");
            let env_b =
                lower_schema_sdl_with_profile(&triple_b, &profile).expect("triple_b lowers");

            let model_a = env_a.model_for(profile.identity()).expect("model_a");
            let model_b = env_b.model_for(profile.identity()).expect("model_b");
            assert_eq!(
                model_a.links[0].key,
                vec!["tenant_id", "region_code", "buyer"]
            );
            assert_eq!(
                model_b.links[0].key,
                vec!["tenant_id", "buyer", "region_code"]
            );
            assert_ne!(model_a.links[0].key, model_b.links[0].key);
            assert_ne!(
                to_canonical_json(env_a.shape_ir()).expect("triple_a canonical JSON"),
                to_canonical_json(env_b.shape_ir()).expect("triple_b canonical JSON")
            );
        }

        #[test]
        fn missing_roles_stay_unclassified_without_inferring_public() {
            // Oracle: specified (flyingrobots/wesley#1244 boundary + RFC 11 J02).
            let sdl = format!(
                r#"{KEN_VOCABULARY_HEADER}
type Customer @kenUnit(domain: "storeA.customer/v1", key: ["id"]) {{
  id: ID! @kenField(domain: "storeA.customer/v1", roles: [PSEUDONYMOUS])
  region: String!
}}

type Order
  @kenUnit(domain: "storeA.customer/v1", key: ["buyer"])
  @kenLink(
    name: "purchase"
    key: ["buyer"]
    to: "Customer"
    target: ["id"]
    cardinality: MANY_TO_ONE
    alignment: SAME_CUT
    roles: [SENSITIVE]
  ) {{
  id: ID! @kenField(domain: "storeA.order/v1", roles: [PSEUDONYMOUS])
  buyer: ID @kenField(domain: "storeA.customer/v1")
  cents: Int! @kenField(roles: [SENSITIVE])
}}
"#
            );

            let profile = KenM02TransportProfile::new();
            let envelope = lower_schema_sdl_with_profile(&sdl, &profile)
                .expect("schema with omitted roles lowers cleanly");

            let customer_region =
                find_field(find_object(envelope.shape_ir(), "Customer"), "region");
            assert!(
                !customer_region.directives.contains_key("kenField"),
                "omitted @kenField must not fabricate a directive"
            );
            let order_buyer = find_field(find_object(envelope.shape_ir(), "Order"), "buyer");
            assert_eq!(
                order_buyer.directives.get("kenField"),
                Some(&json!({ "domain": "storeA.customer/v1" })),
                "omitted roles argument must not fabricate a roles list"
            );

            let snapshot = envelope.model_for(profile.identity()).expect("model");
            assert_eq!(snapshot.relations["Customer"].fields["region"].roles, None);
            assert_eq!(snapshot.relations["Order"].fields["buyer"].roles, None);
            assert!(snapshot.relations["Order"].fields["buyer"].nullable);
            assert_eq!(
                snapshot.relations["Order"].fields["buyer"]
                    .domain
                    .as_deref(),
                Some("storeA.customer/v1")
            );
        }

        #[test]
        fn undeclared_annotation_is_refused_as_failing_contract() {
            // Oracle: specified (flyingrobots/wesley#1244 Approach: unsupported transport fails).
            let profile = KenM02TransportProfile::new();
            let sdl = GOLDEN_SDL.replace(
                "cents: Int! @kenField(roles: [SENSITIVE])",
                "cents: Int! @kenField(roles: [SENSITIVE]) @kenUnknown",
            );
            let err = lower_schema_sdl_with_profile(&sdl, &profile)
                .expect_err("undeclared annotation must fail structurally");
            assert!(
                matches!(
                    &err,
                    SemanticLoweringError::Shape(WesleyError::LoweringError { area, message })
                        if area == "directive"
                            && message.contains("@kenUnknown")
                            && message.contains("Order.cents")
                ),
                "expected structural directive refusal for @kenUnknown at Order.cents, got {err:?}"
            );
            assert_eq!(profile.call_count(), 0);
        }

        #[test]
        fn unsupported_declared_annotation_and_unresolved_key_references_fail_in_profile() {
            // Oracle: specified (RFC 11 J02 consumer profile owns vocabulary & reference checks).
            let profile = KenM02TransportProfile::new();

            let extra_directive_sdl = format!(
                "directive @kenExtra on FIELD_DEFINITION\n{}",
                GOLDEN_SDL.replace(
                    "cents: Int! @kenField(roles: [SENSITIVE])",
                    "cents: Int! @kenField(roles: [SENSITIVE]) @kenExtra",
                )
            );
            let err = lower_schema_sdl_with_profile(&extra_directive_sdl, &profile)
                .expect_err("unsupported declared directive must fail in profile");
            assert!(matches!(
                err,
                SemanticLoweringError::Profile {
                    source: KenTransportError::UnsupportedDirective { coordinate, directive },
                    ..
                } if coordinate == "Order.cents" && directive == "kenExtra"
            ));

            let bad_field_sdl = GOLDEN_SDL.replace(r#"key: ["buyer"]"#, r#"key: ["ghost"]"#);
            let err = lower_schema_sdl_with_profile(&bad_field_sdl, &profile)
                .expect_err("unresolved key field must fail in profile");
            assert!(matches!(
                err,
                SemanticLoweringError::Profile {
                    source: KenTransportError::UnknownFieldReference { relation, field, .. },
                    ..
                } if relation == "Order" && field == "ghost"
            ));

            let bad_target_sdl = GOLDEN_SDL.replace(r#"to: "Customer""#, r#"to: "Ghost""#);
            let err = lower_schema_sdl_with_profile(&bad_target_sdl, &profile)
                .expect_err("unresolved target relation must fail in profile");
            assert!(matches!(
                err,
                SemanticLoweringError::Profile {
                    source: KenTransportError::UnknownTargetType { target, .. },
                    ..
                } if target == "Ghost"
            ));

            let empty_key_sdl = GOLDEN_SDL.replace(r#"target: ["id"]"#, "target: []");
            let err = lower_schema_sdl_with_profile(&empty_key_sdl, &profile)
                .expect_err("empty target tuple must fail in profile");
            assert!(
                matches!(
                    &err,
                    SemanticLoweringError::Profile {
                        source: KenTransportError::MalformedDirective {
                            coordinate,
                            directive,
                            detail,
                        },
                        ..
                    } if coordinate == "Order.@kenLink"
                        && directive == "kenLink"
                        && detail == "list argument 'target' must be non-empty"
                ),
                "expected MalformedDirective for empty target at Order.@kenLink, got {err:?}"
            );
        }

        #[test]
        fn unsupported_directive_on_non_object_or_enum_value_fails_closed() {
            // Oracle: specified (RFC 11 J02 consumer profile fails closed on unknown annotations).
            let profile = KenM02TransportProfile::new();
            let cases = [
                (
                    "directive @kenExtra on ENUM\n".to_owned()
                        + &GOLDEN_SDL
                            .replace("enum KenEvidenceRole {", "enum KenEvidenceRole @kenExtra {"),
                    "KenEvidenceRole",
                ),
                (
                    "directive @kenExtra on ENUM_VALUE\n".to_owned()
                        + &GOLDEN_SDL.replace("  QUASI\n", "  QUASI @kenExtra\n"),
                    "KenEvidenceRole.QUASI",
                ),
                (
                    format!(
                        "{GOLDEN_SDL}\ndirective @kenExtra on SCALAR\nscalar Money @kenExtra\n"
                    ),
                    "Money",
                ),
                (
                    format!(
                        "{GOLDEN_SDL}\ndirective @kenExtra on INPUT_FIELD_DEFINITION\ninput Filter {{ code: String @kenExtra }}\n"
                    ),
                    "Filter.code",
                ),
            ];
            for (sdl, expected_coordinate) in cases {
                let err = lower_schema_sdl_with_profile(&sdl, &profile)
                    .expect_err("unsupported non-object directive must fail in profile");
                assert!(
                    matches!(
                        &err,
                        SemanticLoweringError::Profile {
                            source: KenTransportError::UnsupportedDirective {
                                coordinate,
                                directive,
                            },
                            ..
                        } if coordinate == expected_coordinate && directive == "kenExtra"
                    ),
                    "expected UnsupportedDirective at {expected_coordinate}, got {err:?}"
                );
            }
        }

        #[test]
        fn repeatable_links_preserve_application_order_and_directed_keys() {
            // Oracle: specified (Wesley IR preserves repeatable directive order).
            let make_sdl = |first_link: &str, second_link: &str| {
                format!(
                    r#"{KEN_VOCABULARY_HEADER}
type Customer @kenUnit(domain: "storeA.customer/v1", key: ["id"]) {{
  id: ID! @kenField(domain: "storeA.customer/v1", roles: [PSEUDONYMOUS])
}}

type Order
  @kenUnit(domain: "storeA.customer/v1", key: ["buyer"])
  {first_link}
  {second_link} {{
  id: ID! @kenField(domain: "storeA.order/v1", roles: [PSEUDONYMOUS])
  buyer: ID @kenField(domain: "storeA.customer/v1", roles: [PSEUDONYMOUS])
  recipient: ID @kenField(domain: "storeA.customer/v1", roles: [PSEUDONYMOUS])
}}
"#
                )
            };
            let purchase = r#"@kenLink(name: "purchase", key: ["buyer"], to: "Customer", target: ["id"], cardinality: MANY_TO_ONE, alignment: SAME_CUT, roles: [SENSITIVE])"#;
            let gift = r#"@kenLink(name: "gift", key: ["recipient"], to: "Customer", target: ["id"], cardinality: MANY_TO_ONE, alignment: SAME_CUT, roles: [QUASI])"#;

            let profile = KenM02TransportProfile::new();
            let env_ab = lower_schema_sdl_with_profile(&make_sdl(purchase, gift), &profile)
                .expect("purchase then gift lowers");
            let env_ba = lower_schema_sdl_with_profile(&make_sdl(gift, purchase), &profile)
                .expect("gift then purchase lowers");

            let model_ab = env_ab.model_for(profile.identity()).expect("model_ab");
            let model_ba = env_ba.model_for(profile.identity()).expect("model_ba");
            let names_ab: Vec<&str> = model_ab
                .links
                .iter()
                .map(|link| link.name.as_str())
                .collect();
            let names_ba: Vec<&str> = model_ba
                .links
                .iter()
                .map(|link| link.name.as_str())
                .collect();
            assert_eq!(names_ab, vec!["purchase", "gift"]);
            assert_eq!(names_ba, vec!["gift", "purchase"]);
            assert_ne!(
                compute_registry_hash(env_ab.shape_ir()).expect("hash ab"),
                compute_registry_hash(env_ba.shape_ir()).expect("hash ba")
            );
        }
    }

    mod fuzz {
        use super::*;

        #[test]
        fn permuted_directive_order_and_one_to_four_column_tuples_preserve_order() {
            // Oracle: relational (class 3) — permuting distinct directive order and
            // argument order leaves canonical IR, registry hash, and directed tuples
            // invariant; reversing or swapping any component in a 2..=4-column tuple
            // always changes the captured tuple and registry hash.
            let profile = KenM02TransportProfile::new();
            let witnessed_widths = RefCell::new(BTreeSet::new());

            // 4 widths (1..=4) x 2 directive orders x 2 argument orders x 4 cyclic shifts = 64 seeds.
            check_seeds(64, |seed| {
                let width = (seed % 4) + 1;
                witnessed_widths.borrow_mut().insert(width);

                let directive_order = if ((seed >> 2) & 1) == 1 {
                    DirectiveOrder::LinkFirst
                } else {
                    DirectiveOrder::UnitFirst
                };
                let argument_order = if ((seed >> 3) & 1) == 1 {
                    ArgumentOrder::Reversed
                } else {
                    ArgumentOrder::Declared
                };
                let rotate = (seed >> 4) % width;

                let mut cols = tuple_columns(width);
                cols.rotate_left(rotate);
                let mut target_cols = cols.clone();
                if width > 1 {
                    target_cols.reverse();
                }

                let canonical_sdl = generated_tuple_sdl(
                    &cols,
                    &target_cols,
                    DirectiveOrder::UnitFirst,
                    ArgumentOrder::Declared,
                );
                let permuted_sdl =
                    generated_tuple_sdl(&cols, &target_cols, directive_order, argument_order);

                let base_env = lower_schema_sdl_with_profile(&canonical_sdl, &profile)
                    .unwrap_or_else(|err| panic!("seed {seed}: canonical SDL failed: {err}"));
                let perm_env = lower_schema_sdl_with_profile(&permuted_sdl, &profile)
                    .unwrap_or_else(|err| panic!("seed {seed}: permuted SDL failed: {err}"));

                let expected_key: Vec<String> = cols.iter().map(|col| (*col).to_owned()).collect();
                let expected_target: Vec<String> =
                    target_cols.iter().map(|col| (*col).to_owned()).collect();

                let base_model = base_env.model_for(profile.identity()).expect("base model");
                let perm_model = perm_env.model_for(profile.identity()).expect("perm model");

                proptest::prop_assert_eq!(&base_model.links[0].key, &expected_key);
                proptest::prop_assert_eq!(&base_model.links[0].target, &expected_target);
                proptest::prop_assert_eq!(base_model, perm_model);
                proptest::prop_assert_eq!(
                    to_canonical_json(base_env.shape_ir()).expect("base canonical JSON"),
                    to_canonical_json(perm_env.shape_ir()).expect("perm canonical JSON")
                );
                proptest::prop_assert_eq!(
                    compute_registry_hash(base_env.shape_ir()).expect("base hash"),
                    compute_registry_hash(perm_env.shape_ir()).expect("perm hash")
                );

                let normalized =
                    normalize_schema_sdl(&permuted_sdl).expect("generated SDL normalizes");
                let reparsed = lower_schema_sdl_with_profile(&normalized, &profile)
                    .expect("normalized generated SDL lowers");
                let reparsed_model = reparsed.model_for(profile.identity()).expect("reparsed");
                proptest::prop_assert_eq!(reparsed_model, base_model);
                proptest::prop_assert_eq!(&reparsed_model.links[0].key, &expected_key);
                proptest::prop_assert_eq!(&reparsed_model.links[0].target, &expected_target);

                if width >= 2 {
                    let mut swapped_cols = cols.clone();
                    swapped_cols.swap(0, 1);
                    let swapped_sdl = generated_tuple_sdl(
                        &swapped_cols,
                        &target_cols,
                        DirectiveOrder::UnitFirst,
                        ArgumentOrder::Declared,
                    );
                    let swapped_env = lower_schema_sdl_with_profile(&swapped_sdl, &profile)
                        .expect("swapped SDL lowers");
                    let swapped_model = swapped_env
                        .model_for(profile.identity())
                        .expect("swapped model");
                    proptest::prop_assert_ne!(&swapped_model.links[0].key, &expected_key);
                    proptest::prop_assert_ne!(
                        compute_registry_hash(swapped_env.shape_ir()).expect("swapped hash"),
                        compute_registry_hash(base_env.shape_ir()).expect("base hash")
                    );
                }

                Ok(())
            });

            // Harvest witness check (Testing Standards Rule 2): confirm all widths 1..=4 executed.
            assert_eq!(witnessed_widths.into_inner(), BTreeSet::from([1, 2, 3, 4]));
        }
    }
}
