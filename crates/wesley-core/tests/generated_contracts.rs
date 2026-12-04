//! Small generated cases with stable seeds. Each failure includes its replay input.

use proptest::num::usize::BinarySearch;
use proptest::test_runner::{Config, RngSeed, TestCaseResult, TestRunner};
use wesley_core::{
    compute_registry_hash, load_project_manifest, lower_schema_sdl, normalize_schema_sdl,
    resolve_operation_selections,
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
