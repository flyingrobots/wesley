use super::*;

#[test]
fn root_package_json_version_mismatch_blocks_release_manifest_check() {
    let scratch = tempfile::tempdir().expect("create an owned test directory");
    let root = scratch.path();
    fs::write(
        root.join("package.json"),
        serde_json::json!({
            "name": "wesley",
            "version": "9.9.9",
            "private": true
        })
        .to_string(),
    )
    .expect("root package json should be written");

    for publish_crate in PUBLISH_CRATES {
        let crate_root = root.join(publish_crate.path);
        fs::create_dir_all(crate_root.join("src")).expect("crate src should be created");
        fs::write(crate_root.join("README.md"), "# Test crate\n")
            .expect("crate readme should be written");
        fs::write(crate_root.join("src/lib.rs"), "").expect("crate source should be written");

        let mut dependency_lines = String::new();
        for dependency in publish_crate.dependencies {
            dependency_lines.push_str(&format!(
                "{dependency} = {{ path = \"../{dependency}\", version = \"=1.2.3\" }}\n"
            ));
        }
        fs::write(
            crate_root.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{}\"\nversion = \"1.2.3\"\nedition = \"2021\"\nreadme = \"README.md\"\n\n[dependencies]\n{}",
                publish_crate.name, dependency_lines
            ),
        )
        .expect("crate manifest should be written");
    }

    let result = check_publish_manifest_versions_at(root, "1.2.3");

    match result {
        Err(Error::CheckFailed { check, failures }) => {
            assert_eq!(check, "release manifest versions");
            assert_eq!(
                failures,
                vec!["package.json version is `9.9.9`, expected `1.2.3`"]
            );
        }
        other => panic!("expected root package version failure, got {other:?}"),
    }
}

/// Failures `check_dependency_hygiene` reports for a `wesley-cli` manifest
/// with this body, when the release version is `1.2.3-alpha.2`.
fn dependency_hygiene_failures(manifest: &str) -> Vec<String> {
    let cli = PUBLISH_CRATES
        .iter()
        .find(|publish_crate| publish_crate.name == "wesley-cli")
        .expect("wesley-cli should be a published crate");
    let manifest: toml::Value = toml::from_str(manifest).expect("fixture manifest should parse");
    let mut failures = Vec::new();
    check_dependency_hygiene(
        cli,
        &manifest,
        "1.2.3-alpha.2",
        &["wesley-core"],
        &mut failures,
    );
    failures
}

/// The same, for a `wesley-core` path dependency with this requirement.
fn sibling_requirement_failures(requirement: &str) -> Vec<String> {
    dependency_hygiene_failures(&format!(
        "[dependencies]\nwesley-core = {{ path = \"../wesley-core\", version = \"{requirement}\" }}\n"
    ))
}

fn expects_exact_pin(failures: &[String]) -> bool {
    failures
        .iter()
        .any(|failure| failure.contains("expected `=1.2.3-alpha.2`"))
}

#[test]
fn sibling_requirement_pinned_exactly_passes() {
    assert_eq!(
        sibling_requirement_failures("=1.2.3-alpha.2"),
        Vec::<String>::new()
    );
}

#[test]
fn bare_sibling_requirement_is_refused_because_cargo_reads_it_as_caret() {
    // `"1.2.3-alpha.2"` admits `1.2.3-alpha.3` and `1.2.3`, so an unlocked
    // install of an older release can resolve newer siblings.
    let failures = sibling_requirement_failures("1.2.3-alpha.2");

    assert!(
        failures
            .iter()
            .any(|failure| failure.contains("expected `=1.2.3-alpha.2`")),
        "{failures:?}"
    );
}

#[test]
fn caret_sibling_requirement_is_refused() {
    let failures = sibling_requirement_failures("^1.2.3-alpha.2");

    assert!(
        failures
            .iter()
            .any(|failure| failure.contains("expected `=1.2.3-alpha.2`")),
        "{failures:?}"
    );
}

#[test]
fn shorthand_sibling_requirement_is_refused_too() {
    // `wesley-core = "1.2.3-alpha.2"` is valid Cargo and is the same caret
    // requirement; a check that reads only dependency tables never sees it.
    let cli = PUBLISH_CRATES
        .iter()
        .find(|publish_crate| publish_crate.name == "wesley-cli")
        .expect("wesley-cli should be a published crate");
    let manifest: toml::Value = toml::from_str("[dependencies]\nwesley-core = \"1.2.3-alpha.2\"\n")
        .expect("fixture manifest should parse");
    let mut failures = Vec::new();

    check_dependency_hygiene(
        cli,
        &manifest,
        "1.2.3-alpha.2",
        &["wesley-core"],
        &mut failures,
    );

    assert!(
        failures
            .iter()
            .any(|failure| failure.contains("expected `=1.2.3-alpha.2`")),
        "{failures:?}"
    );
}

#[test]
fn target_specific_sibling_requirement_is_refused() {
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let failures = dependency_hygiene_failures(&format!(
            "[target.'cfg(unix)'.{section}]\nwesley-core = {{ path = \"../wesley-core\", version = \"1.2.3-alpha.2\" }}\n"
        ));

        assert!(expects_exact_pin(&failures), "{section}: {failures:?}");
    }
}

#[test]
fn target_specific_sibling_pinned_exactly_passes() {
    let failures = dependency_hygiene_failures(
        "[target.'cfg(unix)'.dependencies]\nwesley-core = { path = \"../wesley-core\", version = \"=1.2.3-alpha.2\" }\n",
    );

    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn renamed_sibling_requirement_is_refused() {
    // The key is an alias; `package` names the crate Cargo resolves.
    let failures = dependency_hygiene_failures(
        "[dependencies]\ncore = { package = \"wesley-core\", version = \"1.2.3-alpha.2\" }\n",
    );

    assert!(expects_exact_pin(&failures), "{failures:?}");
}

#[test]
fn renamed_sibling_pinned_exactly_passes() {
    let failures = dependency_hygiene_failures(
        "[dependencies]\ncore = { package = \"wesley-core\", path = \"../wesley-core\", version = \"=1.2.3-alpha.2\" }\n",
    );

    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn a_dependency_that_only_shares_a_sibling_alias_is_not_a_sibling() {
    // `wesley-core` here is an alias for an unrelated registry crate.
    let failures = dependency_hygiene_failures(
        "[dependencies]\nwesley-core = { package = \"serde\", version = \"1\" }\n",
    );

    assert_eq!(failures, Vec::<String>::new());
}
