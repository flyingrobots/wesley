//! Run only the pinned native compiler, then check its receipt observations before reporting.

use super::{closure::Closure, lowercase_hex, read, recipe::Recipe, sha256};
use crate::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const PRODUCT_LIMIT: u64 = 32 * 1024 * 1024;
const SOURCE: &str = "input.graphql";

pub(super) struct Emission {
    pub(super) vector: Value,
    #[cfg(unix)]
    pub(super) product: Vec<u8>,
    #[cfg(unix)]
    pub(super) metadata: Vec<u8>,
}

pub(super) struct Generator<'a> {
    executable: PathBuf,
    pin: &'a str,
    revision: &'a str,
    lock_sha256: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Metadata {
    schema_hash: String,
    schema_hash_qualified: String,
    generator: String,
    generator_version: String,
    execution_mode: String,
}

pub(super) fn check_binary(path: &Path, pin: &str) -> Result<(), Error> {
    let file =
        File::open(path).map_err(|error| Error::with_source("cannot open generator", error))?;
    let mut hash = Sha256::new();
    let mut reader = BufReader::new(file);
    loop {
        let block = reader
            .fill_buf()
            .map_err(|error| Error::with_source("cannot hash generator", error))?;
        if block.is_empty() {
            break;
        }
        hash.update(block);
        let count = block.len();
        reader.consume(count);
    }
    if lowercase_hex(&hash.finalize()) != pin {
        return Err(Error::Usage("generator digest mismatch".into()));
    }
    Ok(())
}

impl<'a> Generator<'a> {
    pub(super) fn pinned(
        executable: &Path,
        pin: &'a str,
        revision: &'a str,
        lock_sha256: String,
    ) -> Result<Self, Error> {
        let executable = fs::canonicalize(executable)
            .map_err(|error| Error::with_source("cannot resolve generator", error))?;
        if !executable.is_file() {
            return Err(Error::Usage("expected generator file".into()));
        }
        check_binary(&executable, pin)?;
        Ok(Self {
            executable,
            pin,
            revision,
            lock_sha256,
        })
    }

    fn execute(&self, cwd: &Path, args: &[&str], stdout: Stdio) -> Result<(), Error> {
        let status = Command::new(&self.executable)
            .current_dir(cwd)
            .env_clear()
            .args(args)
            .args(["--schema", SOURCE, "--human"])
            .stdin(Stdio::null())
            .stdout(stdout)
            .stderr(Stdio::null())
            .status()
            .map_err(|error| Error::with_source("cannot launch Wesley", error))?;
        if !status.success() {
            return Err(Error::Usage(format!(
                "Wesley refused {} ({status})",
                args.join(" ")
            )));
        }
        Ok(())
    }

    pub(super) fn observe(
        &self,
        cwd: &Path,
        recipe: &Recipe,
        source: &Closure,
    ) -> Result<Emission, Error> {
        let mut input = File::create_new(cwd.join(SOURCE))
            .map_err(|error| Error::with_source("cannot create captured SDL", error))?;
        input
            .write_all(source.sdl.as_bytes())
            .map_err(|error| Error::with_source("cannot stage captured SDL", error))?;
        drop(input);
        let l1 = File::create_new(cwd.join("l1.json"))
            .map_err(|error| Error::with_source("cannot create L1 file", error))?;
        self.execute(cwd, &["schema", "lower", "--json"], l1.into())?;
        let merged = sha256(source.sdl.as_bytes());
        let compiler_version = receipt(cwd, "schema lower", &merged)?;
        let target = recipe.target.command();
        self.emit(cwd, recipe)?;
        let emitter_version = receipt(cwd, &format!("emit {target}"), &merged)?;
        check_binary(&self.executable, self.pin)?;
        let observations = Observations::collect(cwd, recipe)?;
        if compiler_version != emitter_version
            || observations.meta.generator_version != compiler_version
        {
            return Err(Error::Usage("generator versions disagree".into()));
        }
        Ok(Emission {
            vector: self.vector(recipe, source, &observations, &merged),
            #[cfg(unix)]
            product: observations.product,
            #[cfg(unix)]
            metadata: observations.metadata,
        })
    }

    fn emit(&self, cwd: &Path, recipe: &Recipe) -> Result<(), Error> {
        if let Some((root, _)) = recipe.toml() {
            // The TOML command prints its metadata object in human mode.
            let meta = File::create_new(cwd.join("metadata"))
                .map_err(|e| Error::with_source("cannot reserve TOML metadata", e))?;
            return self.execute(
                cwd,
                &["emit", "toml", "--root", root, "--out", "bundle"],
                meta.into(),
            );
        }
        let mut args = vec![
            "emit",
            recipe.target.command(),
            "--out",
            "product",
            "--metadata-out",
            "metadata",
        ];
        if let Some(import) = recipe.codec_import() {
            args.extend(["--codec-import", import]);
        }
        self.execute(cwd, &args, Stdio::null())
    }

    fn vector(
        &self,
        recipe: &Recipe,
        source: &Closure,
        observed: &Observations,
        merged: &str,
    ) -> Value {
        let compiled = json!({"kind":"compiled-in", "sha256":self.pin});
        let meta = &observed.meta;
        let (version, profile) = if recipe.toml().is_some() {
            (2, "wesley.toml/v1")
        } else {
            (1, "wesley-native/v1")
        };
        json!({
            "vectorVersion": version,
            "sdlDigest": source.digest,
            "files": observed.files,
            "inputs": {
                "root": recipe.root, "documents": source.documents, "mergedSha256": merged,
                "generator": {
                    "name":"wesley", "version":meta.generator_version, "sha256":self.pin,
                    "revision":self.revision, "lockSha256":self.lock_sha256
                },
                "emitter": {
                    "name":meta.generator, "version":meta.generator_version, "sha256":self.pin
                },
                "target":recipe.target.command(), "options":recipe.options(), "mode":meta.execution_mode,
                "profile":profile, "l1":observed.l1, "registryHash":meta.schema_hash,
                "scalarMappings":compiled, "templates":compiled, "transforms":[]
            }
        })
    }
}

