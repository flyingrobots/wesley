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

#[test]
fn every_crate_is_published_after_its_dependencies() {
    for (index, publish_crate) in PUBLISH_CRATES.iter().enumerate() {
        for dependency in publish_crate.dependencies {
            let position = PUBLISH_CRATES[..index]
                .iter()
                .position(|earlier| earlier.name == *dependency);
            assert!(
                position.is_some(),
                "{} must be published after {dependency}",
                publish_crate.name
            );
        }
    }
}
