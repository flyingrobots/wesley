//! Bounded observations of one dedicated tree. Never construct an open path
//! from a manifest key. Every lookup below a directory uses its descriptor.

use super::super::{recipe::logical, sha256};
use crate::Error;
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, openat, statat};
use std::{
    collections::BTreeMap,
    fs::{File, Metadata},
    io::Read,
    os::unix::fs::MetadataExt,
    path::{Component, Path},
};

const MAX_ENTRIES: usize = 4096;
const MAX_FILE: u64 = 32 * 1024 * 1024;
const MAX_TREE: u64 = 128 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Directory,
    File,
}

#[derive(Clone, Copy, Default)]
enum Scope {
    #[default]
    Output,
    // Observe state and receipts as evidence. No such path becomes an output.
    Complete,
}

#[derive(Clone, Default)]
pub(super) struct Names(BTreeMap<String, (String, Kind)>, Scope);

impl Names {
    pub(super) fn output(&mut self, path: &str) -> Result<(), Error> {
        self.insert(path, Kind::File)
    }

    fn insert(&mut self, path: &str, kind: Kind) -> Result<(), Error> {
        logical(path)?;
        let mut prefix = String::new();
        if path.split('/').count() > 64 {
            return Err(Error::Usage("output exceeds 64 levels".into()));
        }
        for part in path.split('/') {
            if matches!(self.1, Scope::Output)
                && (!part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                    || matches!(
                        part.to_ascii_lowercase().as_str(),
                        ".git" | ".wesley" | ".parley" | ".parley-vous"
                    ))
            {
                return Err(Error::Usage("unsafe or reserved output path".into()));
            }
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(part);
            let expected = if prefix == path {
                kind
            } else {
                Kind::Directory
            };
            let name = prefix.to_ascii_lowercase();
            if let Some((found, actual)) = self.0.get(&name) {
                if found != &prefix || *actual != expected {
                    return Err(Error::Usage(format!("output path collision at {prefix}")));
                }
            } else {
                self.0.insert(name, (prefix.clone(), expected));
            }
        }
        Ok(())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    mode: u32,
    device: u64,
    inode: u64,
    length: u64,
    change: (i64, i64),
}

fn stamp(meta: &Metadata) -> Stamp {
    Stamp {
        mode: meta.mode(),
        device: meta.dev(),
        inode: meta.ino(),
        length: meta.len(),
        change: (meta.ctime(), meta.ctime_nsec()),
    }
}

fn failure(error: impl std::fmt::Display) -> Error {
    Error::Usage(format!(
        "cannot inspect output without following links: {error}"
    ))
}

fn child(dir: &File, name: &std::ffi::OsStr, flags: OFlags) -> Result<File, Error> {
    let flags = flags | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::NONBLOCK;
    openat(dir, name, flags, Mode::empty())
        .map(File::from)
        .map_err(failure)
}

fn root(path: &Path) -> Result<File, Error> {
    let mut dir = File::open(if path.is_absolute() { "/" } else { "." }).map_err(failure)?;
    for part in path.components() {
        match part {
            Component::Normal(name) => dir = child(&dir, name, OFlags::DIRECTORY)?,
            Component::RootDir | Component::CurDir => (),
            _ => return Err(Error::Usage("unsafe output directory".into())),
        }
    }
    Ok(dir)
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) files: BTreeMap<String, String>,
    entries: BTreeMap<String, Stamp>,
    contents: Option<BTreeMap<String, Vec<u8>>>,
}

impl Snapshot {
    pub(super) fn open_root(path: &Path) -> Result<File, Error> {
        root(path)
    }

