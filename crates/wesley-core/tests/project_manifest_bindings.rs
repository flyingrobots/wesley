//! Verify per-schema target bindings and descriptor path validation in `ProjectManifest`.
//!
//! Oracle: ADR 0005 (`docs/adr/ADR-0005-project-manifest-target-binding.md`, specified).

use wesley_core::{ProjectManifestError, load_project_manifest};

#[test]
fn json_multi_schema_bindings_and_descriptors_resolve_deterministically() {
    let manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            {
              "id": "db",
              "path": "schema/db.graphql",
              "targets": ["sqlite"]
            },
            {
              "id": "messages",
              "path": "schema/messages.graphql",
              "targets": ["parley-vous", "sqlite"]
            },
            "schema/shared.graphql"
          ],
          "targets": [
            {
              "name": "sqlite",
              "descriptor": "targets/sqlite/target.json",
              "outputDir": "generated/sqlite",
              "default": true
            },
            {
              "name": "parley-vous",
              "descriptor": "targets/parley-vous/target.json",
              "outputDir": "generated/messages"
            }
          ]
        }
        "#,
    )
    .expect("multi-schema JSON manifest should load");

    let resolved = manifest.resolved_schema_paths();
    assert_eq!(resolved.len(), 3);
    assert_eq!(resolved[0].id, "db");
    assert_eq!(resolved[0].targets, vec!["sqlite"]);
    assert_eq!(resolved[1].id, "messages");
    assert_eq!(resolved[1].targets, vec!["parley-vous", "sqlite"]);
    assert_eq!(resolved[2].id, "schema-shared-graphql");
    assert_eq!(resolved[2].targets, vec!["sqlite"]);

    assert_eq!(
        manifest.targets[0].descriptor.as_deref(),
        Some("targets/sqlite/target.json")
    );
    assert_eq!(
        manifest.targets[1].descriptor.as_deref(),
        Some("targets/parley-vous/target.json")
    );
}

#[test]
fn yaml_multi_schema_bindings_and_descriptors_match_json_resolution() {
    let json_manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "db", "path": "schema/db.graphql", "targets": ["sqlite"] },
            { "id": "messages", "path": "schema/messages.graphql", "targets": ["parley-vous"] },
            "schema/shared.graphql"
          ],
          "targets": [
            {
              "name": "sqlite",
              "descriptor": "targets/sqlite/target.json",
              "outputDir": "generated/sqlite",
              "default": true
            },
            {
              "name": "parley-vous",
              "descriptor": "targets/parley-vous/target.json",
              "outputDir": "generated/messages"
            }
          ]
        }
        "#,
    )
    .expect("JSON manifest should load");

    let yaml_manifest = load_project_manifest(
        r#"
apiVersion: wesley.project-manifest/v1
schemaPaths:
  - id: db
    path: schema/db.graphql
    targets:
      - sqlite
  - id: messages
    path: schema/messages.graphql
    targets:
      - parley-vous
  - schema/shared.graphql
targets:
  - name: sqlite
    descriptor: targets/sqlite/target.json
    outputDir: generated/sqlite
    default: true
  - name: parley-vous
    descriptor: targets/parley-vous/target.json
    outputDir: generated/messages
"#,
    )
    .expect("YAML manifest should load");

    assert_eq!(yaml_manifest, json_manifest);
    let resolved = yaml_manifest.resolved_schema_paths();
    assert_eq!(resolved, json_manifest.resolved_schema_paths());
    assert_eq!(resolved[0].targets, vec!["sqlite"]);
    assert_eq!(resolved[1].targets, vec!["parley-vous"]);
    assert_eq!(resolved[2].targets, vec!["sqlite"]);
}

#[test]
fn omitted_targets_without_default_target_resolves_to_empty_list() {
    let manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            "schema/a.graphql",
            { "id": "b", "path": "schema/b.graphql" }
          ],
          "targets": [
            { "name": "sqlite", "descriptor": "targets/sqlite/target.json" }
          ]
        }
        "#,
    )
    .expect("manifest without default target should load");

    let resolved = manifest.resolved_schema_paths();
    assert_eq!(resolved.len(), 2);
    assert!(resolved[0].targets.is_empty());
    assert!(resolved[1].targets.is_empty());
}

