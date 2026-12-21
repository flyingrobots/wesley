//! One fixed, descriptor-relative step. Projection is also the recovery
//! oracle when the process died before its exact checkpoint was flushed.
use super::{
    Fixture, Pace, Snapshot, changed,
    fixture::{sync, write_sibling},
    sha256,
};
use crate::Error;
use rustix::fs::{AtFlags, Mode, OFlags, openat, renameat, unlinkat};
use std::{collections::BTreeMap, fs::File};

fn check_mode(file: &File, fixture: &Fixture) -> Result<(), Error> {
    use std::os::unix::fs::MetadataExt as _;
    let mode = file.metadata().map_err(|_| changed())?.mode();
    let owned = fixture.writer.metadata().map_err(|_| changed())?.mode();
    if mode != owned {
        return Err(changed());
    }
    Ok(())
}

pub(super) enum Effect {
    Create(Vec<u8>),
    Restore(String, Vec<u8>),
    Publish,
    // Rename an existing, checked backup. Its inode is known before the
    // commit, including across a kill before the following checkpoint.
    Commit,
    Remove,
}

pub(super) struct Step {
    pub(super) folder: &'static str,
    pub(super) name: String,
    pub(super) effect: Effect,
}

impl Step {
    pub(super) fn new(folder: &'static str, name: impl Into<String>, effect: Effect) -> Self {
        Self {
            folder,
            name: name.into(),
            effect,
        }
    }

    pub(super) fn path(&self) -> String {
        format!("{}/{}", self.folder, self.name)
    }

    fn sibling(&self) -> String {
        if matches!(self.effect, Effect::Commit) {
            format!("{}.old", super::VECTOR)
        } else {
            format!(".{}.new", self.name)
        }
    }

    pub(super) fn visible(&self) -> bool {
        matches!(self.effect, Effect::Publish) || self.path() == "output/model.sha.json"
    }

    pub(super) fn project(&self, files: &mut BTreeMap<String, String>) -> Result<(), Error> {
        let path = self.path();
        match &self.effect {
            Effect::Create(bytes) | Effect::Restore(_, bytes) => {
                if files.insert(path, sha256(bytes)).is_some() {
                    return Err(changed());
                }
            }
            Effect::Publish | Effect::Commit => {
                let from = format!("{}/{}", self.folder, self.sibling());
                let hash = files.remove(&from).ok_or_else(changed)?;
                files.insert(path, hash);
            }
            Effect::Remove => {
                files.remove(&path).ok_or_else(changed)?;
            }
        }
        Ok(())
    }

    pub(super) fn forecast(&self, tree: &Snapshot) -> Result<String, Error> {
        let mut next = tree.clone();
        match self.effect {
            Effect::Create(_) | Effect::Restore(_, _) => self.project(&mut next.files)?,
            Effect::Remove => next.removed(&self.path()),
            Effect::Publish | Effect::Commit => {
                next.renamed(&format!("{}/{}", self.folder, self.sibling()), &self.path())?
            }
        }
        self.result(&next)
    }

    pub(super) fn result(&self, tree: &Snapshot) -> Result<String, Error> {
        let path = self.path();
        let moved =
            matches!(self.effect, Effect::Publish | Effect::Commit).then_some(path.as_str());
        let created = matches!(self.effect, Effect::Create(_) | Effect::Restore(_, _))
            .then_some(path.as_str());
        tree.witness(Some(self.folder), moved, created)
    }

    fn directory<'a>(&self, fixture: &'a Fixture) -> &'a File {
        if self.folder == "state" {
            &fixture.state
        } else {
            &fixture.output
        }
    }

    // The prior process may have filled the sibling but died before syncing
    // its bytes. Re-establish that guarantee before admitting the next rename.
    pub(super) fn resync(
        &self,
        fixture: &Fixture,
        tree: &Snapshot,
        pace: Pace,
    ) -> Result<(), Error> {
        if !matches!(self.effect, Effect::Create(_) | Effect::Restore(_, _)) {
            return Ok(());
        }
        let flags = OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
        let dir = self.directory(fixture);
        let file =
            File::from(openat(dir, &self.name, flags, Mode::empty()).map_err(|_| changed())?);
        if !tree.owns(&self.path(), &file)? {
            return Err(changed());
        }
        check_mode(&file, fixture)?;
        file.sync_all()
            .map_err(|error| Error::with_source("cannot sync interrupted sibling", error))?;
        pace.trace("resumed-file-synced")?;
        if fixture.snapshot()? != *tree {
            return Err(changed());
        }
        Ok(())
    }

    pub(super) fn apply(
        &self,
        fixture: &Fixture,
        tree: &Snapshot,
        pace: Pace,
    ) -> Result<Snapshot, Error> {
        let dir = self.directory(fixture);
        let path = self.path();
        let mut expected = tree.clone();
        let mut moved = None;
        match &self.effect {
            Effect::Create(bytes) | Effect::Restore(_, bytes) => {
                let backup;
                let bytes = if let Effect::Restore(name, _) = &self.effect {
                    backup = verified_backup(&fixture.state, name, bytes)?;
                    &backup
                } else {
                    bytes
                };
                let file = write_sibling(dir, &self.name, bytes, pace)?;
                check_mode(&file, fixture)?;
                expected.created(path.clone(), &file, sha256(bytes))?;
                pace.trace("file-synced")?;
            }
            Effect::Publish | Effect::Commit => {
                renameat(dir, self.sibling(), dir, &self.name)
                    .map_err(|error| Error::with_source(format!("cannot publish {path}"), error))?;
                expected.renamed(&format!("{}/{}", self.folder, self.sibling()), &path)?;
                moved = Some(path.as_str());
                pace.trace("renamed")?;
            }
            Effect::Remove => {
                unlinkat(dir, &self.name, AtFlags::empty())
                    .map_err(|error| Error::with_source(format!("cannot remove {path}"), error))?;
                expected.removed(&path);
                pace.trace("removed")?;
            }
        }
        sync(dir)?;
        pace.trace("directory-synced")?;
        let observed = fixture.snapshot()?;
        if !expected.reflects(&observed, &[self.folder], moved) {
            return Err(changed());
        }
        Ok(observed)
    }
}

fn verified_backup(state: &File, name: &str, expected: &[u8]) -> Result<Vec<u8>, Error> {
    use std::{io::Read as _, os::unix::fs::MetadataExt as _};
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
    let file = File::from(openat(state, name, flags, Mode::empty()).map_err(|_| changed())?);
    let meta = file.metadata().map_err(|_| changed())?;
    if !meta.is_file()
        || meta.nlink() != 1
        || usize::try_from(meta.len()).ok() != Some(expected.len())
    {
        return Err(changed());
    }
    let mut bytes = Vec::new();
    file.take(meta.len().saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|_| changed())?;
    if bytes != expected {
        return Err(changed());
    }
    Ok(bytes)
}
