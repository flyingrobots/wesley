//! Compare one bounded checkout against independently supplied native inputs.
//! Never use candidate paths for filesystem access or process arguments.

mod replay;

use super::{Names, Snapshot, Vector};
use crate::{
    Error,
    generation_inputs::{
        LOCK_LIMIT, RECIPE_LIMIT, canonical_bytes,
        closure::{self, Closure},
        hex_id, read,
        recipe::Recipe,
        sha256,
    },
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    io::{self, Write},
    path::Path,
};

const VECTOR: &str = "vector.json";
const USAGE: &str = "expected generation-verify consistency CHECKOUT SOURCE RECIPE SHA256 VERSION REVISION LOCKFILE or reproduce with WESLEY SCRATCH appended";

enum Tier<'a> {
    Consistency,
    Reproduce {
        executable: &'a Path,
        scratch: &'a Path,
    },
}

struct Request<'a> {
    checkout: &'a Path,
    source: &'a Path,
    recipe: &'a Path,
    digest: &'a str,
    version: &'a str,
    revision: &'a str,
    lock: &'a Path,
    tier: Tier<'a>,
}

impl<'a> Request<'a> {
    fn parse(args: &'a [OsString]) -> Result<Self, Error> {
        let usage = || Error::Usage(USAGE.into());
        let [
            mode,
            checkout,
            source,
            recipe,
            digest,
            version,
            revision,
            lock,
            extra @ ..,
        ] = args
        else {
            return Err(usage());
        };
        let tier = match (mode.to_str(), extra) {
            (Some("consistency"), []) => Tier::Consistency,
            (Some("reproduce"), [exe, scratch]) => Tier::Reproduce {
                executable: Path::new(exe),
                scratch: Path::new(scratch),
            },
            _ => return Err(usage()),
        };
        let version = version
            .to_str()
            .filter(|v| v.len() <= 128)
            .ok_or_else(usage)?;
        semver::Version::parse(version)
            .map_err(|error| Error::Usage(format!("invalid generator version pin: {error}")))?;
        Ok(Self {
            checkout: Path::new(checkout),
            source: Path::new(source),
            recipe: Path::new(recipe),
            digest: hex_id(digest, 64, "generator SHA-256")?,
            version,
            revision: hex_id(revision, 40, "build revision")?,
            lock: Path::new(lock),
            tier,
        })
    }

    fn snapshot(&self) -> Result<Snapshot, Error> {
        let mut external = vec![self.source, self.recipe, self.lock];
        if let Tier::Reproduce {
            executable,
            scratch,
        } = self.tier
        {
            if !executable.is_file() {
                return Err(Error::Usage("expected generator file".into()));
            }
            external.extend([executable, scratch]);
        }
        Snapshot::inspect(self.checkout, &external)
    }

    fn unchanged(&self, before: &Snapshot) -> Result<(), Error> {
        if &self.snapshot()? != before {
            return Err(Error::Usage("checkout changed during verification".into()));
        }
        Ok(())
    }
}

struct Inputs {
    recipe: Recipe,
    recipe_bytes: Vec<u8>,
    source: Closure,
    lock_digest: String,
}

impl Inputs {
    fn capture(req: &Request<'_>) -> Result<Self, Error> {
        let recipe_bytes = read(req.recipe, RECIPE_LIMIT, "recipe")?;
        let recipe = Recipe::parse(&recipe_bytes)?;
        let source = closure::capture(&super::super::directory(req.source)?, &recipe)?;
        let lock_digest = sha256(&read(req.lock, LOCK_LIMIT, "lockfile")?);
        Ok(Self {
            recipe,
            recipe_bytes,
            source,
            lock_digest,
        })
    }

    fn unchanged(&self, req: &Request<'_>) -> Result<(), Error> {
        let after = Self::capture(req)?;
        if self.recipe_bytes != after.recipe_bytes
            || self.lock_digest != after.lock_digest
            || self.source.documents != after.source.documents
        {
            return Err(Error::Usage(
                "trusted inputs changed during verification".into(),
            ));
        }
        Ok(())
    }

    // The schema and WG02 admission check the fixed profile, emitter, templates,
    // mappings and inventory. Only regeneration can establish L1 and registryHash.
    fn agrees(&self, req: &Request<'_>, vector: &Vector) -> bool {
        let expected = [
            ("sdlDigest", json!(self.source.digest)),
            ("root", json!(self.recipe.root)),
            ("documents", json!(self.source.documents)),
            ("mergedSha256", json!(sha256(self.source.sdl.as_bytes()))),
            ("options", self.recipe.options()),
            ("target", json!(self.recipe.target.command())),
            (
                "generator",
                json!({"name":"wesley","version":req.version,"sha256":req.digest,
                "revision":req.revision,"lockSha256":self.lock_digest}),
            ),
        ];
        expected
            .iter()
            .all(|(key, value)| vector.inputs.get(*key) == Some(value))
    }
}

