use super::*;

#[test]
fn published_set_includes_the_standalone_cli_canon_crate() {
    let canon = PUBLISH_CRATES
        .iter()
        .find(|publish_crate| publish_crate.name == "wesley-cli-canon")
        .expect("wesley-cli-canon is published");
    assert_eq!(canon.path, "crates/wesley-cli-canon");
    assert!(canon.dependencies.is_empty());
}

/// Workspace dependencies named in the crate's real manifest, in all dependency tables.
fn manifest_workspace_dependencies(publish_crate: &PublishCrate) -> Vec<String> {
    let manifest_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(publish_crate.path)
        .join("Cargo.toml");
    let text = std::fs::read_to_string(&manifest_path).expect("crate manifest is readable");
    let manifest: toml::Table = text.parse().expect("crate manifest is valid TOML");
    let mut found = Vec::new();
    for table in ["dependencies", "build-dependencies", "dev-dependencies"] {
        if let Some(dependencies) = manifest.get(table).and_then(toml::Value::as_table) {
            for name in dependencies.keys() {
                if PUBLISH_CRATES.iter().any(|other| other.name == name)
                    && !found.contains(name)
                {
                    found.push(name.clone());
                }
            }
        }
    }
    found.sort();
    found
}

#[test]
fn declared_dependencies_match_the_manifests() {
    for publish_crate in PUBLISH_CRATES {
        let mut declared: Vec<String> = publish_crate
            .dependencies
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        declared.sort();
        assert_eq!(
            declared,
            manifest_workspace_dependencies(publish_crate),
            "{} dependencies differ from its Cargo.toml",
            publish_crate.name
        );
    }
}

#[test]
fn every_crate_is_published_after_its_manifest_dependencies() {
    for (index, publish_crate) in PUBLISH_CRATES.iter().enumerate() {
        for dependency in manifest_workspace_dependencies(publish_crate) {
            assert!(
                PUBLISH_CRATES[..index]
                    .iter()
                    .any(|earlier| earlier.name == dependency),
                "{} must be published after {dependency}",
                publish_crate.name
            );
        }
    }
}

#[test]
fn every_crate_without_dependencies_is_verified_before_any_upload() {
    for publish_crate in PUBLISH_CRATES
        .iter()
        .filter(|publish_crate| publish_crate.dependencies.is_empty())
    {
        assert!(
            VERIFIED_PACKAGE_ARGS
                .windows(2)
                .any(|pair| pair == ["-p", publish_crate.name]),
            "{} is not in the pre-upload package verification",
            publish_crate.name
        );
    }
}
