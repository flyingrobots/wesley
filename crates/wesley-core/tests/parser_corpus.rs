//! Replay the checked-in parser examples through the public crate boundary.

use serde::Deserialize;
use wesley_core::{load_project_manifest, lower_schema_sdl, resolve_operation_selections};

#[derive(Deserialize)]
struct Corpus {
    schemas: Vec<SchemaCase>,
    operations: Vec<OperationCase>,
    manifests: Vec<ManifestCase>,
}

#[derive(Deserialize)]
struct SchemaCase {
    source: String,
    accepted: bool,
}

#[derive(Deserialize)]
struct OperationCase {
    source: String,
    paths: Option<Vec<String>>,
}

#[derive(Deserialize)]
struct ManifestCase {
    source: String,
    path: Option<String>,
}

fn corpus() -> Corpus {
    serde_json::from_str(include_str!("corpus/parser-cases.json")).expect("parser corpus is JSON")
}

#[test]
fn schema_parser_replays_the_recorded_acceptance_cases() {
    // Class 1: GraphQL names use ASCII; comments admit Unicode and lists can nest.
    let cases = corpus().schemas;
    assert!(!cases.is_empty(), "no schemas in the parser replay corpus");
    for case in cases {
        assert_eq!(
            lower_schema_sdl(&case.source).is_ok(),
            case.accepted,
            "{}",
            case.source
        );
    }
}

#[test]
fn operation_parser_replays_the_recorded_selection_paths() {
    // Class 1: the valid document selects the named fields; the unfinished one is invalid.
    let cases = corpus().operations;
    assert!(
        !cases.is_empty(),
        "no operations in the parser replay corpus"
    );
    for case in cases {
        assert_eq!(
            resolve_operation_selections(&case.source).ok(),
            case.paths,
            "{}",
            case.source
        );
    }
}

#[test]
fn manifest_parser_replays_the_recorded_project_paths() {
    // Class 1: supported manifests retain their path; an unsupported version is rejected.
    let cases = corpus().manifests;
    assert!(
        !cases.is_empty(),
        "no manifests in the parser replay corpus"
    );
    for case in cases {
        let paths = load_project_manifest(&case.source).ok().map(|manifest| {
            manifest
                .resolved_schema_paths()
                .into_iter()
                .map(|schema| schema.path)
                .collect::<Vec<_>>()
        });
        assert_eq!(paths, case.path.map(|path| vec![path]), "{}", case.source);
    }
}
