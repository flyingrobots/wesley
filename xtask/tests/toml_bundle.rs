//! Medium, Unix. Exercise the real compiler, validator and generation verifier.
//! Oracle: RFC 0004 §2 for mapping, RFC 0002 §5 for two clean regenerations.
//! The two reviewed artifacts are class-5 byte witnesses only.
#![cfg(unix)]
#![allow(
    clippy::unwrap_used,
    reason = "fixture failures identify the missing precondition"
)]

#[path = "toml_bundle/diagnostics.rs"]
mod diagnostics;
#[path = "support/fixture_process.rs"]
mod fixture_process;

use fixture_process::{FixtureCommand, write_executable};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
    sync::OnceLock,
};

const XTASK: &str = env!("CARGO_BIN_EXE_xtask");
const SDL: &str = include_str!("toml_bundle/vendor.graphql");
const RECIPE: &str = include_str!("toml_bundle/recipe.json");
const SCHEMA: &str = "VendorManifest.toml.schema.json";
const TEMPLATE: &str = "VendorManifest.template.toml";
const REVISION: &str = "0123456789012345678901234567890123456789";

fn sha(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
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
            .fixture_output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let bytes = fs::read(String::from_utf8(out.stdout).unwrap().trim_end()).unwrap();
        let pin = sha(&bytes);
        (bytes, pin)
    })
}

struct Case(tempfile::TempDir);

impl Case {
    fn new(sdl: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        let cwd = root.path();
        for dir in ["trusted", "checkout/source", "scratch"] {
            fs::create_dir_all(cwd.join(dir)).unwrap();
        }
        for name in ["trusted/vendor.graphql", "checkout/source/vendor.graphql"] {
            fs::write(cwd.join(name), sdl).unwrap();
        }
        fs::write(cwd.join("recipe.json"), RECIPE).unwrap();
        fs::write(cwd.join("lock"), "version = 4\n").unwrap();
        let exe = cwd.join("wesley");
        let (bytes, _) = compiler();
        write_executable(&exe, bytes).unwrap();
        Self(root)
    }

    fn emit(&self) -> Output {
        Command::new(self.0.path().join("wesley"))
            .env_clear()
            .current_dir(self.0.path())
            .args([
                "emit",
                "toml",
                "--schema",
                "trusted/vendor.graphql",
                "--root",
                "VendorManifest",
                "--out",
                "checkout/generated",
            ])
            .fixture_output()
            .unwrap()
    }

    fn generated(&self) -> Value {
        let out = self.emit();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<Value> = String::from_utf8(out.stdout)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let [bootstrap, result, end] = lines.as_slice() else {
            panic!("unexpected emission {lines:?}")
        };
        assert_eq!(bootstrap["run"], end["run"]);
        assert_eq!(result["run"], end["run"]);
        assert_eq!(result["_schema"]["id"], "wesley.emit_toml.result");
        assert_eq!(end["status"], 0);
        result["value"].clone()
    }

    fn product(&self, name: &str) -> String {
        fs::read_to_string(self.0.path().join("checkout/generated").join(name)).unwrap()
    }

    fn check(&self) -> Output {
        Command::new(XTASK)
            .env_clear()
            .current_dir(self.0.path().join("checkout/generated"))
            .args(["toml-check", SCHEMA, TEMPLATE])
            .fixture_output()
            .unwrap()
    }

    fn freeze(&self) -> Output {
        Command::new(XTASK)
            .env_clear()
            .current_dir(self.0.path())
            .args([
                "generation-inputs",
                "trusted",
                "recipe.json",
                "wesley",
                &compiler().1,
                REVISION,
                "lock",
                "scratch",
            ])
            .fixture_output()
            .unwrap()
    }

