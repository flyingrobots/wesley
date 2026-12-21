//! Tests for staged artifact SHA-256 and symlink-escape verification.
//!
//! Oracle: `docs/adr/ADR-0005-project-manifest-target-binding.md` Stage 4
//! fail-closed invariants and `test/fixtures/external-targets/hello-wesley-target`.

use crate::schema_oracle::{read_repo_text, repo_root};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use tempfile::tempdir;
use wesley_bin::target_protocol::{
    TargetProtocolError, parse_and_validate_artifact_manifest, verify_staged_artifact,
    verify_staged_manifest,
};

fn sha256_prefixed(bytes: &[u8]) -> String {
    format!("sha256:{}", hex::encode(Sha256::digest(bytes)))
}

#[test]
fn hello_fixture_staged_artifact_verifies_sha256() {
    let fixture = "test/fixtures/external-targets/hello-wesley-target";
    let raw_manifest = read_repo_text(&format!("{fixture}/artifact-manifest.json"));
    let manifest =
        parse_and_validate_artifact_manifest(&raw_manifest, &["generated/hello".to_owned()])
            .expect("hello artifact manifest should validate");

    let staging_root = repo_root().join(fixture).join("artifacts");
    let verified = verify_staged_manifest(&staging_root, &manifest)
        .expect("hello fixture artifact should verify against sha256");

    assert_eq!(verified.len(), 1);
    assert_eq!(verified[0].artifact_path(), "generated/hello/model.txt");
    assert_eq!(verified[0].sha256(), manifest.items()[0].sha256());
    assert!(verified[0].size_bytes() > 0);
}

#[test]
fn staged_artifact_digest_mismatch_is_rejected() {
    let staging = tempdir().expect("staging tempdir");
    let file_path = staging.path().join("generated/hello/model.txt");
    fs::create_dir_all(file_path.parent().expect("parent")).expect("create dirs");
    fs::write(&file_path, b"actual bytes").expect("write staged file");

    let wrong_digest = sha256_prefixed(b"expected bytes");
    let actual_digest = sha256_prefixed(b"actual bytes");
    let manifest_json = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/model.txt",
                "kind": "text",
                "sha256": wrong_digest
            }
        ]
    })
    .to_string();
    let manifest =
        parse_and_validate_artifact_manifest(&manifest_json, &["generated/hello".to_owned()])
            .expect("manifest should parse");

    let result = verify_staged_artifact(staging.path(), &manifest.items()[0]);
    assert!(matches!(
        result,
        Err(TargetProtocolError::ArtifactDigestMismatch {
            ref artifact_path,
            ref expected,
            ref actual,
        }) if artifact_path == "generated/hello/model.txt"
            && expected == &wrong_digest
            && actual == &actual_digest
    ));
}

#[test]
fn missing_staged_artifact_is_rejected() {
    let staging = tempdir().expect("staging tempdir");
    let manifest_json = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/missing.txt",
                "kind": "text",
                "sha256": sha256_prefixed(b"missing")
            }
        ]
    })
    .to_string();
    let manifest =
        parse_and_validate_artifact_manifest(&manifest_json, &["generated/hello".to_owned()])
            .expect("manifest should parse");

    let result = verify_staged_artifact(staging.path(), &manifest.items()[0]);
    assert!(matches!(
        result,
        Err(TargetProtocolError::StagedArtifactMissing { ref artifact_path })
            if artifact_path == "generated/hello/missing.txt"
    ));
}

#[test]
fn directory_at_staged_artifact_path_is_rejected() {
    let staging = tempdir().expect("staging tempdir");
    fs::create_dir_all(staging.path().join("generated/hello/not-a-file")).expect("create dir");

    let manifest_json = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/not-a-file",
                "kind": "text",
                "sha256": sha256_prefixed(b"")
            }
        ]
    })
    .to_string();
    let manifest =
        parse_and_validate_artifact_manifest(&manifest_json, &["generated/hello".to_owned()])
            .expect("manifest should parse");

    let result = verify_staged_artifact(staging.path(), &manifest.items()[0]);
    assert!(matches!(
        result,
        Err(TargetProtocolError::StagedArtifactNotRegularFile { ref artifact_path })
            if artifact_path == "generated/hello/not-a-file"
    ));
}

#[cfg(unix)]
#[test]
fn symlink_file_escaping_staging_root_is_rejected() {
    use std::os::unix::fs::symlink;

    let outside = tempdir().expect("outside tempdir");
    let secret = outside.path().join("secret.txt");
    fs::write(&secret, b"secret data").expect("write outside secret");

    let staging = tempdir().expect("staging tempdir");
    let staged_dir = staging.path().join("generated/hello");
    fs::create_dir_all(&staged_dir).expect("create staged dir");
    symlink(&secret, staged_dir.join("escape.txt")).expect("create escaping symlink");

    let manifest_json = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/escape.txt",
                "kind": "text",
                "sha256": sha256_prefixed(b"secret data")
            }
        ]
    })
    .to_string();
    let manifest =
        parse_and_validate_artifact_manifest(&manifest_json, &["generated/hello".to_owned()])
            .expect("manifest should parse");

    let result = verify_staged_artifact(staging.path(), &manifest.items()[0]);
    assert!(matches!(
        result,
        Err(TargetProtocolError::StagedArtifactSymlinkEscape { ref artifact_path })
            if artifact_path == "generated/hello/escape.txt"
    ));
}

#[cfg(unix)]
#[test]
fn symlink_directory_escaping_staging_root_is_rejected() {
    use std::os::unix::fs::symlink;

    let outside = tempdir().expect("outside tempdir");
    let secret = outside.path().join("model.txt");
    fs::write(&secret, b"outside dir data").expect("write outside file");

    let staging = tempdir().expect("staging tempdir");
    let generated_dir = staging.path().join("generated");
    fs::create_dir_all(&generated_dir).expect("create generated dir");
    symlink(outside.path(), generated_dir.join("hello")).expect("create escaping dir symlink");

    let manifest_json = json!({
        "apiVersion": "wesley.target-artifact-manifest/v1",
        "items": [
            {
                "path": "generated/hello/model.txt",
                "kind": "text",
                "sha256": sha256_prefixed(b"outside dir data")
            }
        ]
    })
    .to_string();
    let manifest =
        parse_and_validate_artifact_manifest(&manifest_json, &["generated/hello".to_owned()])
            .expect("manifest should parse");

    let result = verify_staged_artifact(staging.path(), &manifest.items()[0]);
    assert!(matches!(
        result,
        Err(TargetProtocolError::StagedArtifactSymlinkEscape { ref artifact_path })
            if artifact_path == "generated/hello/model.txt"
    ));
}