#[derive(Default)]
struct Comparison {
    differences: BTreeSet<String>,
    runs: Vec<Value>,
    nondeterministic: bool,
}

impl Comparison {
    fn consistency(req: &Request<'_>, inputs: &Inputs, disk: &Snapshot) -> Result<Self, Error> {
        let mut names = Names::default();
        names.output(&inputs.recipe.out)?;
        if let Some(path) = &inputs.recipe.metadata_out {
            names.output(path)?;
        }
        let bytes = disk
            .bytes(VECTOR)
            .ok_or_else(|| Error::Usage("missing vector.json".into()))?;
        // A file in one inventory may replace a directory in the other. Validate
        // them separately so a cross-inventory change is reported as drift.
        let vector = Vector::canonical(bytes, &mut Names::default())?;
        let mut result = Self::default();
        if !inputs.agrees(req, &vector) {
            result.differences.insert(VECTOR.into());
        }
        result.check_tree(disk, inputs, &vector);
        Ok(result)
    }

    fn check_tree(&mut self, disk: &Snapshot, inputs: &Inputs, vector: &Vector) {
        let mut expected = BTreeMap::new();
        for (name, record) in &vector.files {
            expected.insert(format!("generated/{name}"), Some(record.sha256.as_str()));
        }
        for (name, doc) in &inputs.source.documents {
            expected.insert(
                format!("source/{name}"),
                doc.get("sha256").and_then(Value::as_str),
            );
        }
        let actual: BTreeMap<_, _> = disk
            .members()
            .filter(|p| matches!(p.split('/').next(), Some("source" | "generated")))
            .map(|p| (p.to_owned(), disk.files.get(p).map(String::as_str)))
            .collect();
        self.compare_entries(expected, &actual);

        // The trusted recipe fixes membership and kinds independently of any
        // candidate digest. Some(()) means a required file of unknown content.
        let required = std::iter::once(&inputs.recipe.out)
            .chain(inputs.recipe.metadata_out.iter())
            .map(|name| (format!("generated/{name}"), Some(())))
            .collect();
        let observed = actual
            .into_iter()
            .filter(|(path, _)| path == "generated" || path.starts_with("generated/"))
            .map(|(path, digest)| (path, digest.map(|_| ())))
            .collect();
        self.compare_entries(required, &observed);
    }

    fn compare_entries<T: PartialEq>(
        &mut self,
        mut expected: BTreeMap<String, Option<T>>,
        actual: &BTreeMap<String, Option<T>>,
    ) {
        // A directory and an absent entry are distinct, even if neither has a digest.
        let mut parents = BTreeSet::new();
        for path in expected.keys() {
            parents.extend(
                path.match_indices('/')
                    .filter_map(|(i, _)| path.get(..i).map(str::to_owned)),
            );
        }
        expected.extend(parents.into_iter().map(|p| (p, None)));
        for path in actual.keys().chain(expected.keys()) {
            if actual.get(path) != expected.get(path) {
                self.differences.insert(path.clone());
            }
        }
    }

    fn report(&self) -> Result<(), Error> {
        let result = if self.nondeterministic {
            "nondeterministic"
        } else if self.differences.is_empty() {
            "clean"
        } else {
            "drift"
        };
        let tier = if self.runs.is_empty() {
            "consistency"
        } else {
            "reproduce"
        };
        let mut report = json!({
            "_schema":{"id":"generation.verification","version":"1.0.0"},
            "event":"generation.verification","tier":tier,"result":result,
            "differences":self.differences,"runs":self.runs
        });
        report.sort_all_objects();
        io::stdout()
            .lock()
            .write_all(&canonical_bytes(&report)?)
            .map_err(|error| Error::with_source("cannot write verification report", error))?;
        if result != "clean" {
            return Err(Error::CheckFailed {
                check: "generation verification".into(),
                failures: vec![],
            });
        }
        Ok(())
    }
}

fn evaluate(req: &Request<'_>, disk: &Snapshot) -> Result<Comparison, Error> {
    let inputs = Inputs::capture(req)?;
    let mut result = Comparison::consistency(req, &inputs, disk)?;
    if let Tier::Reproduce {
        executable,
        scratch,
    } = req.tier
    {
        let generator = super::super::native::Generator::pinned(
            executable,
            req.digest,
            req.revision,
            inputs.lock_digest.clone(),
        )?;
        let replay = replay::Replay::new(&generator, &inputs);
        replay.compare(req, disk, scratch, &mut result)?;
    }
    inputs.unchanged(req)?;
    Ok(result)
}

pub(crate) fn run(args: &[OsString]) -> Result<(), Error> {
    let req = Request::parse(args)?;
    let before = req.snapshot()?;
    let comparison = evaluate(&req, &before);
    // Also check the tree on refusals and child failures, before emitting any report.
    req.unchanged(&before)?;
    comparison?.report()
}
