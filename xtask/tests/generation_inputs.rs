//! Medium. Exercise the advisory input freeze with a real, locally built Wesley.
//! Retain while the generation-inputs recipe and its independent controls exist.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails loudly"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::OnceLock,
};

const SDL: &str = "# alpha\ntype Parcel { count: Int! }\n";
const REVISION: &str = "1234567890123456789012345678901234567890";
const XTASK: &str = env!("CARGO_BIN_EXE_xtask");

fn digest(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn compiler() -> &'static (PathBuf, String) {
    static TOOL: OnceLock<(PathBuf, String)> = OnceLock::new();
    TOOL.get_or_init(|| {
        let result = Command::new(XTASK)
            .arg("built-cli")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
            .env("CARGO_NET_OFFLINE", "true")
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        let path = PathBuf::from(String::from_utf8(result.stdout).unwrap().trim_end());
        let pin = digest(&fs::read(&path).unwrap());
        (path, pin)
    })
}

fn recipe() -> Value {
    json!({
        "root":"input.graphql",
        "documents":[{"path":"input.graphql","imports":[]}],
        "target":"le-binary-rust", "out":"product", "metadataOut":"meta.json"
    })
}

fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("source")).unwrap();
    fs::write(dir.path().join("source/input.graphql"), SDL).unwrap();
    fs::write(dir.path().join("Cargo.lock"), b"version = 4\n").unwrap();
    dir
}

fn invoke(dir: &Path, recipe: &[u8], pin: &str) -> Output {
    fs::write(dir.join("recipe.json"), recipe).unwrap();
    Command::new(XTASK)
        .env_clear()
        .env("WESLEY_CODEC_IMPORT", "undeclared")
        .current_dir(dir)
        .args(["generation-inputs", "source", "recipe.json"])
        .arg(&compiler().0)
        .args([pin, REVISION, "Cargo.lock", "."])
        .output()
        .unwrap()
}

fn freeze(dir: &Path, input: &Value) -> Value {
    let result = invoke(dir, &serde_json::to_vec(input).unwrap(), &compiler().1);
    assert!(
        result.status.success(),
        "expected input vector for {input}: {result:?}"
    );
    let vector: Value = serde_json::from_slice(&result.stdout).unwrap();
    // RFC 0002 §1. Compact, recursively key-sorted JSON and exactly one LF.
    let mut canonical = vector.clone();
    canonical.sort_all_objects();
    assert_eq!(result.stdout, format!("{canonical}\n").as_bytes());
    assert_eq!(vector["vectorVersion"], 1);
    assert!(!canonical.to_string().contains(&*dir.to_string_lossy()));
    assert_eq!(
        fs::read_dir(dir.join("source")).unwrap().count(),
        1 + usize::from(dir.join("source/α.graphql").exists())
    );
    assert_eq!(
        fs::read_dir(dir).unwrap().count(),
        3,
        "scratch and receipts escaped"
    );
    vector
}

#[test]
fn relocation_preserves_the_complete_vector_for_a_pinned_native_build() {
    // Specified and derived. Independently encoded [[path,text]] + LF, SHA-256.
    let a = fixture();
    let b = fixture();
    let first = freeze(a.path(), &recipe());
    assert_eq!(first, freeze(b.path(), &recipe()));
    assert_eq!(
        first["sdlDigest"],
        "40919e8947a45a9cadd2956e2e1e7065583da3c7e6ccc633f3dc1c4f4c3b0c3c"
    );
    let inputs = &first["inputs"];
    assert_eq!(inputs["generator"]["sha256"], compiler().1);
    assert_eq!(inputs["generator"]["revision"], REVISION);
    assert_eq!(inputs["generator"]["lockSha256"], digest(b"version = 4\n"));
    assert_eq!(inputs["emitter"]["name"], "wesley-emit-rust:le-binary");
    assert_eq!(inputs["emitter"]["sha256"], compiler().1);
    assert_eq!(
        inputs["documents"]["input.graphql"]["sha256"],
        digest(SDL.as_bytes())
    );
    assert_eq!(inputs["root"], "input.graphql");
    assert_eq!(inputs["mode"], "rust-native");
    assert_eq!(inputs["l1"]["version"], "1.2.0");
    assert_eq!(inputs["l1"]["sha256"].as_str().unwrap().len(), 64);
    assert_eq!(inputs["scalarMappings"]["sha256"], compiler().1);
    assert_eq!(inputs["templates"]["sha256"], compiler().1);
    fs::write(b.path().join("Cargo.lock"), b"version = 4\n# new pin\n").unwrap();
    let changed = freeze(b.path(), &recipe());
    assert_ne!(inputs["generator"], changed["inputs"]["generator"]);
    assert_eq!(first["files"], changed["files"]);
}

