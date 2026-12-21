//! Forward protocol for one fixed native product, its metadata and the vector.
//! A durable journal declares every provisional name before any staging.
//! Forward and recovery paths share the same checked sequence of effects.

use super::{
    Fixture, Images, JOURNAL, META, PRODUCT, Snapshot, Trial, VECTOR, canonical_bytes, changed,
    fixture::sync,
    operation::{Effect, Step},
    progress::{Cursor, Progress, Record},
    sha256,
};
use crate::{
    Error,
    generation_inputs::ownership::{Plan, Reason},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

const WITNESS: &str = ".generation-cleanup";

struct Change<'a> {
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
                folder: "output",
                name: PRODUCT,
                old: Some(&old.product),
                new: &new.product,
                action: action(PRODUCT)?,
            },
            Change {
                folder: "output",
                name: META,
                old: old.metadata.as_deref(),
                new: new.metadata.as_deref().ok_or_else(changed)?,
                action: action(META)?,
            },
            Change {
                folder: "state",
                name: VECTOR,
                old: Some(&old.vector),
                new: &new.vector,
                action: Reason::Replace,
            },
        ];
        Ok(Self { fixture, changes })
    }

    fn journal(&self) -> Result<Vec<u8>, Error> {
        let mut journal =
            json!({"journalVersion":1,"operations":self.changes.each_ref().map(Change::entry)});
        journal.sort_all_objects();
        canonical_bytes(&journal)
    }

    fn forward(&self) -> Result<Route, Error> {
        let mut steps = vec![Step::new("state", JOURNAL, Effect::Create(self.journal()?))];
        for item in self
            .changes
            .iter()
            .filter(|v| !matches!(v.action, Reason::Preserve))
        {
            if let Some(bytes) = item.old {
                steps.push(Step::new(
                    "state",
                    item.backup(),
                    Effect::Create(bytes.to_vec()),
                ));
            }
            steps.push(Step::new(
                item.folder,
                item.staged(),
                Effect::Create(item.new.to_vec()),
            ));
        }
        let prepared = steps.len();
        for item in self
            .changes
            .iter()
            .filter(|v| !matches!(v.action, Reason::Preserve))
        {
            steps.push(Step::new(item.folder, item.name, Effect::Publish));
        }
        let published = steps.len();
        // Linearize commitment by renaming the synced vector backup. The
        // decision is visible in both the checked directory and the log.
        steps.push(Step::new("state", WITNESS, Effect::Commit));
        for item in &self.changes {
            if matches!(item.action, Reason::Replace) {
                let path = if item.name == VECTOR {
                    WITNESS.to_owned()
                } else {
                    item.backup()
                };
                steps.push(Step::new("state", path, Effect::Remove));
            }
        }
        steps.push(Step::new("state", JOURNAL, Effect::Remove));
        Ok(Route {
            steps,
            prepared,
            published,
        })
    }

    // Reverse only the published prefix. The same two output names precede
    // the vector even on rollback. Backups survive until that set is durable.
    fn rollback(&self, cut: usize) -> Result<Route, Error> {
        let route = self.forward()?;
        if cut > route.published {
            return Err(changed());
        }
        let completed = route.steps.get(..cut).ok_or_else(changed)?;
        let mut steps = Vec::new();
        for item in &self.changes {
            if completed.iter().any(|s| s.path() == item.path()) {
                if let Some(old) = item.old {
                    let restore = Effect::Restore(item.backup(), old.to_vec());
                    steps.push(Step::new(item.folder, item.staged(), restore));
                    steps.push(Step::new(item.folder, item.name, Effect::Publish));
                } else {
                    steps.push(Step::new(item.folder, item.name, Effect::Remove));
                }
            } else if completed
                .iter()
                .any(|s| s.folder == item.folder && s.name == item.staged())
            {
                steps.push(Step::new(item.folder, item.staged(), Effect::Remove));
            }
        }
        let published = steps.len();
        for item in &self.changes {
            if completed
                .iter()
                .any(|s| s.folder == "state" && s.name == item.backup())
            {
                steps.push(Step::new("state", item.backup(), Effect::Remove));
            }
        }
        if cut > 0 {
            steps.push(Step::new("state", JOURNAL, Effect::Remove));
        }
        Ok(Route {
            steps,
            prepared: 0,
            published,
        })
    }

    // Reconstruct every expected output from trusted generation, independent
    // of the cursor checksum. No stored path is interpreted as a destination.
    fn verify(&self, tree: &Snapshot, cursor: Cursor, route: &Route) -> Result<(), Error> {
        let mut expected = BTreeMap::from([("state/writer.lock".to_owned(), sha256(b""))]);
        for item in &self.changes {
            if let Some(bytes) = item.old {
                expected.insert(item.path(), sha256(bytes));
            }
        }
        if let Some(cut) = cursor.0 {
            self.forward()?.project(&mut expected, cut)?;
        }
        route.project(&mut expected, cursor.1)?;
        for name in ["source/input.graphql", "recipe.json"] {
            expected.insert(
                name.to_owned(),
                tree.files.get(name).ok_or_else(changed)?.clone(),
            );
        }
        if tree.files != expected
            || tree.paths().any(|p| {
                !matches!(p, "" | "output" | "source" | "state") && !expected.contains_key(p)
            })
        {
            return Err(changed());
        }
        Ok(())
    }

    fn recheck(&self, trial: &Trial<'_>, tree: &Snapshot) -> Result<(), Error> {
        trial.check_build()?;
        if self.fixture.snapshot()? != *tree {
            return Err(changed());
        }
        Ok(())
    }

    // Nonblocking local advisory lock covers every descriptor, including
    // recovery metadata in the private scratch parent. No nested locking.
    pub(super) fn commit(self, trial: &Trial<'_>, tree: Snapshot) -> Result<(), Error> {
        let lock = &self.fixture.writer;
        lock.try_lock()
            .map_err(|error| Error::with_source("cannot take writer lock", error))?;
        self.recheck(trial, &tree)?;
        let route = self.forward()?;
        let cursor = Cursor::default();
        self.verify(&tree, cursor, &route)?;
        let mut log = Progress::begin(self.fixture, &sha256(&self.journal()?))?;
        log.append(exact(cursor, &tree)?, trial.pace)?;
        self.execute(trial, log, route, (cursor, tree))?;
        lock.unlock()
            .map_err(|error| Error::with_source("cannot release writer lock", error))
    }

    pub(super) fn restart(&self, trial: &Trial<'_>, tree: Snapshot) -> Result<(), Error> {
        let (mut log, Record(mut cursor, before, after)) =
            Progress::resume(self.fixture, &sha256(&self.journal()?))?;
        let mut route = match cursor.0 {
            None => self.forward()?,
            Some(cut) => self.rollback(cut)?,
        };
        let mut completed = None;
        // Detect a completed rename even before the first directory sync.
        // A recorded intent without its physical effect cannot commit.
        if tree.witness(None, None, None)? != before {
            let step = route.steps.get(cursor.1).ok_or_else(changed)?;
            if after.as_ref() != Some(&step.result(&tree)?) {
                return Err(changed());
            }
            completed = Some(step);
            cursor = cursor.next()?;
        } else if let Some(expected) = &after {
            let step = route.steps.get(cursor.1).ok_or_else(changed)?;
            if *expected != step.forecast(&tree)? {
                return Err(changed());
            }
        }
        self.verify(&tree, cursor, &route)?;
        self.recheck(trial, &tree)?;
        if let Some(step) = completed {
            step.resync(self.fixture, &tree, trial.pace)?;
        }
        log.resync(trial.pace)?;
        self.sync_restart(trial)?;
        if cursor.0.is_some() || cursor.1 <= route.published {
            let pending = cursor.0.is_some() && completed.is_none() && after.is_some();
            if cursor.0.is_none() {
                route = self.rollback(cursor.1)?;
                cursor = Cursor(Some(cursor.1), 0);
            }
            if !pending {
                log.append(exact(cursor, &tree)?, trial.pace)?;
            }
            trial.pace.barrier("rollback")?;
        }
        self.execute(trial, log, route, (cursor, tree))
    }

    // A killed writer may have renamed but not synced its directory.
    fn sync_restart(&self, trial: &Trial<'_>) -> Result<(), Error> {
        sync(&self.fixture.output)?;
        trial.pace.trace("restart-output-synced")?;
        sync(&self.fixture.state)?;
        trial.pace.trace("restart-state-synced")?;
        sync(&self.fixture.parent)?;
        trial.pace.trace("restart-parent-synced")
    }

    fn execute(
        &self,
        trial: &Trial<'_>,
        mut log: Progress<'_>,
        route: Route,
        (mut cursor, mut tree): (Cursor, Snapshot),
    ) -> Result<(), Error> {
        let pace = trial.pace;
        for step in route.steps.get(cursor.1..).ok_or_else(changed)? {
            self.recheck(trial, &tree)?;
            let intent = Record(
                cursor,
                tree.witness(None, None, None)?,
                Some(step.forecast(&tree)?),
            );
            let decision = matches!(step.effect, Effect::Commit);
            if decision {
                log.persist(intent, pace, "cleanup-intent-synced")?;
            } else {
                log.append(intent, pace)?;
            }
            if matches!(pace, super::Pace::Trace) {
                self.recheck(trial, &tree)?;
            }
            tree = step.apply(self.fixture, &tree, pace)?;
            cursor = cursor.next()?;
            self.verify(&tree, cursor, &route)?;
            if decision {
                pace.trace("cleanup-verified")?;
                self.recheck(trial, &tree)?;
            }
            log.append(exact(cursor, &tree)?, pace)?;
            if cursor.0.is_none() && cursor.1 == route.prepared {
                pace.barrier("prepared")?;
            }
            if step.visible() {
                pace.barrier(&step.path())?;
            }
        }
        self.recheck(trial, &tree)?;
        log.finish(pace)
    }
}

struct Route {
    steps: Vec<Step>,
    prepared: usize,
    published: usize,
}

impl Route {
    fn project(&self, files: &mut BTreeMap<String, String>, count: usize) -> Result<(), Error> {
        for step in self.steps.get(..count).ok_or_else(changed)? {
            step.project(files)?;
        }
        Ok(())
    }
}

fn exact(cursor: Cursor, tree: &Snapshot) -> Result<Record, Error> {
    Ok(Record(cursor, tree.witness(None, None, None)?, None))
}
