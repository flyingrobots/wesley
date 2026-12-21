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
use std::{collections::BTreeMap, fs::File};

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

    fn stage(&self, state: &File, expected: &mut BTreeMap<String, String>) -> Result<(), Error> {
        if matches!(self.action, Reason::Preserve) {
            return Ok(());
        }
        if let Some(bytes) = self.old {
            create(state, &self.backup(), bytes)?;
            expected.insert(format!("state/{}", self.backup()), sha256(bytes));
        }
        create(self.directory, &self.staged(), self.new)?;
        expected.insert(
            format!("{}/{}", self.folder, self.staged()),
            sha256(self.new),
        );
        Ok(())
    }

    fn publish(&self, expected: &mut BTreeMap<String, String>) -> Result<(), Error> {
        renameat(self.directory, self.staged(), self.directory, self.name)
            .map_err(|error| Error::with_source(format!("cannot publish {}", self.name), error))?;
        sync(self.directory)?;
        expected.remove(&format!("{}/{}", self.folder, self.staged()));
        expected.insert(self.path(), sha256(self.new));
        Ok(())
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
    pub(super) fn commit(self, trial: &Trial<'_>, before: Snapshot) -> Result<(), Error> {
        let lock = &self.fixture.writer;
        lock.try_lock()
            .map_err(|error| Error::with_source("cannot take writer lock", error))?;
        trial.check_build()?;
        if before != self.fixture.snapshot()? {
            return Err(changed());
        }
        let mut expected = before.files.clone();
        self.prepare(&mut expected)?;
        let prepared = self.fixture.snapshot()?;
        if !before.reflects(&prepared, &expected, &["state", "output"]) {
            return Err(changed());
        }
        trial.pace.barrier("prepared")?;
        trial.check_build()?;
        if self.fixture.snapshot()? != prepared {
            return Err(changed());
        }
        for change in &self.changes {
            if !matches!(change.action, Reason::Preserve) {
                change.publish(&mut expected)?;
                trial.pace.barrier(&change.path())?;
                trial.check_build()?;
                self.verify(&before, &expected)?;
            }
        }
        self.clear(&before, &mut expected)?;
        lock.unlock()
            .map_err(|error| Error::with_source("cannot release writer lock", error))
    }

    fn verify(&self, before: &Snapshot, files: &BTreeMap<String, String>) -> Result<(), Error> {
        if !before.reflects(&self.fixture.snapshot()?, files, &["state", "output"]) {
            return Err(changed());
        }
        Ok(())
    }

    fn prepare(&self, expected: &mut BTreeMap<String, String>) -> Result<(), Error> {
        let mut journal =
            json!({"journalVersion":1,"operations":self.changes.each_ref().map(Change::entry)});
        journal.sort_all_objects();
        let bytes = canonical_bytes(&journal)?;
        let state = &self.fixture.state;
        create(state, JOURNAL, &bytes)?;
        sync(state)?;
        expected.insert(format!("state/{JOURNAL}"), sha256(&bytes));
        for change in &self.changes {
            change.stage(state, expected)?;
        }
        sync(state)?;
        sync(&self.fixture.output)
    }

    fn clear(
        &self,
        before: &Snapshot,
        expected: &mut BTreeMap<String, String>,
    ) -> Result<(), Error> {
        let state = &self.fixture.state;
        for change in &self.changes {
            if matches!(change.action, Reason::Replace) {
                unlinkat(state, change.backup(), AtFlags::empty())
                    .map_err(|error| Error::with_source("cannot remove verified backup", error))?;
                expected.remove(&format!("state/{}", change.backup()));
            }
        }
        sync(state)?;
        self.verify(before, expected)?;
        unlinkat(state, JOURNAL, AtFlags::empty())
            .map_err(|error| Error::with_source("cannot clear verified journal", error))?;
        sync(state)
    }
}