    fn verify(&self, version: &str, tier: &str, code: i32) -> Value {
        let mut command = Command::new(XTASK);
        command.env_clear().current_dir(self.0.path()).args([
            "generation-verify",
            tier,
            "checkout",
            "trusted",
            "recipe.json",
            &compiler().1,
            version,
            REVISION,
            "lock",
        ]);
        if tier == "reproduce" {
            command.args(["wesley", "scratch"]);
        }
        let out = command.fixture_output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert_eq!(
            fs::read_dir(self.0.path().join("scratch")).unwrap().count(),
            0
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }
}

#[test]
fn clean_emissions_match_both_reviewed_products() {
    for sdl in [SDL.to_owned(), format!("# shifted source\n{SDL}")] {
        let case = Case::new(&sdl);
        let meta = case.generated();
        assert_eq!(meta["generator"], "wesley-emit-toml");
        assert_eq!(
            fs::read_dir(case.0.path().join("checkout/generated"))
                .unwrap()
                .count(),
            2
        );
        for name in [SCHEMA, TEMPLATE] {
            let actual = case.product(name);
            assert!(!actual.contains('\r') && actual.ends_with('\n') && !actual.ends_with("\n\n"));
            let golden = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/toml_bundle")
                .join(name);
            assert_eq!(actual, fs::read_to_string(golden).unwrap());
        }
        let check = case.check();
        assert!(check.status.success(), "{check:?}");
    }
}

#[test]
fn explicit_association_rejects_a_syntactically_valid_extra_package_key() {
    let case = Case::new(SDL);
    case.generated();
    let modified = case
        .product(TEMPLATE)
        .replace("[[packages]]", "[[packages]]\nextra = 1");
    let value: Value = toml::from_str(&modified).unwrap();
    assert_eq!(value.pointer("/packages/0/extra"), Some(&json!(1)));
    fs::write(
        case.0.path().join("checkout/generated").join(TEMPLATE),
        modified,
    )
    .unwrap();
    let check = case.check();
    assert_eq!(check.status.code(), Some(1), "{check:?}");
    let problem = String::from_utf8(check.stderr).unwrap();
    assert!(
        problem.contains("/packages/0") && problem.contains("additionalProperties"),
        "{problem}"
    );
}

#[test]
fn schema_closes_each_table_and_checks_present_values() {
    let case = Case::new(SDL);
    case.generated();
    let schema: Value = serde_json::from_str(&case.product(SCHEMA)).unwrap();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let validator = jsonschema::validator_for(&schema).unwrap();
    let mut sample: Value = toml::from_str(&case.product(TEMPLATE)).unwrap();
    validator.validate(&sample).unwrap();
    sample.as_object_mut().unwrap().remove("owner");
    sample["packages"][0]["counts"] = json!([i32::MIN, i32::MAX]);
    sample["tags"] = json!([]);
    validator.validate(&sample).unwrap();
    for (pointer, invalid) in [
        ("/tree_digest", json!("A".repeat(64))),
        ("/packages/0/counts", json!([2147483648_i64])),
        ("/packages/0/counts", json!([false])),
        ("/packages/0/path", json!("../file")),
        ("/packages/0/license", json!("UNREVIEWED")),
        ("/packages/0/contact", json!({"http_server":"a","x":1})),
        ("/packages/0/mirrors", json!([{"http_server":"a","x":1}])),
        ("/packages/0/enabled", Value::Null),
        ("/packages/0/published_on", json!("1/1/2000")),
    ] {
        let mut changed = sample.clone();
        *changed.pointer_mut(pointer).unwrap() = invalid;
        assert!(
            !validator.is_valid(&changed),
            "accepted {pointer}: {changed}"
        );
    }
    sample.as_object_mut().unwrap().remove("vendor-id");
    assert!(
        !validator.is_valid(&sample),
        "accepted missing required key"
    );
}

#[test]
fn repeated_sections_escape_overrides_and_description_lines() {
    let sdl = SDL.replace("Apache-2.0", r#"A\"\\\n\u007f"#);
    let case = Case::new(&sdl);
    case.generated();
    let starter = case.product(TEMPLATE);
    let value: Value = toml::from_str(&starter).unwrap();
    assert_eq!(value["packages"][0]["license"], "A\"\\\n\u{7f}");
    assert!(starter.contains("# [this is not a table]\n"), "{starter}");
    assert_eq!(starter.matches("# Package contact\n").count(), 3);
}

#[test]
fn declared_scalar_guidance_precedes_each_value_and_list() {
    let case = Case::new(
        r#""Use a real calendar day.\n[Calendar guidance.]"
        scalar IsoDate
        input VendorManifest {
            "First day."
            day: IsoDate!
            days: [IsoDate!]!
            label: String!
        }"#,
    );
    case.generated();
    let starter = case.product(TEMPLATE);
    let value: Value = toml::from_str(&starter).unwrap();
    assert_eq!(
        value,
        json!({"day":"2000-01-01","days":["2000-01-01"],"label":"example"})
    );
    let guidance = "# Use a real calendar day.\n# [Calendar guidance.]\n";
    assert_eq!(starter.matches(guidance).count(), 2, "{starter}");
    assert!(
        starter.contains(&format!("# First day.\n{guidance}day = ")),
        "{starter}"
    );
    assert!(
        starter.contains(&format!("{guidance}days = [")),
        "{starter}"
    );
    assert!(starter.contains("]\nlabel = \"example\"\n"), "{starter}");
}

#[test]
fn occupied_output_keeps_both_products() {
    let case = Case::new(SDL);
    case.generated();
    let original = [case.product(SCHEMA), case.product(TEMPLATE)];
    let refused = case.emit();
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("file.access"));
    assert_eq!(original, [case.product(SCHEMA), case.product(TEMPLATE)]);
}

#[test]
fn recursion_fails_before_creating_a_bundle() {
    let case = Case::new("type VendorManifest { nested: VendorManifest }");
    let refusal = case.emit();
    assert!(
        String::from_utf8_lossy(&refusal.stderr).contains("recursive table reference"),
        "{refusal:?}"
    );
    assert!(!refusal.status.success());
    assert!(!case.0.path().join("checkout/generated").exists());
}

#[test]
fn regeneration_checks_both_digests_against_the_compiler() {
    let case = Case::new(SDL);
    let frozen = case.freeze();
    assert!(frozen.status.success(), "{frozen:?}");
    let meta = case.generated();
    let version = meta["generatorVersion"].as_str().unwrap();
    let path = case.0.path().join("checkout/vector.json");
    fs::write(&path, &frozen.stdout).unwrap();
    let vector: Value = serde_json::from_slice(&frozen.stdout).unwrap();
    assert_eq!(vector["vectorVersion"], 2);
    assert_eq!(vector["inputs"]["profile"], "wesley.toml/v1");
    assert_eq!(vector["inputs"]["options"]["typeRoot"], "VendorManifest");
    let files: Value = [SCHEMA, TEMPLATE]
        .into_iter()
        .map(|name| (name.to_owned(), json!(sha(case.product(name).as_bytes()))))
        .collect::<serde_json::Map<_, _>>()
        .into();
    let expected = json!({"vectorSha256":sha(&frozen.stdout),"files":files});
    let clean = case.verify(version, "reproduce", 0);
    assert_eq!(clean["runs"], json!([expected, expected]));
    for name in [SCHEMA, TEMPLATE] {
        let file = case.0.path().join("checkout/generated").join(name);
        let original = fs::read(&file).unwrap();
        let mut changed = original.clone();
        changed.push(b' ');
        fs::write(&file, &changed).unwrap();
        let mut edited = vector.clone();
        edited["files"][name]["sha256"] = json!(sha(&changed));
        edited.sort_all_objects();
        fs::write(&path, format!("{edited}\n")).unwrap();
        assert_eq!(case.verify(version, "consistency", 0)["result"], "clean");
        let drift = case.verify(version, "reproduce", 1);
        assert_eq!(
            drift["differences"],
            json!([format!("generated/{name}"), "vector.json"])
        );
        fs::write(&file, original).unwrap();
    }
}

#[test]
fn a_toml_recipe_cannot_grant_output_ownership() {
    let case = Case::new(SDL);
    let destination = case.0.path().join("new-output");
    let out = Command::new(XTASK)
        .env_clear()
        .current_dir(case.0.path())
        .args([
            "generation-ownership",
            "trusted",
            "recipe.json",
            "wesley",
            &compiler().1,
            REVISION,
            "lock",
            "scratch",
            "new-output",
        ])
        .fixture_output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("ownership requires a native v1 vector"),
        "{out:?}"
    );
    assert!(!destination.exists());
    assert_eq!(
        fs::read_dir(case.0.path().join("scratch")).unwrap().count(),
        0
    );
}