    // Persist the same expectations as reflects(). Only the parent and the
    // moved object can change timestamps. A pending create has no inode yet.
    pub(super) fn witness(
        &self,
        parent: Option<&str>,
        moved: Option<&str>,
        added: Option<&str>,
    ) -> Result<String, Error> {
        use serde_json::json;
        let mut entries = Vec::new();
        for (name, stamp) in &self.entries {
            if Some(name.as_str()) == added {
                continue;
            }
            let stable = Some(name.as_str()) != parent;
            entries.push(json!([
                name,
                stamp.device,
                stamp.inode,
                stamp.mode,
                stable.then_some(stamp.length),
                (stable && Some(name.as_str()) != moved).then_some(stamp.change)
            ]));
        }
        Ok(sha256(&super::canonical_bytes(&json!([
            self.files, entries
        ]))?))
    }

    // Retain bounded bytes for direct equality without reopening a candidate path.
    pub(super) fn inspect(path: &Path, protected: &[&Path]) -> Result<Self, Error> {
        Self::capture(path, &Names(BTreeMap::new(), Scope::Complete), protected)
    }

    pub(super) fn members(&self) -> impl Iterator<Item = &str> {
        self.entries
            .keys()
            .map(String::as_str)
            .filter(|s| !s.is_empty())
    }

    pub(super) fn bytes(&self, path: &str) -> Option<&[u8]> {
        self.contents.as_ref()?.get(path).map(Vec::as_slice)
    }

