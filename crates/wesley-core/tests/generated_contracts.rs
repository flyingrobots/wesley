//! Small generated cases with stable seeds. Each failure includes its replay input.

use proptest::num::usize::BinarySearch;
use proptest::test_runner::{Config, RngSeed, TestCaseResult, TestRunner};
use std::collections::{BTreeMap, BTreeSet};
use wesley_core::{
    compute_registry_hash, list_schema_operations_sdl, load_project_manifest, lower_schema_sdl,
    normalize_schema_sdl, resolve_operation_selections,
};

// Enumerate the entire finite family. Run larger cases first so a failure can
// shrink toward a shorter field list and simpler type wrappers.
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

// The low two bits choose the scalar, the next two choose its wrapper, and the
// upper bits vary the number of fields. Every combination runs on every build.
fn schema(seed: usize) -> String {
    let scalar = ["String", "Int", "ID", "Boolean"][seed % 4];
    let reference = match (seed >> 2) & 0b11 {
        0 => scalar.to_owned(),
        1 => format!("{scalar}!"),
        2 => format!("[{scalar}!]"),
        _ => format!("[[{scalar}]!]!"),
    };
    let fields = (0..=(seed >> 4))
        .map(|index| format!("field{index}: {reference}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("type Query {{ {fields} }}")
}

#[test]
fn ignored_comments_preserve_lowered_fields() {
    // Class 3: adding GraphQL trivia preserves the fields of the generated schema.
    check_seeds(64, |seed| {
        let source = schema(seed);
        let annotated = format!("# case {seed}\n{source}\n# end\n");
        let ir = lower_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        proptest::prop_assert_eq!(
            ir.types[0].fields.len(),
            1 + (seed >> 4),
            "seed {}: {}",
            seed,
            source
        );
        proptest::prop_assert_eq!(
            ir,
            lower_schema_sdl(&annotated)
                .unwrap_or_else(|error| panic!("seed {seed}: {annotated}: {error}")),
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn normalizing_a_generated_schema_twice_preserves_its_normal_form() {
    // Class 3: a normal form is a fixed point.
    check_seeds(64, |seed| {
        let source = schema(seed);
        let normalized = normalize_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        proptest::prop_assert_eq!(
            &normalized,
            &normalize_schema_sdl(&normalized)
                .unwrap_or_else(|error| panic!("seed {seed}: {normalized}: {error}")),
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn registry_hash_preserves_trivia_and_distinguishes_a_renamed_field() {
    // Class 3: comments do not affect the registry; field identity does.
    check_seeds(64, |seed| {
        let source = schema(seed);
        let hash = |sdl: &str| {
            let ir =
                lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("seed {seed}: {sdl}: {error}"));
            compute_registry_hash(&ir).unwrap_or_else(|error| panic!("seed {seed}: {sdl}: {error}"))
        };
        let baseline = hash(&source);
        proptest::prop_assert_eq!(
            &baseline,
            &hash(&format!("# {seed}\n{source}")),
            "seed {}: {}",
            seed,
            source
        );
        proptest::prop_assert_ne!(
            &baseline,
            &hash(&source.replace("field0", "other")),
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn generated_operations_retain_each_response_path() {
    // Class 1: the response tree contains both each named parent and its child.
    check_seeds(16, |seed| {
        let parent = format!("parent{seed}");
        let child = format!("leaf{seed}");
        let source = format!("query {{ {parent} {{ {child} }} }}");
        proptest::prop_assert_eq!(
            resolve_operation_selections(&source)
                .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}")),
            [parent.clone(), format!("{parent}.{child}")],
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn equivalent_json_and_yaml_manifests_select_the_supplied_schema() {
    // Class 3: both serializations of one manifest have the same meaning.
    check_seeds(16, |seed| {
        let path = format!("schemas/case-{seed}/schema.graphql");
        let json = serde_json::json!({"schemaPaths": [&path]}).to_string();
        let yaml = format!("schemaPaths:\n  - {path}\n");
        let manifest = load_project_manifest(&json)
            .unwrap_or_else(|error| panic!("seed {seed}: {json}: {error}"));
        proptest::prop_assert_eq!(
            manifest.resolved_schema_paths()[0].path.clone(),
            path,
            "seed {}: {}",
            seed,
            json
        );
        proptest::prop_assert_eq!(
            manifest,
            load_project_manifest(&yaml)
                .unwrap_or_else(|error| panic!("seed {seed}: {yaml}: {error}")),
            "seed {}: {}",
            seed,
            yaml
        );
        Ok(())
    });
}

const ROOT_KINDS: [(&str, &str); 3] = [
    ("query", "Query"),
    ("mutation", "Mutation"),
    ("subscription", "Subscription"),
];
const ROOT_SLOT_STATES: usize = 7;
const ROOTED_SCHEMA_CASES: usize = ROOT_SLOT_STATES * ROOT_SLOT_STATES * ROOT_SLOT_STATES;

/// One document of the root-binding family, split so a test can tell which
/// documents declare the same types.
struct RootedSchema {
    types: String,
    source: String,
}

// Each operation kind takes one of seven states, chosen by one base-7 digit of
// the seed. States 0 to 3 define the default-named type; 4 to 6 do not.
//   0, 4: no binding           2, 5: `schema` binds the custom type
//   1: `schema` binds the default-named type
//   3, 6: `extend schema` binds the custom type
// Every type has one field named after it, so the listed operations identify
// the effective root of each kind. State 3 without any `schema` binding
// replaces an implicit default, which flyingrobots/wesley#1115 plans to refuse.
fn rooted_schema(seed: usize) -> RootedSchema {
    let mut types = Vec::new();
    let mut definition_bindings = Vec::new();
    let mut extension_bindings = Vec::new();
    let mut remaining = seed;
    for (kind, default_name) in ROOT_KINDS {
        let state = remaining % ROOT_SLOT_STATES;
        remaining /= ROOT_SLOT_STATES;
        let custom_name = format!("Custom{default_name}");
        types.push(format!("type {custom_name} {{ in{custom_name}: Int }}"));
        if state <= 3 {
            types.push(format!("type {default_name} {{ in{default_name}: Int }}"));
        }
        match state {
            1 => definition_bindings.push(format!("{kind}: {default_name}")),
            2 | 5 => definition_bindings.push(format!("{kind}: {custom_name}")),
            3 | 6 => extension_bindings.push(format!("{kind}: {custom_name}")),
            _ => {}
        }
    }
    let types = types.join("\n");
    let mut source = types.clone();
    if !definition_bindings.is_empty() {
        source = format!("schema {{ {} }}\n{source}", definition_bindings.join(" "));
    }
    if !extension_bindings.is_empty() {
        source = format!(
            "{source}\nextend schema {{ {} }}",
            extension_bindings.join(" ")
        );
    }
    RootedSchema { types, source }
}

fn root_operations(sdl: &str) -> Vec<String> {
    let mut lines = list_schema_operations_sdl(sdl)
        .unwrap_or_else(|error| panic!("{sdl}: {error}"))
        .into_iter()
        .map(|operation| {
            format!(
                "{:?} {}.{}",
                operation.operation_type, operation.root_type_name, operation.field_name
            )
        })
        .collect::<Vec<_>>();
    lines.sort();
    lines
}

#[test]
fn normalizing_a_rooted_schema_preserves_its_operations_ir_and_normal_form() {
    // Class 3: normalize, then read again. The root operations and the lowered
    // IR are unchanged, and the normal form is a fixed point.
    // Size: medium by time. 343 documents take about 0.4 s in a debug build.
    check_seeds(ROOTED_SCHEMA_CASES, |seed| {
        let source = rooted_schema(seed).source;
        let normalized = normalize_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        proptest::prop_assert_eq!(
            root_operations(&normalized),
            root_operations(&source),
            "seed {}: {}\nnormalized: {}",
            seed,
            source,
            normalized
        );
        proptest::prop_assert_eq!(
            lower_schema_sdl(&normalized)
                .unwrap_or_else(|error| panic!("seed {seed}: {normalized}: {error}")),
            lower_schema_sdl(&source)
                .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}")),
            "seed {}: {}",
            seed,
            source
        );
        proptest::prop_assert_eq!(
            &normalize_schema_sdl(&normalized)
                .unwrap_or_else(|error| panic!("seed {seed}: {normalized}: {error}")),
            &normalized,
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn rooted_schemas_share_a_normal_form_exactly_when_they_mean_the_same() {
    // Class 3: among documents that declare the same types, the normal form is
    // a function of the root operations (equivalence) and an injective one
    // (distinction). The operations come from the source, not the normal form.
    let mut normal_forms_by_meaning = BTreeMap::<_, BTreeSet<String>>::new();
    for seed in 0..ROOTED_SCHEMA_CASES {
        let RootedSchema { types, source } = rooted_schema(seed);
        let normalized = normalize_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        normal_forms_by_meaning
            .entry((types, root_operations(&source)))
            .or_default()
            .insert(normalized);
    }

    let split_meanings = normal_forms_by_meaning
        .iter()
        .filter(|(_, normal_forms)| normal_forms.len() != 1)
        .collect::<Vec<_>>();
    let distinct_normal_forms = normal_forms_by_meaning
        .values()
        .flatten()
        .collect::<BTreeSet<_>>();
    eprintln!(
        "checked {ROOTED_SCHEMA_CASES} rooted schemas: {} meanings, {} normal forms",
        normal_forms_by_meaning.len(),
        distinct_normal_forms.len()
    );

    assert!(
        split_meanings.is_empty(),
        "one meaning, several normal forms: {split_meanings:#?}"
    );
    assert_eq!(
        distinct_normal_forms.len(),
        normal_forms_by_meaning.len(),
        "two meanings share a normal form"
    );
    assert!(
        normal_forms_by_meaning.len() < ROOTED_SCHEMA_CASES,
        "the family must contain equivalent spellings, or equivalence is untested"
    );
}

#[test]
fn rooted_schemas_share_a_schema_id_exactly_when_they_mean_the_same() {
    // Class 3: among documents that declare the same types, `schema_id` is a
    // function of the root operations (equivalence) and an injective one
    // (distinction), flyingrobots/wesley#1121.
    let mut ids_by_meaning = BTreeMap::<_, BTreeSet<String>>::new();
    for seed in 0..ROOTED_SCHEMA_CASES {
        let RootedSchema { types, source } = rooted_schema(seed);
        let ir = lower_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        let id = compute_registry_hash(&ir)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        ids_by_meaning
            .entry((types, root_operations(&source)))
            .or_default()
            .insert(id);
    }

    let split_meanings = ids_by_meaning
        .iter()
        .filter(|(_, ids)| ids.len() != 1)
        .collect::<Vec<_>>();
    let distinct_ids = ids_by_meaning.values().flatten().collect::<BTreeSet<_>>();
    eprintln!(
        "checked {ROOTED_SCHEMA_CASES} rooted schemas: {} meanings, {} schema ids",
        ids_by_meaning.len(),
        distinct_ids.len()
    );

    assert!(
        split_meanings.is_empty(),
        "one meaning, several schema ids: {split_meanings:#?}"
    );
    assert_eq!(
        distinct_ids.len(),
        ids_by_meaning.len(),
        "two meanings share a schema id"
    );
}

#[test]
fn lowered_rooted_ir_round_trips_through_its_json_encoding() {
    // Class 3: lower, serialize, deserialize, compare. The read IR equals the
    // lowered IR and keeps its schema id.
    check_seeds(ROOTED_SCHEMA_CASES, |seed| {
        let source = rooted_schema(seed).source;
        let ir = lower_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        let encoded = serde_json::to_string(&ir)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        let read: wesley_core::WesleyIR = serde_json::from_str(&encoded)
            .unwrap_or_else(|error| panic!("seed {seed}: {encoded}: {error}"));
        proptest::prop_assert_eq!(&read, &ir, "seed {}: {}", seed, source);
        proptest::prop_assert_eq!(
            compute_registry_hash(&read).ok(),
            compute_registry_hash(&ir).ok(),
            "seed {}: {}",
            seed,
            source
        );
        proptest::prop_assert!(
            encoded.contains("\"operationRoots\":"),
            "seed {}: {}",
            seed,
            encoded
        );
        Ok(())
    });
}

// The pieces a GraphQL block string treats specially, plus one ordinary
// letter and the empty piece, which makes shorter descriptions.
const DESCRIPTION_PIECES: [&str; 8] = ["", "a", " ", "\n", "\"", "\\", "\t", "\r"];
const DESCRIPTION_LENGTH: u32 = 4;
const DESCRIPTION_CASES: usize = DESCRIPTION_PIECES.len().pow(DESCRIPTION_LENGTH);

// Each base-8 digit of the seed chooses one piece.
fn description(seed: usize) -> String {
    let mut text = String::new();
    let mut remaining = seed;
    for _ in 0..DESCRIPTION_LENGTH {
        text.push_str(DESCRIPTION_PIECES[remaining % DESCRIPTION_PIECES.len()]);
        remaining /= DESCRIPTION_PIECES.len();
    }
    text
}

// The source spells the description as a quoted string with JSON escapes,
// which GraphQL reads the same way, so the decoded value is `description`.
fn described_schema(description: &str) -> String {
    let literal = serde_json::Value::from(description).to_string();
    format!("{literal} schema {{ query: Query }}\ntype Query {{ health: String! }}")
}

#[test]
fn normalizing_a_described_schema_twice_preserves_its_normal_form() {
    // Class 3: a normal form is a fixed point, whatever the schema description
    // holds. A normal form that no longer parses fails here too.
    // Size: medium by time. 4096 documents take about 1.5 s in a debug build.
    check_seeds(DESCRIPTION_CASES, |seed| {
        let source = described_schema(&description(seed));
        let normalized = normalize_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        proptest::prop_assert_eq!(
            normalize_schema_sdl(&normalized).ok(),
            Some(normalized),
            "seed {}: {}",
            seed,
            source
        );
        Ok(())
    });
}

#[test]
fn described_schemas_share_a_normal_form_only_when_their_descriptions_are_equal() {
    // Class 3: the normal form is injective in the description. With the fixed
    // point above, that makes the description read back unchanged.
    let descriptions = (0..DESCRIPTION_CASES)
        .map(description)
        .collect::<BTreeSet<_>>();
    let normal_forms = descriptions
        .iter()
        .map(|description| {
            let source = described_schema(description);
            normalize_schema_sdl(&source).unwrap_or_else(|error| panic!("{source}: {error}"))
        })
        .collect::<BTreeSet<_>>();
    eprintln!(
        "checked {} distinct descriptions from {DESCRIPTION_CASES} seeds: {} normal forms",
        descriptions.len(),
        normal_forms.len()
    );

    assert_eq!(
        normal_forms.len(),
        descriptions.len(),
        "two descriptions share a normal form"
    );
}
