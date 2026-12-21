//! Forward protocol for one fixed native product, its metadata and the vector.
//! A durable journal declares every provisional name before any staging.
//! Interruption leaves that evidence in place for WG04.

use super::{
    Fixture, Images, JOURNAL, META, PRODUCT, Snapshot, Trial, VECTOR, canonical_bytes, changed,
    fixture::{create, sync},
    sha256,
};
use crate::{
    Error,
    generation_inputs::ownership::{Plan, Reason},
};
use rustix::fs::{AtFlags, renameat, unlinkat};
use serde_json::{Value, json};
use std::fs::File;

struct Change<'a> {
    directory: &'a File,
    folder: &'static str,
    name: &'static str,
    old: Option<&'a [u8]>,
    new: &'a [u8],
    action: Reason,
}

impl Change<'_> {
    fn path(&self) -> String {
        format!("{}/{}", self.folder, self.name)
    }

    fn staged(&self) -> String {
        format!(".{}.new", self.name)
    }

    fn backup(&self) -> String {
        format!("{}.old", self.name)
    }

    fn entry(&self) -> Value {
        let staged = (!matches!(self.action, Reason::Preserve))
            .then(|| format!("{}/{}", self.folder, self.staged()));
        let backup =
            matches!(self.action, Reason::Replace).then(|| format!("state/{}", self.backup()));
        json!({
            "path":self.path(), "operation":self.action, "backup":backup, "staged":staged,
            "oldSha256":self.old.map(sha256), "newSha256":sha256(self.new)
        })
    }

    fn stage(&self, state: &File, expected: &mut Snapshot) -> Result<(), Error> {
        if matches!(self.action, Reason::Preserve) {
            return Ok(());
        }
        if let Some(bytes) = self.old {
            let backup = create(state, &self.backup(), bytes)?;
            expected.created(format!("state/{}", self.backup()), &backup, sha256(bytes))?;
        }
        let sibling = create(self.directory, &self.staged(), self.new)?;
        expected.created(
            format!("{}/{}", self.folder, self.staged()),
            &sibling,
            sha256(self.new),
        )
    }

    fn publish(&self, expected: &mut Snapshot) -> Result<(), Error> {
        renameat(self.directory, self.staged(), self.directory, self.name)
            .map_err(|error| Error::with_source(format!("cannot publish {}", self.name), error))?;
        sync(self.directory)?;
        expected.renamed(&format!("{}/{}", self.folder, self.staged()), &self.path())
    }
}

#[must_use]
pub(super) struct Transaction<'a> {
    fixture: &'a Fixture,
    changes: [Change<'a>; 3],
}

impl<'a> Transaction<'a> {
    pub(super) fn new(
        fixture: &'a Fixture,
        old: &'a Images,
        new: &'a Images,
        decision: &Plan,
    ) -> Result<Self, Error> {
        // Only these three operations are possible in this experiment. A
        // recipe or an untrusted vector is never used as a physical path.
        let action = |name| match decision.reasons.get(name) {
            Some(reason @ (Reason::Replace | Reason::Create | Reason::Preserve)) => Ok(*reason),
            _ => Err(changed()),
        };
        if decision.blocked || decision.reasons.len() != 2 {
            return Err(changed());
        }
        let changes = [
            Change {
                directory: &fixture.output,
                folder: "output",
                name: PRODUCT,
                old: Some(&old.product),
                new: &new.product,
                action: action(PRODUCT)?,
            },
            Change {
                directory: &fixture.output,
                folder: "output",
                name: META,
                old: old.metadata.as_deref(),
                new: new.metadata.as_deref().ok_or_else(changed)?,
                action: action(META)?,
            },
            Change {
                directory: &fixture.state,
                folder: "state",
                name: VECTOR,
                old: Some(&old.vector),
                new: &new.vector,
                action: Reason::Replace,
            },
        ];
        Ok(Self { fixture, changes })
    }

    // Single local advisory writer lock. Never wait or nest. Hold the open
    // descriptor across I/O, all flushes and journal removal. Process death
    // releases the lock but cannot authorize discarding unfinished material.
    pub(super) fn commit(self, trial: &Trial<'_>, mut expected: Snapshot) -> Result<(), Error> {
        let lock = &self.fixture.writer;
        lock.try_lock()
            .map_err(|error| Error::with_source("cannot take writer lock", error))?;
        self.recheck(trial, &expected)?;
        self.prepare(&mut expected)?;
        expected = self.verify(&expected, &["state", "output"], None)?;
        trial.pace.barrier("prepared")?;
        self.recheck(trial, &expected)?;
        for change in &self.changes {
            if !matches!(change.action, Reason::Preserve) {
                change.publish(&mut expected)?;
                let path = change.path();
                expected = self.verify(&expected, &[change.folder], Some(&path))?;
                trial.pace.barrier(&path)?;
                self.recheck(trial, &expected)?;
            }
        }
        self.clear(expected)?;
        lock.unlock()
            .map_err(|error| Error::with_source("cannot release writer lock", error))
    }

    // After every pause require an exact match, even for the just-moved
    // object. Only a writer operation can justify a metadata change.
    fn recheck(&self, trial: &Trial<'_>, expected: &Snapshot) -> Result<(), Error> {
        trial.check_build()?;
        if &self.fixture.snapshot()? != expected {
            return Err(changed());
        }
        Ok(())
    }

    fn verify(
        &self,
        expected: &Snapshot,
        parents: &[&str],
        renamed: Option<&str>,
    ) -> Result<Snapshot, Error> {
        let observed = self.fixture.snapshot()?;
        if !expected.reflects(&observed, parents, renamed) {
            return Err(changed());
        }
        Ok(observed)
    }

    fn prepare(&self, expected: &mut Snapshot) -> Result<(), Error> {
        let mut journal =
            json!({"journalVersion":1,"operations":self.changes.each_ref().map(Change::entry)});
        journal.sort_all_objects();
        let bytes = canonical_bytes(&journal)?;
        let state = &self.fixture.state;
        let journal = create(state, JOURNAL, &bytes)?;
        sync(state)?;
        expected.created(format!("state/{JOURNAL}"), &journal, sha256(&bytes))?;
        for change in &self.changes {
            change.stage(state, expected)?;
        }
        sync(state)?;
        sync(&self.fixture.output)
    }

    fn clear(&self, mut expected: Snapshot) -> Result<(), Error> {
        let state = &self.fixture.state;
        for change in &self.changes {
            if matches!(change.action, Reason::Replace) {
                unlinkat(state, change.backup(), AtFlags::empty())
                    .map_err(|error| Error::with_source("cannot remove verified backup", error))?;
                sync(state)?;
                expected.removed(&format!("state/{}", change.backup()));
                expected = self.verify(&expected, &["state"], None)?;
            }
        }
        unlinkat(state, JOURNAL, AtFlags::empty())
            .map_err(|error| Error::with_source("cannot clear verified journal", error))?;
        sync(state)?;
        expected.removed(&format!("state/{JOURNAL}"));
        self.verify(&expected, &["state"], None)?;
        Ok(())
    }
}