struct Observations {
    #[cfg(unix)]
    product: Vec<u8>,
    #[cfg(unix)]
    metadata: Vec<u8>,
    l1: Value,
    files: Value,
    meta: Metadata,
}

impl Observations {
    fn collect(cwd: &Path, recipe: &Recipe) -> Result<Self, Error> {
        let ir = read(&cwd.join("l1.json"), PRODUCT_LIMIT, "L1")?;
        let shape: Value = serde_json::from_slice(&ir)
            .map_err(|error| Error::with_source("invalid L1 JSON", error))?;
        let Some(version) = shape.get("version").and_then(Value::as_str) else {
            return Err(Error::Usage("missing L1 version".into()));
        };
        let product = read(&cwd.join(recipe.primary_path()), PRODUCT_LIMIT, "product")?;
        let metadata = read(&cwd.join("metadata"), 65_536, "metadata")?;
        let meta: Metadata = serde_json::from_slice(&metadata)
            .map_err(|error| Error::with_source("invalid native metadata", error))?;
        if meta.execution_mode != "rust-native"
            || meta.schema_hash_qualified != format!("sha256:{}", meta.schema_hash)
            || std::str::from_utf8(&product).is_err()
            || product.contains(&b'\r')
        {
            return Err(Error::Usage("invalid native emission".into()));
        }
        let target = recipe.target.command();
        let mut files = serde_json::Map::new();
        files.insert(
            recipe.out.clone(),
            json!({"target":target,"sha256":sha256(&product)}),
        );
        if let Some(path) = &recipe.metadata_out {
            files.insert(
                path.clone(),
                json!({"target":target,"sha256":sha256(&metadata)}),
            );
        }
        if let Some((_, template)) = recipe.toml() {
            let starter = read(
                &cwd.join("bundle").join(template),
                4_194_304,
                "TOML starter",
            )?;
            if meta.generator != "wesley-emit-toml"
                || !valid_toml_product(&product)
                || !valid_toml_product(&starter)
            {
                return Err(Error::Usage("invalid TOML emission".into()));
            }
            files.insert(
                template.to_owned(),
                json!({"target":target, "sha256":sha256(&starter)}),
            );
        }
        Ok(Self {
            l1: json!({"version":version,"sha256":sha256(&ir),"format":"schema lower --json --human"}),
            files: Value::Object(files),
            #[cfg(unix)]
            product,
            #[cfg(unix)]
            metadata,
            meta,
        })
    }
}

fn valid_toml_product(bytes: &[u8]) -> bool {
    bytes.len() <= 4_194_304
        && bytes.len() > 1
        && bytes.ends_with(b"\n")
        && !bytes.ends_with(b"\n\n")
        && !bytes.contains(&b'\r')
        && std::str::from_utf8(bytes).is_ok()
}

fn receipt(cwd: &Path, command: &str, merged: &str) -> Result<String, Error> {
    let entries = fs::read_dir(cwd.join(".parley-vous/receipts"))
        .map_err(|error| Error::with_source("cannot read receipts", error))?;
    let mut version = None;
    let mut expect_lower = command != "schema lower";
    for entry in entries {
        let file = entry.map_err(|error| Error::with_source("cannot read receipt", error))?;
        let bytes = read(&file.path(), PRODUCT_LIMIT, "receipt")?;
        let mut lines = bytes
            .strip_suffix(b"\n")
            .unwrap_or(&bytes)
            .split(|byte| *byte == b'\n');
        let missing = || Error::Usage("incomplete Wesley receipt".into());
        let head = frame(lines.next().ok_or_else(missing)?)?;
        if expect_lower && head["resolved"]["command"] == "schema lower" {
            expect_lower = false;
            continue;
        }
        if head["resolved"]["command"] != command {
            return Err(Error::Usage("unexpected generator receipt".into()));
        }
        let inputs = frame(lines.next().ok_or_else(missing)?)?;
        let mut end = frame(lines.next().ok_or_else(missing)?)?;
        if end["event"] == "result" && end["run"] == head["run"] {
            end = frame(lines.next().ok_or_else(missing)?)?;
        }
        if version.is_some()
            || head["tool"] != "wesley"
            || head["event"] != "receipt.head"
            || !head["run"].is_string()
            || inputs["run"] != head["run"]
            || inputs["event"] != "receipt.inputs"
            || inputs["inputs"] != json!([{"role":"schema", "path":SOURCE, "sha256":merged}])
            || end["run"] != head["run"]
            || end["event"] != "end"
            || end["status"] != 0
            || lines.next().is_some()
        {
            return Err(Error::Usage(format!(
                "unexpected input receipt for {command}"
            )));
        }
        version = head["v"].as_str().map(str::to_owned);
    }
    if expect_lower {
        return Err(Error::Usage("missing prior lowering receipt".into()));
    }
    version.ok_or_else(|| Error::Usage(format!("missing receipt for {command}")))
}

fn frame(line: &[u8]) -> Result<Value, Error> {
    serde_json::from_slice(line).map_err(|error| Error::with_source("invalid receipt frame", error))
}