#[test]
fn explicit_empty_targets_does_not_inherit_default_target() {
    let manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "unbound", "path": "schema/unbound.graphql", "targets": [] },
            "schema/defaulted.graphql"
          ],
          "targets": [
            { "name": "sqlite", "default": true }
          ]
        }
        "#,
    )
    .expect("manifest with explicit empty targets should load");

    let resolved = manifest.resolved_schema_paths();
    assert_eq!(resolved.len(), 2);
    assert_eq!(resolved[0].id, "unbound");
    assert!(resolved[0].targets.is_empty());
    assert_eq!(resolved[1].targets, vec!["sqlite"]);
}

#[test]
fn serialization_omits_absent_targets_and_descriptor_fields() {
    let manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "core", "path": "schema/core.graphql" }
          ],
          "targets": [
            { "name": "sqlite", "default": true }
          ]
        }
        "#,
    )
    .expect("manifest should load");

    let encoded = serde_json::to_value(&manifest).expect("manifest should serialize");
    let schema_entry = encoded["schemaPaths"][0]
        .as_object()
        .expect("detailed schema entry should be a JSON object");
    assert!(
        !schema_entry.contains_key("targets"),
        "absent schemaPaths[].targets must be omitted from JSON"
    );

    let target_entry = encoded["targets"][0]
        .as_object()
        .expect("target entry should be a JSON object");
    assert!(
        !target_entry.contains_key("descriptor"),
        "absent targets[].descriptor must be omitted from JSON"
    );
}

#[test]
fn rejects_unknown_target_reference_in_schema_targets() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "db", "path": "schema/db.graphql", "targets": ["nonexistent"] }
          ],
          "targets": [
            { "name": "sqlite" }
          ]
        }
        "#,
    )
    .expect_err("unknown target reference should fail validation");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics
                    .iter()
                    .any(|entry| entry.contains("db") && entry.contains("nonexistent")),
                "expected unknown target diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn rejects_duplicate_and_blank_target_names_in_schema_targets() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "db", "path": "schema/db.graphql", "targets": ["sqlite", "sqlite", "   "] }
          ],
          "targets": [
            { "name": "sqlite" }
          ]
        }
        "#,
    )
    .expect_err("duplicate and blank schema targets should fail validation");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics
                    .iter()
                    .any(|entry| entry.contains("duplicate") && entry.contains("sqlite")),
                "expected duplicate target diagnostic, got: {diagnostics:?}"
            );
            assert!(
                diagnostics.iter().any(|entry| entry.contains("blank")),
                "expected blank target diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn allows_exclusive_and_conflicting_targets_on_separate_schemas() {
    let manifest = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "a", "path": "schema/a.graphql", "targets": ["rust"] },
            { "id": "b", "path": "schema/b.graphql", "targets": ["typescript"] }
          ],
          "targets": [
            {
              "name": "rust",
              "exclusiveGroup": "model-emitter",
              "conflictsWith": ["typescript"]
            },
            {
              "name": "typescript",
              "exclusiveGroup": "model-emitter"
            }
          ]
        }
        "#,
    )
    .expect("mutually exclusive targets on distinct schemas should be allowed");

    let resolved = manifest.resolved_schema_paths();
    assert_eq!(resolved[0].targets, vec!["rust"]);
    assert_eq!(resolved[1].targets, vec!["typescript"]);
}