#[test]
fn imported_documents_are_lowered_once_and_bound_even_when_only_comments_change() {
    // Specified. Pair digest sorts paths by UTF-8, separate from dependency order.
    let dir = fixture();
    let path = dir.path().join("source/α.graphql");
    let mut graph = recipe();
    graph["documents"] = json!([
        {"path":"α.graphql","imports":[]},
        {"path":"input.graphql","imports":["α.graphql"]}
    ]);
    let one = freeze(dir.path(), &recipe());
    fs::write(&path, "# β\t\"\\\r\nscalar Custom\r").unwrap();
    let first = freeze(dir.path(), &graph);
    assert_eq!(
        first["sdlDigest"],
        "caa5a0fa35b81c283222e366c745e0ad78e70a6cfd7ffffcd14dc59d25d70420"
    );
    assert_eq!(
        first["inputs"]["documents"]["input.graphql"]["imports"],
        json!(["α.graphql"])
    );
    assert_ne!(one["inputs"]["l1"], first["inputs"]["l1"]);
    fs::write(&path, "# β\t\"\\\nscalar Custom\n").unwrap();
    graph["documents"].as_array_mut().unwrap().reverse();
    let lf = freeze(dir.path(), &graph);
    assert_eq!(first["sdlDigest"], lf["sdlDigest"]);
    assert_ne!(first["inputs"]["documents"], lf["inputs"]["documents"]);
    fs::write(&path, "# changed\nscalar Custom\n").unwrap();
    let changed = freeze(dir.path(), &graph);
    assert_ne!(lf["sdlDigest"], changed["sdlDigest"]);
    assert_eq!(lf["files"], changed["files"]);
}

#[test]
fn both_codec_imports_resolve_defaults_and_detect_option_only_drift() {
    // Relational. A changed import affects the product, never the registry metadata.
    let dir = fixture();
    for (target, default, other) in [
        ("le-binary-rust", "crate::codec", "crate::wire"),
        ("le-binary-typescript", "../../codec.js", "./wire.js"),
    ] {
        let mut input = recipe();
        input["target"] = json!(target);
        let base = freeze(dir.path(), &input);
        input["codecImport"] = json!(default);
        assert_eq!(base, freeze(dir.path(), &input), "{target}");
        assert_eq!(base["inputs"]["options"]["codecImport"], default);
        input["codecImport"] = json!(other);
        let changed = freeze(dir.path(), &input);
        assert_eq!(changed["inputs"]["options"]["codecImport"], other);
        assert_eq!(base["sdlDigest"], changed["sdlDigest"]);
        assert_ne!(
            base["files"]["product"]["sha256"],
            changed["files"]["product"]["sha256"]
        );
        assert_eq!(base["files"]["meta.json"], changed["files"]["meta.json"]);
    }
}

#[test]
fn metadata_destination_drift_is_visible_even_with_identical_emitted_bytes() {
    // Differential. Compare every observed digest with a direct native emission.
    for target in [
        "rust",
        "typescript",
        "le-binary-rust",
        "le-binary-typescript",
    ] {
        let dir = fixture();
        let mut input = recipe();
        input["target"] = json!(target);
        let first = freeze(dir.path(), &input);
        input["metadataOut"] = json!("aside/meta.json");
        let second = freeze(dir.path(), &input);
        assert_eq!(first["files"].as_object().unwrap().len(), 2);
        assert_eq!(first["inputs"]["options"]["metadataOut"], "meta.json");
        assert_eq!(
            second["inputs"]["options"]["metadataOut"],
            "aside/meta.json"
        );
        assert_eq!(first["files"]["product"], second["files"]["product"]);
        assert_eq!(
            first["files"]["meta.json"],
            second["files"]["aside/meta.json"]
        );
        let result = Command::new(&compiler().0)
            .env_clear()
            .current_dir(dir.path())
            .args([
                "emit",
                target,
                "--schema",
                "source/input.graphql",
                "--out",
                "product",
                "--metadata-out",
                "meta.json",
            ])
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        for name in ["product", "meta.json"] {
            assert_eq!(
                first["files"][name]["sha256"],
                digest(&fs::read(dir.path().join(name)).unwrap()),
                "{target} {name}"
            );
        }
    }
}

fn refused(result: &Output, reason: &str) {
    // Specified. No candidate bytes on failure, with a diagnosis of the violated rule.
    assert_eq!(result.status.code(), Some(2), "{reason}: {result:?}");
    assert!(result.stdout.is_empty(), "{reason}: {result:?}");
    assert!(
        String::from_utf8_lossy(&result.stderr).contains(reason),
        "expected {reason}: {result:?}"
    );
}

