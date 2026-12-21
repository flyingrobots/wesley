//! Enumerate a frozen, quiescent snapshot. Never descend through links.
//! Ignore rules are exact root-relative paths supplied by the caller.

use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Read},
    path::Path,
};

const FILE_LIMIT: u64 = 1_048_576;

#[derive(Default)]
pub(super) struct Inventory {
    pub files: BTreeMap<String, Candidate>,
    pub skipped: BTreeMap<String, &'static str>,
    pub ignores: BTreeSet<String>,
    entries: usize,
}

pub(super) enum Candidate {
    Source,
    Ignored,
    Unsupported(&'static str),
}

pub(super) fn collect(root: &Path, ignored: &[String]) -> io::Result<Inventory> {
    if !root.symlink_metadata()?.is_dir() {
        return Err(io::Error::other("expected a real snapshot directory"));
    }
    let mut inventory = Inventory::default();
    for path in ignored {
        validate(path)?;
        inventory.ignores.insert(path.clone());
    }
    inventory.walk(root, "", 0)?;
    Ok(inventory)
}

impl Inventory {
    fn walk(&mut self, root: &Path, prefix: &str, depth: u8) -> io::Result<()> {
        if depth >= 64 {
            return Err(io::Error::other("snapshot exceeds 64 directory levels"));
        }
        for entry in fs::read_dir(root.join(prefix))? {
            let entry = entry?;
            self.entries = self.entries.saturating_add(1);
            if self.entries > 100_000 {
                return Err(io::Error::other("snapshot exceeds 100000 entries"));
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| io::Error::other("non-UTF-8 snapshot path"))?;
            validate(&name)?;
            let path = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                if name == ".git" {
                    self.skipped.insert(path, "metadata");
                } else if self.ignores.contains(&path) {
                    self.skipped.insert(path, "ignored");
                } else {
                    self.walk(root, &path, depth.saturating_add(1))?;
                }
            } else if path.ends_with(".rs") {
                self.candidate(path, kind);
            } else if kind.is_symlink() {
                self.skipped.insert(path, "link");
            }
        }
        Ok(())
    }

    fn candidate(&mut self, path: String, kind: fs::FileType) {
        let state = if self.ignores.contains(&path) {
            Candidate::Ignored
        } else if kind.is_symlink() {
            Candidate::Unsupported("link")
        } else if !kind.is_file() {
            Candidate::Unsupported("special_file")
        } else {
            Candidate::Source
        };
        self.files.insert(path, state);
    }

    pub(super) fn skipped_subtrees(&self) -> Vec<Value> {
        self.skipped
            .iter()
            .map(|(path, reason)| json!({"path":path,"reason":reason}))
            .collect()
    }
}

fn validate(path: &str) -> io::Result<()> {
    if path.contains(['\\', ':']) || path.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err(io::Error::other(
            "expected a relative slash path without dot segments",
        ));
    }
    Ok(())
}

pub(super) fn read(root: &Path, path: &str) -> io::Result<Vec<u8>> {
    validate(path)?;
    let mut file = root.to_path_buf();
    for part in path.split('/') {
        file.push(part);
        if file.symlink_metadata()?.is_symlink() {
            return Err(io::Error::other("link in input path"));
        }
    }
    if !file.symlink_metadata()?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(file)?
        .take(FILE_LIMIT.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() > 1_048_576 {
        return Err(io::Error::other("input exceeds 1 MiB"));
    }
    Ok(bytes)
}