#[test]
fn a_mixed_version_or_target_cannot_enter_verification() {
    let case = Case::new(SDL);
    let frozen = case.freeze();
    assert!(frozen.status.success(), "{frozen:?}");
    let vector: Value = serde_json::from_slice(&frozen.stdout).unwrap();
    let meta = case.generated();
    let version = meta["generatorVersion"].as_str().unwrap();
    for (pointer, wrong) in [
        ("/vectorVersion", json!(1)),
        ("/inputs/target", json!("rust")),
        ("/inputs/profile", json!("wesley-native/v1")),
        ("/inputs/options/typeRoot", json!("Package")),
        ("/inputs/options/templateOut", json!(SCHEMA)),
        ("/inputs/emitter/name", json!("wesley-emit-rust")),
    ] {
        let mut edited = vector.clone();
        *edited.pointer_mut(pointer).unwrap() = wrong;
        edited.sort_all_objects();
        fs::write(
            case.0.path().join("checkout/vector.json"),
            format!("{edited}\n"),
        )
        .unwrap();
        let output = Command::new(XTASK)
            .env_clear()
            .current_dir(case.0.path())
            .args([
                "generation-verify",
                "consistency",
                "checkout",
                "trusted",
                "recipe.json",
                &compiler().1,
                version,
                REVISION,
                "lock",
            ])
            .fixture_output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2), "{pointer}: {output:?}");
        assert!(output.stdout.is_empty(), "{pointer}: {output:?}");
    }
}