#[test]
fn the_declared_import_closure_must_match_the_read_set() {
    let dir = fixture();
    let mut input = recipe();
    for (documents, reason) in [
        (
            json!([{"path":"input.graphql","imports":["x"]}]),
            "undeclared document",
        ),
        (
            json!([{"path":"input.graphql","imports":["input.graphql"]}]),
            "cyclic import",
        ),
        (
            json!([{"path":"input.graphql","imports":[]},{"path":"x","imports":[]}]),
            "unreachable document",
        ),
        (
            json!([{"path":"input.graphql","imports":["x"]},{"path":"x","imports":[]}]),
            "cannot read document",
        ),
        (
            json!([{"path":"input.graphql","imports":[]},{"path":"input.graphql","imports":[]}]),
            "duplicate document",
        ),
        (
            json!([{"path":"../outside","imports":[]}]),
            "unsafe logical path",
        ),
    ] {
        input["documents"] = documents;
        refused(
            &invoke(
                dir.path(),
                &serde_json::to_vec(&input).unwrap(),
                &compiler().1,
            ),
            reason,
        );
    }
}

#[test]
fn the_recipe_excludes_ambient_inputs_and_unpinned_compilers() {
    let dir = fixture();
    let bytes = serde_json::to_vec(&recipe()).unwrap();
    refused(
        &invoke(dir.path(), &bytes, &"0".repeat(64)),
        "generator digest mismatch",
    );
    let mut extra = recipe();
    extra["environment"] = json!(["WESLEY_CODEC_IMPORT"]);
    refused(
        &invoke(
            dir.path(),
            &serde_json::to_vec(&extra).unwrap(),
            &compiler().1,
        ),
        "unknown field",
    );
    refused(
        &invoke(dir.path(), br#"{"root":"x","root":"y"}"#, &compiler().1),
        "duplicate field",
    );
    for bytes in [
        br#"["input.graphql",[{"path":"input.graphql","imports":[]}],"rust","out"]"#.as_slice(),
        br#"{"root":"input.graphql","documents":[["input.graphql",[]]],"target":"rust","out":"out"}"#,
    ] {
        refused(&invoke(dir.path(), bytes, &compiler().1), "expected object");
    }
}

#[test]
#[ignore = "WG01 review regression checkpoint"]
fn a_target_must_be_a_string_even_when_the_tag_names_a_known_generator() {
    let dir = fixture();
    let mut input = recipe();
    input["target"] = json!({"le-binary-rust": null});
    let result = invoke(
        dir.path(),
        &serde_json::to_vec(&input).unwrap(),
        &compiler().1,
    );
    refused(&result, "expected string for target");
}

#[test]
fn invalid_documents_never_yield_partial_vectors() {
    let dir = fixture();
    for (source, reason) in [
        (
            b"\xef\xbb\xbftype T { n: Int }".as_slice(),
            "byte order mark",
        ),
        (b"\xff", "UTF-8"),
        (b"type Parcel {", "Wesley refused"),
    ] {
        fs::write(dir.path().join("source/input.graphql"), source).unwrap();
        refused(
            &invoke(
                dir.path(),
                &serde_json::to_vec(&recipe()).unwrap(),
                &compiler().1,
            ),
            reason,
        );
    }
}

#[test]
fn optional_metadata_is_absent_from_the_inventory_when_omitted() {
    // Specified. Only requested files belong to the candidate set.
    let dir = fixture();
    let mut input = recipe();
    let both = freeze(dir.path(), &input);
    input.as_object_mut().unwrap().remove("metadataOut");
    let product = freeze(dir.path(), &input);
    assert_eq!(
        product["files"],
        json!({"product":both["files"]["product"]})
    );
    assert_ne!(product["inputs"]["options"], both["inputs"]["options"]);
}

#[cfg(unix)]
#[test]
fn a_logical_path_cannot_read_through_a_linked_directory() {
    // Specified. The root is independently supplied, even for a valid document.
    let dir = fixture();
    std::os::unix::fs::symlink(dir.path().join("source"), dir.path().join("source/link")).unwrap();
    let mut input = recipe();
    input["root"] = json!("link/input.graphql");
    input["documents"][0]["path"] = input["root"].clone();
    refused(
        &invoke(
            dir.path(),
            &serde_json::to_vec(&input).unwrap(),
            &compiler().1,
        ),
        "link",
    );
}

#[test]
fn a_recipe_cannot_redirect_generation_or_expand_the_supported_profile() {
    let dir = fixture();
    for (field, value, reason) in [
        ("out", "../product", "unsafe logical path"),
        ("metadataOut", "PRODUCT", "duplicate destination"),
        ("metadataOut", "product/meta.json", "duplicate destination"),
        ("codecImport", "/tmp/ambient.js", "codecImport"),
        ("codecImport", "C:/tmp/ambient.js", "codecImport"),
        ("target", "unknown", "unknown variant"),
        ("target", "typescript", "codecImport"),
        ("codecImport", "x\ry", "codecImport"),
    ] {
        let mut input = recipe();
        input["codecImport"] = json!("crate::codec");
        input[field] = json!(value);
        refused(
            &invoke(
                dir.path(),
                &serde_json::to_vec(&input).unwrap(),
                &compiler().1,
            ),
            reason,
        );
    }
    refused(
        &invoke(dir.path(), &vec![b' '; 65537], &compiler().1),
        "recipe exceeds",
    );
}