    // A filesystem may alias a checkout directory through another spelling.
    // Compare identities before creating even an empty scratch child.
    pub(super) fn require_external(&self, path: &Path) -> Result<(), Error> {
        let meta = path.metadata().map_err(failure)?;
        if self
            .entries
            .values()
            .any(|entry| (entry.device, entry.inode) == (meta.dev(), meta.ino()))
        {
            return Err(Error::Usage(
                "scratch must be separate from checkout".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn capture(path: &Path, names: &Names, protected: &[&Path]) -> Result<Self, Error> {
        let dir = root(path)?;
        let output = path.canonicalize().map_err(failure)?;
        let identity = stamp(&dir.metadata().map_err(failure)?);
        if identity != stamp(&output.metadata().map_err(failure)?) {
            return Err(Error::Usage("unstable output root".into()));
        }
        for input in protected {
            let physical = input.canonicalize().map_err(failure)?;
            if physical.starts_with(&output) || output.starts_with(&physical) {
                return Err(Error::Usage(
                    "output must be separate from inputs and scratch".into(),
                ));
            }
        }
        let mut tree = Self {
            contents: matches!(names.1, Scope::Complete).then(BTreeMap::new),
            ..Self::default()
        };
        tree.entries.insert(String::new(), identity);
        let mut remaining = MAX_TREE;
        tree.walk(&dir, "", &mut names.clone(), &mut remaining)?;
        Ok(tree)
    }

    fn walk(
        &mut self,
        dir: &File,
        prefix: &str,
        names: &mut Names,
        left: &mut u64,
    ) -> Result<(), Error> {
        let before = stamp(&dir.metadata().map_err(failure)?);
        for entry in Dir::read_from(dir).map_err(failure)? {
            let entry = entry.map_err(failure)?;
            let name = entry.file_name().to_str().map_err(failure)?;
            if matches!(name, "." | "..") {
                continue;
            }
            if self.entries.len() > MAX_ENTRIES {
                return Err(Error::Usage("output tree exceeds 4096 entries".into()));
            }
            let path = if prefix.is_empty() {
                name.to_owned()
            } else {
                format!("{prefix}/{name}")
            };
            let stat = statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).map_err(failure)?;
            let kind = match FileType::from_raw_mode(stat.st_mode) {
                FileType::Directory => Kind::Directory,
                FileType::RegularFile => Kind::File,
                _ => return Err(Error::Usage(format!("link or special output at {path}"))),
            };
            names.insert(&path, kind)?;
            let flags = if kind == Kind::Directory {
                OFlags::DIRECTORY
            } else {
                OFlags::empty()
            };
            let file = child(dir, name.as_ref(), flags)?;
            let meta = file.metadata().map_err(failure)?;
            if meta.dev() != before.device
                || meta.ino() != entry.ino()
                || self.entries.insert(path.clone(), stamp(&meta)).is_some()
            {
                return Err(Error::Usage(format!(
                    "unstable or mounted output at {path}"
                )));
            }
            match kind {
                Kind::Directory => self.walk(&file, &path, names, left)?,
                Kind::File => self.hash(&file, &meta, &path, left)?,
            }
        }
        if before != stamp(&dir.metadata().map_err(failure)?) {
            return Err(Error::Usage("unstable output directory".into()));
        }
        Ok(())
    }

    fn hash(
        &mut self,
        file: &File,
        meta: &Metadata,
        path: &str,
        left: &mut u64,
    ) -> Result<(), Error> {
        if !meta.is_file() || meta.nlink() != 1 {
            return Err(Error::Usage(format!("linked or special output at {path}")));
        }
        if meta.len() > MAX_FILE.min(*left) {
            return Err(Error::Usage(format!("output size limit at {path}")));
        }
        let mut bytes = Vec::new();
        file.take(meta.len().saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(failure)?;
        if u64::try_from(bytes.len()) != Ok(meta.len())
            || stamp(meta) != stamp(&file.metadata().map_err(failure)?)
        {
            return Err(Error::Usage(format!("unstable output at {path}")));
        }
        *left = left.saturating_sub(meta.len());
        self.files.insert(path.to_owned(), sha256(&bytes));
        if let Some(contents) = &mut self.contents {
            contents.insert(path.to_owned(), bytes);
        }
        Ok(())
    }
}

impl Snapshot {
    pub(super) fn paths(&self) -> impl Iterator<Item = &str> {
        self.entries.keys().map(String::as_str)
    }

    pub(super) fn owns(&self, name: &str, file: &File) -> Result<bool, Error> {
        let meta = file.metadata().map_err(failure)?;
        Ok(self
            .entries
            .get(name)
            .is_some_and(|entry| entry.device == meta.dev() && entry.inode == meta.ino()))
    }

    // Project only authorized operations into the last verified snapshot.
    // A digest match alone cannot identify the file we actually flushed.
    pub(super) fn created(
        &mut self,
        path: String,
        file: &File,
        digest: String,
    ) -> Result<(), Error> {
        let identity = stamp(&file.metadata().map_err(failure)?);
        if self.entries.insert(path.clone(), identity).is_some() {
            return Err(Error::Usage("unexpected staging collision".into()));
        }
        self.files.insert(path, digest);
        Ok(())
    }

    pub(super) fn renamed(&mut self, from: &str, to: &str) -> Result<(), Error> {
        let missing = || Error::Usage("missing staged generation entry".into());
        let identity = self.entries.remove(from).ok_or_else(missing)?;
        let digest = self.files.remove(from).ok_or_else(missing)?;
        self.entries.insert(to.to_owned(), identity);
        self.files.insert(to.to_owned(), digest);
        Ok(())
    }

    pub(super) fn removed(&mut self, path: &str) {
        self.entries.remove(path);
        self.files.remove(path);
    }

    // Rename may change the moved inode's ctime. Creating, renaming and
    // unlinking entries may also change their parent's ctime and length.
    // Every other stamp, including every empty directory, must still agree.
    pub(super) fn reflects(
        &self,
        observed: &Self,
        parents: &[&str],
        renamed: Option<&str>,
    ) -> bool {
        observed.files == self.files
            && self.entries.len() == observed.entries.len()
            && self.entries.iter().all(|(path, before)| {
                observed.entries.get(path).is_some_and(|after| {
                    let parent = parents.contains(&path.as_str());
                    before.device == after.device
                        && before.inode == after.inode
                        && before.mode == after.mode
                        && (parent || before.length == after.length)
                        && (parent
                            || renamed == Some(path.as_str())
                            || before.change == after.change)
                })
            })
    }
}
