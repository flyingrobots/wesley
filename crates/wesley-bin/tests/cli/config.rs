use super::{assert_success, temp_dir, wesley};

#[test]
fn config_validate_and_changed_schemas_emit_domain_free_manifest_reports() {
    let dir = temp_dir("config-manifest");
    std::fs::create_dir_all(dir.path().join("schemas/core")).expect("schema dir should create");
    std::fs::create_dir_all(dir.path().join("schemas/audit")).expect("schema dir should create");
    std::fs::write(
        dir.path().join("schemas/core/schema.graphql"),
        "type Query { core: String }\n",
    )
    .expect("core schema should write");
    std::fs::write(
        dir.path().join("schemas/audit/schema.graphql"),
        "type Query { audit: String }\n",
    )
    .expect("audit schema should write");
    let config = dir.path().join("wesley.config.json");
    std::fs::write(
        &config,
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            {
              "id": "core",
              "path": "schemas/core/schema.graphql",
              "rebuildOnGlobs": ["schemas/core/**"]
            },
            {
              "id": "audit",
              "path": "schemas/audit/schema.graphql",
              "rebuildOnGlobs": ["schemas/audit/**"]
            }
          ],
          "targets": [
            {
              "name": "rust-models",
              "module": "wesley.emit.rust",
              "exclusiveGroup": "model-emitter",
              "default": true
            }
          ]
        }
        "#,
    )
    .expect("config should write");

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "validate", "--config"])
        .arg("wesley.config.json")
        .arg("--json")
        .output()
        .expect("wesley should run");
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["valid"], true);
    assert_eq!(
        report["manifest"]["schemaPaths"].as_array().unwrap().len(),
        2
    );

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "changed-schemas", "--config"])
        .arg("wesley.config.json")
        .args(["--changed", "schemas/core/types.graphql", "--json"])
        .output()
        .expect("wesley should run");
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["selectedSchemaPaths"].as_array().unwrap().len(), 1);
    assert_eq!(report["selectedSchemaPaths"][0]["id"], "core");
    assert_eq!(
        report["selectedSchemaPaths"][0]["bundleDir"],
        ".wesley-cache/core"
    );
    assert!(
        report["selectedSchemaPaths"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("schemas/core/**")
    );
}

#[test]
fn config_yaml_manifest_changed_schemas_selects_matching_schema() {
    let dir = temp_dir("config-yaml-manifest");
    std::fs::create_dir_all(dir.path().join("schemas/core"))
        .expect("core schema dir should create");
    std::fs::create_dir_all(dir.path().join("schemas/audit"))
        .expect("audit schema dir should create");
    std::fs::write(
        dir.path().join("schemas/core/schema.graphql"),
        "type Query { core: String }\n",
    )
    .expect("core schema should write");
    std::fs::write(
        dir.path().join("schemas/audit/schema.graphql"),
        "type Query { audit: String }\n",
    )
    .expect("audit schema should write");
    let config = dir.path().join("wesley.config.yaml");
    std::fs::write(
        &config,
        r#"
apiVersion: wesley.project-manifest/v1
schemaPaths:
  - id: core
    path: schemas/core/schema.graphql
    rebuildOnGlobs:
      - schemas/core/**
  - id: audit
    path: schemas/audit/schema.graphql
    rebuildOnGlobs:
      - schemas/audit/**
targets:
  - name: rust-models
    module: wesley.emit.rust
    exclusiveGroup: model-emitter
    default: true
"#,
    )
    .expect("config should write");

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "validate", "--config"])
        .arg("wesley.config.yaml")
        .arg("--json")
        .output()
        .expect("wesley should run");
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["valid"], true);
    assert_eq!(
        report["manifest"]["schemaPaths"].as_array().unwrap().len(),
        2
    );

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "changed-schemas", "--config"])
        .arg("wesley.config.yaml")
        .args(["--changed", "schemas/audit/types.graphql", "--json"])
        .output()
        .expect("wesley should run");
    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["selectedSchemaPaths"].as_array().unwrap().len(), 1);
    assert_eq!(report["selectedSchemaPaths"][0]["id"], "audit");
    assert_eq!(
        report["selectedSchemaPaths"][0]["path"],
        "schemas/audit/schema.graphql"
    );
    assert!(
        report["selectedSchemaPaths"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("schemas/audit/**")
    );
}

#[test]
fn config_changed_schemas_resolves_manifest_relative_paths_before_selection() {
    let dir = temp_dir("config-manifest-relative");
    let project_dir = dir.path().join("project");
    std::fs::create_dir_all(project_dir.join("schema")).expect("schema dir should create");
    std::fs::write(
        project_dir.join("schema/schema.graphql"),
        "type Query { nested: String }\n",
    )
    .expect("schema should write");
    let config = project_dir.join("wesley.config.json");
    std::fs::write(
        &config,
        r#"
        {
          "apiVersion": "wesley.project-manifest/v1",
          "schemaPaths": [
            {
              "id": "nested",
              "path": "schema/schema.graphql",
              "rebuildOnGlobs": ["schema/**"]
            }
          ],
          "bundleDir": ".cache"
        }
        "#,
    )
    .expect("config should write");

    let output = wesley()
        .current_dir(&dir)
        .args(["config", "changed-schemas", "--config"])
        .arg("project/wesley.config.json")
        .args(["--changed", "project/schema/types.graphql", "--json"])
        .output()
        .expect("wesley should run");

    assert_success(&output);
    let stdout = String::from_utf8(output.stdout).expect("stdout should be utf8");
    let report: serde_json::Value = serde_json::from_str(&stdout).expect("stdout should be json");
    assert_eq!(report["selectedSchemaPaths"].as_array().unwrap().len(), 1);
    assert_eq!(report["selectedSchemaPaths"][0]["id"], "nested");
    assert_eq!(
        report["selectedSchemaPaths"][0]["path"],
        "project/schema/schema.graphql"
    );
    assert_eq!(
        report["selectedSchemaPaths"][0]["bundleDir"],
        "project/.cache"
    );
    assert!(
        report["selectedSchemaPaths"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("project/schema/**")
    );
}
