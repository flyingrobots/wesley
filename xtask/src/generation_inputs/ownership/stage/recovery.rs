//! Cooperating entry points for the original private Unix scratch directory.
//! Nothing in a journal chooses a physical path or invokes a compiler.
use super::{
    Fixture, META, Mode, Names, PRODUCT, Pace, Snapshot, Trial, Vector, changed, fixture, plan,
    progress, proposal, sha256, transaction::Transaction,
};
use crate::Error;
use std::{
    ffi::OsString,
    io::{self, Write},
    path::Path,
};

const VECTOR: &str = "state/vector.json";

fn read_complete(fixture: &Fixture, pace: Pace) -> Result<Vec<u8>, Error> {
    progress::require_idle(&fixture.parent)?;
    let before = fixture.snapshot()?;
    Fixture::check_layout(&before)?;
    let contents = Snapshot::inspect(&fixture.root, &[])?;
    let bytes = contents.bytes(VECTOR).ok_or_else(changed)?;
    let vector = Vector::canonical(bytes, &mut Names::default())?;
    if !vector.files.contains_key(PRODUCT)
        || vector
            .files
            .keys()
            .any(|path| !matches!(path.as_str(), PRODUCT | META))
    {
        return Err(changed());
    }
    for (name, record) in &vector.files {
        if before.files.get(&format!("output/{name}")) != Some(&record.sha256) {
            return Err(changed());
        }
    }
    if before.paths().any(|name| {
        !matches!(
            name,
            "" | "source"
                | "source/input.graphql"
                | "recipe.json"
                | "output"
                | "state"
                | VECTOR
                | "state/writer.lock"
                | "output/model.rs"
                | "output/model.sha.json"
        )
    }) || before.files.len() != vector.files.len().saturating_add(4)
        || before.files.get(VECTOR) != Some(&sha256(bytes))
        || before.files.get("state/writer.lock") != Some(&sha256(b""))
        || !before.files.contains_key("source/input.graphql")
        || !before.files.contains_key("recipe.json")
    {
        return Err(changed());
    }
    pace.barrier("reading")?;
    if fixture.snapshot()? != before {
        return Err(changed());
    }
    progress::require_idle(&fixture.parent)?;
    Ok(bytes.to_vec())
}

fn finish(fixture: &Fixture, bytes: &[u8]) -> Result<(), Error> {
    fixture
        .writer
        .unlock()
        .map_err(|error| Error::with_source("cannot release fixture lock", error))?;
    io::stdout()
        .lock()
        .write_all(bytes)
        .map_err(|error| Error::with_source("cannot report fixture vector", error))
}

pub(crate) fn read_fixture(args: &[OsString]) -> Result<(), Error> {
    let (root, pace) = match args {
        [path] => (path, Pace::Automatic),
        [path, step] if step == "--step" => (path, Pace::Step),
        _ => {
            return Err(Error::Usage(
                "expected generation-read SCRATCH [--step]".into(),
            ));
        }
    };
    let fixture = Fixture::reopen(Path::new(root))?;
    fixture
        .writer
        .try_lock_shared()
        .map_err(|error| Error::with_source("cannot take reader lock", error))?;
    let bytes = read_complete(&fixture, pace)?;
    finish(&fixture, &bytes)
}

pub(crate) fn recover(args: &[OsString]) -> Result<(), Error> {
    let [_, _, _, _, scratch, ..] = args else {
        return Err(Error::Usage("expected generation-recover WESLEY SHA256 REVISION LOCKFILE SCRATCH [--step|--trace] [--new-metadata]".into()));
    };
    let fixture = Fixture::reopen(Path::new(scratch))?;
    let trial = Trial::parse(args)?;
    if trial.mode != Mode::Apply {
        return Err(Error::Usage("recovery does not accept --dry-run".into()));
    }
    fixture
        .writer
        .try_lock()
        .map_err(|error| Error::with_source("cannot take writer lock", error))?;
    let tree = fixture.snapshot()?;
    let old = fixture::baseline(&trial)?;
    let new = proposal(&trial, &fixture.root).map_err(|_| changed())?;
    if progress::present(&fixture.parent)? {
        // The trusted seed fixes the original disk set. A partial live image
        // must never be used as its own authorization to replace an output.
        let mut prior = Snapshot::default();
        for (name, record) in &old.records.files {
            prior.files.insert(name.clone(), record.sha256.clone());
        }
        let decision = plan(Some(&old.records), &prior, &new.records);
        let transaction = Transaction::new(&fixture, &old, &new, &decision)?;
        transaction.restart(&trial, tree)?;
    }
    let bytes = read_complete(&fixture, Pace::Automatic)?;
    if bytes != old.vector && bytes != new.vector {
        return Err(changed());
    }
    trial.check_build()?;
    fixture::sync(&fixture.parent)?;
    trial.pace.trace("recovery-parent-synced")?;
    finish(&fixture, &bytes)
}
