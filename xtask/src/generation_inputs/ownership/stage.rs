//! WG03 seeds a private fixture. WG04 reopens it under the same lock.
//! No operation accepts a checkout, prior vector or destination from the caller.

mod fixture;
mod operation;
mod progress;
mod recovery;
mod transaction;

pub(crate) use recovery::{read_fixture, recover};

use super::{Generation, Names, Snapshot, Vector, canonical_bytes, plan, report};
use crate::{
    Error,
    generation_inputs::{
        LOCK_LIMIT, RECIPE_LIMIT, directory, hex_id, native, read,
        recipe::{Recipe, Target},
        sha256,
    },
};
use fixture::{Fixture, Images};
use std::{
    ffi::{OsStr, OsString},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

const PRODUCT: &str = "model.rs";
const META: &str = "model.sha.json";
const VECTOR: &str = "vector.json";
const JOURNAL: &str = "journal.json";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Apply,
    DryRun,
}

#[derive(Clone, Copy)]
enum Seed {
    Both,
    ProductOnly,
}

#[derive(Clone, Copy)]
enum Pace {
    Automatic,
    Step,
    Trace,
}

impl Pace {
    fn trace(self, phase: &str) -> Result<(), Error> {
        if matches!(self, Self::Trace) {
            Self::Step.barrier(phase)?;
        }
        Ok(())
    }

    // The external observer can snapshot, edit or kill the process at a
    // deterministic boundary. It can never name an operation or a destination.
    fn barrier(self, phase: &str) -> Result<(), Error> {
        if matches!(self, Self::Step | Self::Trace) {
            writeln!(io::stderr().lock(), "{phase}")
                .map_err(|error| Error::with_source("cannot announce fixture step", error))?;
            let mut byte = [0];
            io::stdin()
                .read_exact(&mut byte)
                .map_err(|error| Error::with_source("fixture step interrupted", error))?;
            if byte != *b"\n" {
                return Err(Error::Usage("expected one LF to continue fixture".into()));
            }
        }
        Ok(())
    }
}

struct Trial<'a> {
    executable: &'a Path,
    pin: &'a str,
    revision: &'a OsStr,
    lock: &'a Path,
    lock_digest: String,
    scratch: PathBuf,
    pace: Pace,
    mode: Mode,
    seed: Seed,
}

impl<'a> Trial<'a> {
    fn parse(args: &'a [OsString]) -> Result<Self, Error> {
        let [exe, pin, revision, lock, scratch, options @ ..] = args else {
            return Err(Error::Usage("expected generation-stage WESLEY SHA256 REVISION LOCKFILE SCRATCH [--step|--trace] [--dry-run] [--new-metadata]".into()));
        };
        let mut trial = Self {
            executable: Path::new(exe),
            pin: hex_id(pin, 64, "generator SHA-256")?,
            revision: hex_id(revision, 40, "build revision")?.as_ref(),
            lock: Path::new(lock),
            lock_digest: sha256(&read(Path::new(lock), LOCK_LIMIT, "lockfile")?),
            scratch: directory(Path::new(scratch))?,
            pace: Pace::Automatic,
            mode: Mode::Apply,
            seed: Seed::Both,
        };
        for option in options {
            match option.to_str() {
                Some("--step") if matches!(trial.pace, Pace::Automatic) => trial.pace = Pace::Step,
                Some("--trace") if matches!(trial.pace, Pace::Automatic) => {
                    trial.pace = Pace::Trace
                }
                Some("--dry-run") if trial.mode == Mode::Apply => trial.mode = Mode::DryRun,
                Some("--new-metadata") if matches!(trial.seed, Seed::Both) => {
                    trial.seed = Seed::ProductOnly
                }
                _ => return Err(Error::Usage("invalid generation-stage option".into())),
            }
        }
        Ok(trial)
    }

    fn capture(&self, root: PathBuf, recipe: Recipe) -> Result<Images, Error> {
        let generation = Generation {
            root,
            scratch: self.scratch.clone(),
            recipe,
            executable: self.executable,
            pin: self.pin.as_ref(),
            revision: self.revision,
            lock: self.lock,
        };
        let emission = generation.capture()?;
        if emission
            .vector
            .pointer("/inputs/generator/lockSha256")
            .and_then(serde_json::Value::as_str)
            != Some(&self.lock_digest)
        {
            return Err(changed());
        }
        Images::from_emission(emission, &generation.recipe)
    }

    fn check_build(&self) -> Result<(), Error> {
        native::check_binary(self.executable, self.pin)?;
        if self.lock_digest != sha256(&read(self.lock, LOCK_LIMIT, "lockfile")?) {
            return Err(changed());
        }
        Ok(())
    }
}

fn changed() -> Error {
    Error::Usage("generation facts changed, restart fixture review".into())
}

fn proposal(trial: &Trial<'_>, root: &Path) -> Result<Images, Error> {
    let recipe = Recipe::parse(&read(&root.join("recipe.json"), RECIPE_LIMIT, "recipe")?)?;
    if recipe.root != "input.graphql"
        || recipe.documents.len() != 1
        || !matches!(recipe.target, Target::LeBinaryRust)
        || recipe.out != PRODUCT
        || recipe.metadata_out.as_deref() != Some(META)
    {
        return Err(Error::Usage("recipe outside fixed fixture profile".into()));
    }
    trial.capture(root.join("source"), recipe)
}

pub(crate) fn run(args: &[OsString]) -> Result<(), Error> {
    let trial = Trial::parse(args)?;
    progress::require_idle(&Snapshot::open_root(&trial.scratch)?)?;
    let old = fixture::baseline(&trial)?;
    let fixture = Fixture::seed(&trial.scratch, &old)?;
    trial.pace.barrier("seeded")?;
    let before = fixture.snapshot()?;
    Fixture::check_layout(&before)?;
    let mut names = Names::default();
    names.output(PRODUCT)?;
    names.output(META)?;
    let prior = Vector::prior(
        &fixture.root.join("state/vector.json"),
        sha256(&old.vector).as_ref(),
        &mut names,
    )?;
    let disk = Snapshot::capture(&fixture.root.join("output"), &names, &[])?;
    let new = proposal(&trial, &fixture.root)?;
    let decision = plan(Some(&prior), &disk, &new.records);
    trial.check_build()?;
    if fixture.snapshot()? != before {
        return Err(changed());
    }
    report(&decision)?;
    if old.vector == new.vector {
        return Ok(());
    }
    if trial.mode == Mode::DryRun {
        return Err(Error::Usage("generation changes pending".into()));
    }
    let transaction = transaction::Transaction::new(&fixture, &old, &new, &decision)?;
    trial.pace.barrier("planned")?;
    transaction.commit(&trial, before)
}