#[test]
fn rejects_exclusive_group_collision_on_single_schema() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "billing", "path": "schema/billing.graphql", "targets": ["rust", "typescript"] }
          ],
          "targets": [
            { "name": "rust", "exclusiveGroup": "model-emitter" },
            { "name": "typescript", "exclusiveGroup": "model-emitter" }
          ]
        }
        "#,
    )
    .expect_err("exclusiveGroup collision on one schema should fail validation");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics.iter().any(|entry| {
                    entry.contains("schemaPath 'billing'")
                        && entry.contains("exclusive group 'model-emitter'")
                        && entry.contains("rust")
                        && entry.contains("typescript")
                }),
                "expected per-schema exclusiveGroup diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn rejects_conflicts_with_collision_on_single_schema() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "billing", "path": "schema/billing.graphql", "targets": ["alpha", "beta"] }
          ],
          "targets": [
            { "name": "alpha", "conflictsWith": ["beta"] },
            { "name": "beta" }
          ]
        }
        "#,
    )
    .expect_err("conflictsWith collision on one schema should fail validation");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics.iter().any(|entry| {
                    entry.contains("schemaPath 'billing'")
                        && entry.contains("alpha")
                        && entry.contains("conflicts with")
                        && entry.contains("beta")
                }),
                "expected per-schema conflictsWith diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn rejects_manifest_wide_conflicts_with_when_no_schema_specifies_targets() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": ["schema/a.graphql"],
          "targets": [
            { "name": "alpha", "conflictsWith": ["beta"] },
            { "name": "beta" }
          ]
        }
        "#,
    )
    .expect_err("manifest-wide conflictsWith should fail when no schema declares targets");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics.iter().any(|entry| {
                    entry.contains("alpha")
                        && entry.contains("conflicts with")
                        && entry.contains("beta")
                }),
                "expected manifest-wide conflictsWith diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn rejects_multiple_default_targets_even_with_explicit_schema_targets() {
    let error = load_project_manifest(
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            { "id": "a", "path": "schema/a.graphql", "targets": ["alpha"] }
          ],
          "targets": [
            { "name": "alpha", "default": true },
            { "name": "beta", "default": true }
          ]
        }
        "#,
    )
    .expect_err("multiple default targets should fail validation");

    match error {
        ProjectManifestError::Validation(diagnostics) => {
            assert!(
                diagnostics
                    .iter()
                    .any(|entry| entry.contains("multiple default targets")),
                "expected multiple default targets diagnostic, got: {diagnostics:?}"
            );
        }
        other => panic!("expected validation error, got: {other:?}"),
    }
}

#[test]
fn accepts_safe_relative_descriptor_paths() {
    let valid_paths = [
        "targets/sqlite/target.json",
        "./targets/sqlite/target.json",
        "target.json",
    ];
    let mut checked = 0usize;

    for descriptor in valid_paths {
        let source = serde_json::json!({
            "apiVersion": "wesley.project-manifest/v1",
            "schemaPaths": ["schema/a.graphql"],
            "targets": [
                { "name": "sqlite", "descriptor": descriptor }
            ]
        })
        .to_string();
        let manifest = load_project_manifest(&source)
            .unwrap_or_else(|error| panic!("descriptor '{descriptor}' should pass: {error}"));
        assert_eq!(manifest.targets[0].descriptor.as_deref(), Some(descriptor));
        checked += 1;
    }

    assert_eq!(checked, valid_paths.len());
}

#[test]
fn rejects_unsafe_descriptor_paths() {
    let unsafe_paths = [
        "",
        "   ",
        "/etc/target.json",
        "../target.json",
        "targets/../target.json",
        "..",
        ".",
        "./",
        r"targets\sqlite\target.json",
        "C:/targets/target.json",
        "targets:bad/target.json",
        "targets/sqlite\0/target.json",
    ];
    let mut checked = 0usize;

    for descriptor in unsafe_paths {
        let source = serde_json::json!({
            "apiVersion": "wesley.project-manifest/v1",
            "schemaPaths": ["schema/a.graphql"],
            "targets": [
                { "name": "sqlite", "descriptor": descriptor }
            ]
        })
        .to_string();
        let error = load_project_manifest(&source)
            .expect_err(&format!("unsafe descriptor '{descriptor:?}' should fail"));
        match error {
            ProjectManifestError::Validation(diagnostics) => {
                assert!(
                    diagnostics
                        .iter()
                        .any(|entry| entry.contains("sqlite") && entry.contains("descriptor")),
                    "expected descriptor diagnostic for '{descriptor:?}', got: {diagnostics:?}"
                );
            }
            other => panic!("expected validation error for '{descriptor:?}', got: {other:?}"),
        }
        checked += 1;
    }

    assert_eq!(checked, unsafe_paths.len());
}