#[test]
fn repeated_descriptions_fail_at_the_rendered_byte_limit_before_output() {
    let children = (0..65)
        .map(|i| format!("c{i}: Child!"))
        .collect::<Vec<_>>()
        .join("\n");
    let description = "x".repeat(65_536);
    let case = Case::new(&format!(
        "type VendorManifest {{ {children} }} \"{description}\" type Child {{ a: Int }}"
    ));
    let refused = case.emit();
    assert!(
        String::from_utf8_lossy(&refused.stderr).contains("TOML product exceeds 4 MiB"),
        "{refused:?}"
    );
    assert!(!refused.status.success());
    assert!(!case.0.path().join("checkout/generated").exists());
}

// The schema layout uses one line per array of strings, including escaped values.
#[test]
fn empty_required_and_single_escaped_enum_arrays_are_inline() {
    let case = Case::new(
        r#"type VendorManifest { choice: Mode }
        enum Mode { FLAG @wes_toml(value: "a\"b") }"#,
    );
    case.generated();
    let schema = case.product(SCHEMA);
    let json: Value = serde_json::from_str(&schema).unwrap();
    assert_eq!(json["$defs"]["Mode"]["enum"], json!(["a\"b"]));
    assert_eq!(json["required"], json!([]));
    assert!(schema.contains(r#""enum": ["a\"b"]"#), "{schema}");
    assert!(schema.contains(r#""required": []"#), "{schema}");
}
