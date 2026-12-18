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
                if PUBLISH_CRATES.iter().any(|other| other.name == name) && !found.contains(name) {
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
    let events = std::cell::RefCell::new(Vec::new());
    let result = crate::publish::execute_publish_sequence(
        crate::publish::PreUploadChecks::Run,
        || {
            crate::package_archives::run_release_artifact_check_with(|program, args| {
                events.borrow_mut().push((
                    program.to_owned(),
                    args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
                ));
                Ok(())
            })
        },
        |publish_crate| {
            events
                .borrow_mut()
                .push(("publish".to_owned(), vec![publish_crate.name.to_owned()]));
            Ok(())
        },
    );
    assert!(
        result.is_ok(),
        "publish sequence should succeed: {result:?}"
    );

    let events = events.into_inner();
    let first_publish = events
        .iter()
        .position(|(program, _)| program == "publish")
        .unwrap_or_else(|| panic!("expected publish events"));
    let package_step = events[..first_publish]
        .iter()
        .find(|(program, args)| {
            program == "cargo" && args.first().map(String::as_str) == Some("package")
        })
        .unwrap_or_else(|| panic!("expected cargo package verification before first publish"));

    for publish_crate in PUBLISH_CRATES
        .iter()
        .filter(|publish_crate| publish_crate.dependencies.is_empty())
    {
        assert!(
            package_step
                .1
                .windows(2)
                .any(|pair| pair[0] == "-p" && pair[1] == publish_crate.name),
            "{} was not packaged before the first publish: {:?}",
            publish_crate.name,
            package_step.1
        );
    }
}

#[test]
fn pre_upload_verification_failure_prevents_any_publication() {
    let mut published = Vec::new();
    let result = crate::publish::execute_publish_sequence(
        crate::publish::PreUploadChecks::Run,
        || {
            crate::package_archives::run_release_artifact_check_with(|program, args| {
                if program == "cargo" && args.first() == Some(&"package") {
                    return Err(crate::Error::CommandFailed {
                        command: "cargo package".to_owned(),
                        code: 101,
                    });
                }
                Ok(())
            })
        },
        |publish_crate| {
            published.push(publish_crate.name);
            Ok(())
        },
    );
    assert!(
        matches!(result, Err(crate::Error::CommandFailed { code: 101, .. })),
        "verification failure must abort publication: {result:?}"
    );
    assert!(
        published.is_empty(),
        "no crate may publish after verification fails, got {published:?}"
    );
}
