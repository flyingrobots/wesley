//! Advisory input vectors. Nothing from a recipe chooses an executable or a write path.

mod closure;
mod native;
#[cfg(unix)]
pub(crate) mod ownership;
mod recipe;

use crate::Error;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
};

const RECIPE_LIMIT: u64 = 65_536;
const LOCK_LIMIT: u64 = 8_388_608;

pub(super) fn run(args: &[OsString]) -> Result<(), Error> {
    let vector = Generation::parse(args)?.freeze()?;
    io::stdout()
        .lock()
        .write_all(&canonical_bytes(&vector)?)
        .map_err(|error| Error::with_source("cannot write input vector", error))
}

struct Generation<'a> {
    root: std::path::PathBuf,
    scratch: std::path::PathBuf,
    recipe: recipe::Recipe,
    executable: &'a Path,
    pin: &'a OsStr,
    revision: &'a OsStr,
    lock: &'a Path,
}

impl<'a> Generation<'a> {
    fn parse(args: &'a [OsString]) -> Result<Self, Error> {
        let [root, recipe, executable, pin, revision, lock, scratch] = args else {
            return Err(Error::Usage(
                "expected generation-inputs ROOT RECIPE WESLEY SHA256 REVISION LOCKFILE SCRATCH"
                    .into(),
            ));
        };
        let root = directory(Path::new(root))?;
        let scratch = directory(Path::new(scratch))?;
        if scratch.starts_with(&root) {
            return Err(Error::Usage(
                "scratch must be outside the source root".into(),
            ));
        }
        let recipe = recipe::Recipe::parse(&read(Path::new(recipe), RECIPE_LIMIT, "recipe")?)?;
        Ok(Self {
            root,
            scratch,
            recipe,
            executable: Path::new(executable),
            pin,
            revision,
            lock: Path::new(lock),
        })
    }

    fn freeze(&self) -> Result<Value, Error> {
        Ok(self.capture()?.vector)
    }

    fn capture(&self) -> Result<native::Emission, Error> {
        let closure = closure::capture(&self.root, &self.recipe)?;
        let generator = native::Generator::pinned(
            self.executable,
            hex_id(self.pin, 64, "generator SHA-256")?,
            hex_id(self.revision, 40, "build revision")?,
            sha256(&read(self.lock, LOCK_LIMIT, "lockfile")?),
        )?;
        let staging = tempfile::tempdir_in(&self.scratch)
            .map_err(|error| Error::with_source("cannot create scratch directory", error))?;
        let result = generator.observe(staging.path(), &self.recipe, &closure);
        staging
            .close()
            .map_err(|error| Error::with_source("cannot remove scratch directory", error))?;
        let mut emission = result?;
        // Independent of serde_json's map backing and the workspace's feature selection.
        emission.vector.sort_all_objects();
        Ok(emission)
    }
}

fn directory(path: &Path) -> Result<std::path::PathBuf, Error> {
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir()) {
        return Err(Error::Usage(format!(
            "expected a directory without a link at {}",
            path.display()
        )));
    }
    fs::canonicalize(path).map_err(|error| Error::with_source("cannot resolve directory", error))
}

fn hex_id<'a>(value: &'a OsStr, len: usize, label: &str) -> Result<&'a str, Error> {
    value
        .to_str()
        .filter(|text| {
            text.len() == len
                && text
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        })
        .ok_or_else(|| Error::Usage(format!("expected {len} lowercase hex digits for {label}")))
}

fn read(path: &Path, limit: u64, label: &str) -> Result<Vec<u8>, Error> {
    let failure = || Error::Usage(format!("cannot read {label} at {}", path.display()));
    if !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file()) {
        return Err(failure());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| failure())?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| failure())?;
    if !u64::try_from(bytes.len()).is_ok_and(|len| len <= limit) {
        return Err(Error::Usage(format!("{label} exceeds {limit} bytes")));
    }
    Ok(bytes)
}

// Only arrays of pairs of strings and sorted vectors of strings/integers cross here.
// JSON strings use minimal escapes. The final LF participates in the pair digest.
fn canonical_bytes(value: &Value) -> Result<Vec<u8>, Error> {
    let mut bytes = serde_json::to_vec(value)
        .map_err(|error| Error::with_source("cannot encode generation inputs", error))?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn sha256(bytes: &[u8]) -> String {
    lowercase_hex(&Sha256::digest(bytes))
}

fn lowercase_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| {
            [byte >> 4, byte & 15]
                .map(|digit| char::from_digit(u32::from(digit), 16).unwrap_or('0'))
        })
        .collect()
}
