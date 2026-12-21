//! Medium, Unix. Retain while the WG05 native experiment is available.
//! Oracle: RFC 0002 §5. A direct emission supplies disk bytes, the pinned
//! generator supplies two independent observations, and a separate walk
//! compares every checkout entry across successful and failed invocations.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test setup fails loudly"
)]

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    os::unix::fs::{MetadataExt, PermissionsExt, symlink},
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const REVISION: &str = "0123456789012345678901234567890123456789";
const PRODUCT: &str = "generated/src/parcel.rs";
const META: &str = "generated/meta.json";
const VECTOR: &str = "vector.json";

fn digest(bytes: &[u8]) -> String {
    let mut hex = String::new();
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn compiler() -> &'static (Vec<u8>, String) {
    static WESLEY: OnceLock<(Vec<u8>, String)> = OnceLock::new();
    WESLEY.get_or_init(|| {
        let out = Command::new(XTASK)
            .arg("built-cli")
            .env("CARGO_NET_OFFLINE", "true")
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let path = PathBuf::from(String::from_utf8(out.stdout).unwrap().trim_end());
        let bytes = fs::read(path).unwrap();
        let pin = digest(&bytes);
        (bytes, pin)
    })
}

#[derive(Debug, PartialEq, Eq)]
struct Entry {
    identity: (u64, u64),
    mode: u32,
    change: (i64, i64),
    bytes: Option<Vec<u8>>,
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Entry> {
    let mut result = BTreeMap::new();
    let mut pending = vec![root.to_owned()];
    while let Some(path) = pending.pop() {
        let file = path.symlink_metadata().unwrap();
        if file.is_dir() {
            pending.extend(fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
        }
        result.insert(
            path.clone(),
            Entry {
                identity: (file.dev(), file.ino()),
                mode: file.mode(),
                change: (file.ctime(), file.ctime_nsec()),
                bytes: file.is_file().then(|| fs::read(path).unwrap()),
            },
        );
    }
    result
}

struct Case {
    root: tempfile::TempDir,
    checkout: PathBuf,
    version: String,
}

impl Case {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let cwd = root.path();
        let checkout = cwd.join("checkout");
        for dir in [
            "scratch",
            "trusted",
            "checkout/source",
            "checkout/generated/src",
            "checkout/.parley-vous/receipts",
            "checkout/untracked/empty",
        ] {
            fs::create_dir_all(cwd.join(dir)).unwrap();
        }
        fs::write(checkout.join(".parley-vous/.gitignore"), "*\n").unwrap();
        fs::write(checkout.join("untracked/note"), "keep").unwrap();
        for dir in ["trusted", "checkout/source"] {
            fs::write(
                cwd.join(dir).join("parcel.graphql"),
                "type Parcel { count: Int! }\n",
            )
            .unwrap();
        }
        let recipe = json!({"root":"parcel.graphql","documents":[{"path":"parcel.graphql","imports":[]}],
            "target":"rust","out":"src/parcel.rs","metadataOut":"meta.json"});
        fs::write(cwd.join("recipe.json"), recipe.to_string()).unwrap();
        fs::write(cwd.join("lock"), "version = 4\n").unwrap();
        // Parallel test processes can relink Cargo's shared binary during a
        // replay. Give each fixture its own copy of the pinned bytes.
        let (bytes, pin) = compiler();
        let exe = cwd.join("wesley");
        fs::write(&exe, bytes).unwrap();
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o700)).unwrap();
        let version = Self::emit(cwd);
        let frozen = Command::new(XTASK)
            .current_dir(cwd)
            .env_clear()
            .args(["generation-inputs", "trusted", "recipe.json"])
            .arg(exe)
            .args([pin, REVISION, "lock", "scratch"])
            .output()
            .unwrap();
        assert!(frozen.status.success(), "{frozen:?}");
        fs::write(checkout.join(VECTOR), frozen.stdout).unwrap();
        Self {
            root,
            checkout,
            version,
        }
    }

    fn emit(cwd: &Path) -> String {
        let emit = Command::new(cwd.join("wesley"))
            .current_dir(cwd)
            .env_clear()
            .args([
                "emit",
                "rust",
                "--schema",
                "trusted/parcel.graphql",
                "--out",
                "checkout/generated/src/parcel.rs",
                "--metadata-out",
                "checkout/generated/meta.json",
                "--human",
            ])
            .output()
            .unwrap();
        assert!(emit.status.success(), "{emit:?}");
        let meta: Value =
            serde_json::from_slice(&fs::read(cwd.join("checkout").join(META)).unwrap()).unwrap();
        meta["generatorVersion"].as_str().unwrap().to_owned()
    }

    fn edit(&self, edit: impl FnOnce(&mut Value)) {
        let path = self.checkout.join(VECTOR);
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        edit(&mut value);
        value.sort_all_objects();
        fs::write(path, format!("{value}\n")).unwrap();
    }

    fn invoke(&self, tier: &str, pin: &str, tail: &[&Path]) -> Output {
        let before = snapshot(&self.checkout);
        assert!(before.contains_key(&self.checkout.join("untracked/empty")));
        let out = Command::new(XTASK)
            .current_dir(self.root.path())
            .env_clear()
            .args([
                "generation-verify",
                tier,
                "checkout",
                "trusted",
                "recipe.json",
                pin,
                &self.version,
                REVISION,
                "lock",
            ])
            .args(tail)
            .output()
            .unwrap();
        assert_eq!(
            before,
            snapshot(&self.checkout),
            "{tier} changed the checkout"
        );
        assert_eq!(
            fs::read_dir(self.root.path().join("scratch"))
                .unwrap()
                .count(),
            0
        );
        eprintln!(
            "{tier}: {} entries unchanged, {:?}, {}{}",
            before.len(),
            out.status.code(),
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn check(&self) -> Output {
        self.invoke("consistency", &compiler().1, &[])
    }

    fn reproduce(&self) -> Output {
        self.invoke(
            "reproduce",
            &compiler().1,
            &[Path::new("wesley"), Path::new("scratch")],
        )
    }

    fn perturb_generator(&self, body: &str) -> Output {
        // Fault injection around the real compiler. The private roots must
        // coexist. The second emitter can see the first only via this probe.
        let probe = self.root.path().join("probe");
        symlink("wesley", self.root.path().join("real")).unwrap();
        let script = format!("#!/bin/bash\nset -euo pipefail\n../../real \"$@\"\n{body}\n");
        fs::write(&probe, &script).unwrap();
        fs::set_permissions(&probe, fs::Permissions::from_mode(0o700)).unwrap();
        let pin = digest(script.as_bytes());
        self.edit(|vector| {
            for field in ["generator", "emitter", "scalarMappings", "templates"] {
                vector["inputs"][field]["sha256"] = json!(pin);
            }
        });
        self.invoke("reproduce", &pin, &[&probe, Path::new("scratch")])
    }
}

fn report(out: Output, code: i32, outcome: &str) -> Value {
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let observed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(observed["result"], outcome);
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../schemas/xtask-generation-verification-v1.schema.json");
    let schema: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    jsonschema::validator_for(&schema)
        .unwrap()
        .validate(&observed)
        .unwrap();
    observed
}

fn refused(out: Output, reason: &str) {
    assert!(!out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(reason),
        "{out:?}"
    );
}

#[test]
fn relocated_checkouts_reproduce_the_complete_inventory_twice() {
    let first = Case::new();
    let other = Case::new();
    let result = report(first.reproduce(), 0, "clean");
    let expected = json!({
        "vectorSha256":digest(&fs::read(first.checkout.join(VECTOR)).unwrap()),
        "files":{"src/parcel.rs":digest(&fs::read(first.checkout.join(PRODUCT)).unwrap()),
                 "meta.json":digest(&fs::read(first.checkout.join(META)).unwrap())}
    });
    assert_eq!(result["runs"], json!([expected, expected]));
    assert_eq!(result, report(other.reproduce(), 0, "clean"));
}

#[test]
fn joint_product_and_digest_edit_passes_only_consistency() {
    for case in [Case::new(), Case::new()] {
        let path = case.checkout.join(PRODUCT);
        let original = fs::read(&path).unwrap();
        let mut changed = original.clone();
        *changed.first_mut().unwrap() ^= 1;
        fs::write(path, &changed).unwrap();
        case.edit(|v| v["files"]["src/parcel.rs"]["sha256"] = json!(digest(&changed)));
        let consistent = report(case.check(), 0, "clean");
        assert_eq!(consistent["runs"], json!([]));
        let independent = report(case.reproduce(), 1, "drift");
        assert_eq!(independent["differences"], json!([PRODUCT, VECTOR]));
        assert_eq!(independent["runs"].as_array().unwrap().len(), 2);
        assert_eq!(independent["runs"][0], independent["runs"][1]);
        assert_eq!(
            independent["runs"][0]["files"]["src/parcel.rs"],
            digest(&original)
        );
    }
}

#[test]
fn a_matching_candidate_cannot_hide_an_undeclared_metadata_file() {
    let case = Case::new();
    // Establish the product-only recipe independently of the candidate.
    let recipe = json!({"root":"parcel.graphql","documents":[{"path":"parcel.graphql","imports":[]}],
        "target":"rust","out":"src/parcel.rs"});
    fs::write(case.root.path().join("recipe.json"), recipe.to_string()).unwrap();
    let meta = case.root.path().join("observed.json");
    fs::rename(case.checkout.join(META), &meta).unwrap();
    case.edit(|v| {
        v["inputs"]["options"]["metadataOut"] = Value::Null;
        v["files"]
            .as_object_mut()
            .unwrap()
            .remove("meta.json")
            .unwrap();
    });
    for out in [case.check(), case.reproduce()] {
        assert_eq!(report(out, 0, "clean")["differences"], json!([]));
    }

    let extra = "generated/extra.json";
    let hash = digest(&fs::read(&meta).unwrap());
    fs::rename(meta, case.checkout.join(extra)).unwrap();
    case.edit(|v| {
        v["inputs"]["options"]["metadataOut"] = json!("extra.json");
        v["files"]["extra.json"] = json!({"target":"rust","sha256":hash});
    });
    for out in [case.check(), case.reproduce()] {
        assert_eq!(
            report(out, 1, "drift")["differences"],
            json!([extra, VECTOR])
        );
    }
}

#[test]
fn a_candidate_file_cannot_replace_a_required_parent_directory() {
    let case = Case::new();
    let parent = case.checkout.join("generated/src");
    let moved = case.checkout.join("untracked/src");
    fs::rename(&parent, &moved).unwrap();
    fs::rename(moved.join("parcel.rs"), parent).unwrap();
    case.edit(|v| {
        v["inputs"]["options"]["out"] = json!("src");
        let files = v["files"].as_object_mut().unwrap();
        let product = files.remove("src/parcel.rs").unwrap();
        files.insert("src".into(), product);
    });
    for out in [case.check(), case.reproduce()] {
        assert_eq!(
            report(out, 1, "drift")["differences"],
            json!(["generated/src", PRODUCT, VECTOR])
        );
    }
}

#[test]
fn malformed_generator_version_is_a_usage_error() {
    let mut case = Case::new();
    case.version = "oops".into();
    for out in [case.check(), case.reproduce()] {
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        refused(out, "invalid generator version pin");
    }
}

#[test]
fn consistency_checks_the_actual_metadata() {
    let case = Case::new();
    fs::write(case.checkout.join(META), "stale").unwrap();
    assert_eq!(
        report(case.check(), 1, "drift")["differences"],
        json!([META])
    );
}

#[test]
fn missing_files_and_undeclared_directories_change_the_inventory() {
    let case = Case::new();
    fs::rename(
        case.checkout.join(META),
        case.checkout.join("untracked/meta"),
    )
    .unwrap();
    fs::create_dir(case.checkout.join("generated/extra")).unwrap();
    assert_eq!(
        report(case.reproduce(), 1, "drift")["differences"],
        json!(["generated/extra", META])
    );
}

#[test]
fn raw_source_identity_matters_even_after_line_ending_normalization() {
    let case = Case::new();
    let source = "type Parcel { count: Int! }\r\n";
    fs::write(case.checkout.join("source/parcel.graphql"), source).unwrap();
    case.edit(|v| {
        v["inputs"]["documents"]["parcel.graphql"]["sha256"] = json!(digest(source.as_bytes()))
    });
    assert_eq!(
        report(case.check(), 1, "drift")["differences"],
        json!(["source/parcel.graphql", VECTOR])
    );
}

#[test]
fn reproducibility_checks_intrinsic_inputs_even_when_outputs_match() {
    let case = Case::new();
    case.edit(|v| v["inputs"]["l1"]["sha256"] = json!("0".repeat(64)));
    assert_eq!(
        report(case.reproduce(), 1, "drift")["differences"],
        json!([VECTOR])
    );
}

#[test]
fn duplicate_manifest_keys_fail_closed() {
    let case = Case::new();
    let path = case.checkout.join(VECTOR);
    let original = fs::read_to_string(&path).unwrap();
    fs::write(path, original.replacen('{', r#"{"vectorVersion":1,"#, 1)).unwrap();
    refused(case.check(), "noncanonical");
}

#[test]
fn links_inside_the_checkout_are_refused() {
    let case = Case::new();
    symlink("meta.json", case.checkout.join("generated/alias")).unwrap();
    refused(case.reproduce(), "link or special");
}

#[test]
fn a_missing_compiler_cannot_downgrade_verification() {
    let case = Case::new();
    refused(
        case.invoke(
            "reproduce",
            &compiler().1,
            &[Path::new("absent"), Path::new("scratch")],
        ),
        "generator",
    );
}

#[test]
fn the_observed_version_must_match_an_independent_pin() {
    let mut case = Case::new();
    case.version = "9.9.9".into();
    case.edit(|v| {
        v["inputs"]["generator"]["version"] = json!(case.version);
        v["inputs"]["emitter"]["version"] = json!(case.version);
    });
    refused(case.reproduce(), "generator version mismatch");
}

#[test]
fn scratch_inside_the_checkout_is_refused_before_receipt_reservation() {
    let case = Case::new();
    refused(
        case.invoke(
            "reproduce",
            &compiler().1,
            &[Path::new("wesley"), Path::new("checkout/untracked")],
        ),
        "separate",
    );
}

#[test]
fn a_second_run_difference_is_distinct_from_checkout_drift() {
    let case = Case::new();
    let result = case.perturb_generator(
        r#"if [[ "$1" == emit ]]; then
  if [[ -f ../../first ]]; then
    first=$(<../../first)
    [[ "$first" != "$PWD" && -f "$first/product" ]]
    printf 'x' >> product
  else
    printf '%s\n' "$PWD" > ../../first
  fi
fi"#,
    );
    assert_eq!(
        report(result, 1, "nondeterministic")["runs"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn undeclared_regeneration_outputs_stop_comparison() {
    let case = Case::new();
    refused(
        case.perturb_generator("printf 'unexpected' > extra"),
        "unexpected staging",
    );
}
