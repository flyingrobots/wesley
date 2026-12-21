//! Read-only, three-way native ownership planning (RFC 0002 §2).

mod disk;
pub(crate) mod stage;
mod vector;
pub(crate) mod verify;

use super::{Generation, canonical_bytes};
use crate::Error;
use disk::{Names, Snapshot};
use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    io::{self, Write},
    path::Path,
};
use vector::{Record, Vector};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Reason {
    Preserve,
    Replace,
    LocalEdit,
    Review,
    Conflict,
    Adopt,
    Unowned,
    Restore,
    Prune,
    EditedRetired,
    Retire,
    Unexpected,
    Create,
}

impl Reason {
    fn classify(m: Option<&Record>, d: Option<&String>, r: Option<&Record>) -> Option<Self> {
        match (m, d, r) {
            (Some(m), Some(d), Some(r)) if m.sha256 == *d && r.sha256 == *d => Some(Self::Preserve),
            (Some(m), Some(d), Some(_)) if m.sha256 == *d => Some(Self::Replace),
            (Some(m), Some(_), Some(r)) if m.sha256 == r.sha256 => Some(Self::LocalEdit),
            (Some(_), Some(d), Some(r)) if r.sha256 == *d => Some(Self::Review),
            (Some(_), Some(_), Some(_)) => Some(Self::Conflict),
            (None, Some(d), Some(r)) if r.sha256 == *d => Some(Self::Adopt),
            (None, Some(_), Some(_)) => Some(Self::Unowned),
            (Some(_), None, Some(_)) => Some(Self::Restore),
            (Some(m), Some(d), None) if m.sha256 == *d => Some(Self::Prune),
            (Some(_), Some(_), None) => Some(Self::EditedRetired),
            (Some(_), None, None) => Some(Self::Retire),
            (None, Some(_), None) => Some(Self::Unexpected),
            (None, None, Some(_)) => Some(Self::Create),
            (None, None, None) => None,
        }
    }

    const fn blocks(self) -> bool {
        !matches!(
            self,
            Self::Preserve | Self::Replace | Self::Retire | Self::Create
        )
    }
}

struct Plan {
    report: Value,
    blocked: bool,
    reasons: std::collections::BTreeMap<String, Reason>,
}

fn plan(prior: Option<&Vector>, disk: &Snapshot, proposed: &Vector) -> Plan {
    let mut reasons = std::collections::BTreeMap::new();
    let mut paths = Vec::new();
    let mut changed_targets = Vec::new();
    let mut blocked = false;
    let mut names: BTreeSet<_> = proposed.files.keys().chain(disk.files.keys()).collect();
    if let Some(prior) = prior {
        names.extend(prior.files.keys());
    }
    for path in names {
        let m = prior.and_then(|v| v.files.get(path));
        let d = disk.files.get(path);
        let r = proposed.files.get(path);
        let Some(reason) = Reason::classify(m, d, r) else {
            continue;
        };
        if matches!((m,r), (Some(old),Some(new)) if old.target != new.target) {
            changed_targets.push(path);
        }
        blocked |= reason.blocks();
        reasons.insert(path.clone(), reason);
        paths.push(json!({
            "path":path, "reason":reason, "recorded":m, "diskSha256":d, "regenerated":r
        }));
    }
    blocked |= !changed_targets.is_empty();
    let mut report = json!({
        "_schema":{"id":"generation.ownership","version":"1.0.0"},
        "event":"generation.ownership", "blocked":blocked, "paths":paths,
        "priorSha256":prior.map(|v| &v.digest), "proposedSha256":proposed.digest,
        "inputChanges":proposed.changes(prior), "targetChanges":changed_targets
    });
    report.sort_all_objects();
    Plan {
        report,
        blocked,
        reasons,
    }
}

fn report(plan: &Plan) -> Result<(), Error> {
    io::stdout()
        .lock()
        .write_all(&canonical_bytes(&plan.report)?)
        .map_err(|error| Error::with_source("cannot write ownership report", error))?;
    if plan.blocked {
        return Err(Error::CheckFailed {
            check: "generation ownership".into(),
            failures: vec![],
        });
    }
    Ok(())
}

pub(crate) fn run(args: &[OsString]) -> Result<(), Error> {
    const USAGE: &str = "expected generation-ownership ROOT RECIPE WESLEY SHA256 REVISION LOCKFILE SCRATCH OUTPUT [PRIOR PRIOR_SHA256]";
    let usage = || Error::Usage(USAGE.into());
    let (native, extra) = args.split_at_checked(7).ok_or_else(usage)?;
    let [output, rest @ ..] = extra else {
        return Err(usage());
    };
    let generation = Generation::parse(native)?;
    if generation.recipe.toml().is_some() {
        return Err(Error::Usage("ownership requires a native v1 vector".into()));
    }
    let recipe_path = native.get(1).ok_or_else(usage)?;
    let mut protected = vec![
        generation.root.as_path(),
        Path::new(recipe_path),
        generation.executable,
        generation.lock,
        generation.scratch.as_path(),
    ];
    let mut names = Names::default();
    names.output(&generation.recipe.out)?;
    if let Some(meta) = &generation.recipe.metadata_out {
        names.output(meta)?;
    }
    let prior = match rest {
        [] => None,
        [path, pin] => {
            protected.push(Path::new(path));
            Some(Vector::prior(Path::new(path), pin, &mut names)?)
        }
        _ => return Err(usage()),
    };
    let output = Path::new(output);
    let before = Snapshot::capture(output, &names, &protected)?;
    let proposed = Vector::generated(generation.freeze()?)?;
    if before != Snapshot::capture(output, &names, &protected)? {
        return Err(Error::Usage("output tree changed during generation".into()));
    }
    report(&plan(prior.as_ref(), &before, &proposed))
}
