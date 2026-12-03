//! Small generated cases with stable seeds. Each failure includes its replay input.

use wesley_core::{
    compute_registry_hash, load_project_manifest, lower_schema_sdl, normalize_schema_sdl,
    resolve_operation_selections,
};

// The low two bits choose the scalar, the next two choose its wrapper, and the
// upper bits vary the number of fields. Every combination runs on every build.
fn schema(seed: usize) -> String {
    let scalar = ["String", "Int", "ID", "Boolean"][seed % 4];
    let reference = match (seed / 4) % 4 {
        0 => scalar.to_owned(),
        1 => format!("{scalar}!"),
        2 => format!("[{scalar}!]"),
        _ => format!("[[{scalar}]!]!"),
    };
    let fields = (0..=seed / 16)
        .map(|index| format!("field{index}: {reference}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!("type Query {{ {fields} }}")
}

#[test]
fn ignored_comments_preserve_lowered_fields() {
    // Class 3: adding GraphQL trivia preserves the fields of the generated schema.
    for seed in 0..64 {
        let source = schema(seed);
        let annotated = format!("# case {seed}\n{source}\n# end\n");
        let ir = lower_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        assert_eq!(
            ir.types[0].fields.len(),
            1 + seed / 16,
            "seed {seed}: {source}"
        );
        assert_eq!(
            ir,
            lower_schema_sdl(&annotated)
                .unwrap_or_else(|error| panic!("seed {seed}: {annotated}: {error}")),
            "seed {seed}: {source}"
        );
    }
}

#[test]
fn normalizing_a_generated_schema_twice_preserves_its_normal_form() {
    // Class 3: a normal form is a fixed point.
    for seed in 0..64 {
        let source = schema(seed);
        let normalized = normalize_schema_sdl(&source)
            .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}"));
        assert_eq!(
            normalized,
            normalize_schema_sdl(&normalized)
                .unwrap_or_else(|error| panic!("seed {seed}: {normalized}: {error}")),
            "seed {seed}: {source}"
        );
    }
}

#[test]
fn registry_hash_preserves_trivia_and_distinguishes_a_renamed_field() {
    // Class 3: comments do not affect the registry; field identity does.
    for seed in 0..64 {
        let source = schema(seed);
        let hash = |sdl: &str| {
            let ir =
                lower_schema_sdl(sdl).unwrap_or_else(|error| panic!("seed {seed}: {sdl}: {error}"));
            compute_registry_hash(&ir).unwrap_or_else(|error| panic!("seed {seed}: {sdl}: {error}"))
        };
        let baseline = hash(&source);
        assert_eq!(
            baseline,
            hash(&format!("# {seed}\n{source}")),
            "seed {seed}: {source}"
        );
        assert_ne!(
            baseline,
            hash(&source.replace("field0", "other")),
            "seed {seed}: {source}"
        );
    }
}

#[test]
fn generated_operations_retain_each_response_path() {
    // Class 1: the response tree contains both each named parent and its child.
    for seed in 0..16 {
        let parent = format!("parent{seed}");
        let child = format!("leaf{seed}");
        let source = format!("query {{ {parent} {{ {child} }} }}");
        assert_eq!(
            resolve_operation_selections(&source)
                .unwrap_or_else(|error| panic!("seed {seed}: {source}: {error}")),
            [parent.clone(), format!("{parent}.{child}")],
            "seed {seed}: {source}"
        );
    }
}

#[test]
fn equivalent_json_and_yaml_manifests_select_the_supplied_schema() {
    // Class 3: both serializations of one manifest have the same meaning.
    for seed in 0..16 {
        let path = format!("schemas/case-{seed}/schema.graphql");
        let json = serde_json::json!({"schemaPaths": [&path]}).to_string();
        let yaml = format!("schemaPaths:\n  - {path}\n");
        let manifest = load_project_manifest(&json)
            .unwrap_or_else(|error| panic!("seed {seed}: {json}: {error}"));
        assert_eq!(
            manifest.resolved_schema_paths()[0].path,
            path,
            "seed {seed}: {json}"
        );
        assert_eq!(
            manifest,
            load_project_manifest(&yaml)
                .unwrap_or_else(|error| panic!("seed {seed}: {yaml}: {error}")),
            "seed {seed}: {yaml}"
        );
    }
}
