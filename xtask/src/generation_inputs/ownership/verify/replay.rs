//! Two private native runs, including all intermediates that can vary even
//! when the requested inventory omits metadata.

use super::{Comparison, Inputs, Request, Snapshot, VECTOR, Vector, canonical_bytes};
use crate::{
    Error,
    generation_inputs::{directory, native::Generator, sha256},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs::Permissions, os::unix::fs::PermissionsExt, path::Path};

fn products(inputs: &Inputs) -> Vec<String> {
    let mut paths = vec![
        "l1.json".into(),
        "metadata".into(),
        inputs.recipe.primary_path(),
    ];
    paths.extend(inputs.recipe.template_path());
    paths
}

fn in_private_root<T>(
    scratch: &Path,
    run: impl FnOnce(&Path) -> Result<T, Error>,
) -> Result<T, Error> {
    let dir = tempfile::Builder::new()
        .permissions(Permissions::from_mode(0o700))
        .tempdir_in(scratch)
        .map_err(|e| Error::with_source("cannot create verification root", e))?;
    let result = run(dir.path());
    dir.close()
        .map_err(|e| Error::with_source("cannot remove verification root", e))?;
    result
}

struct Observation {
    vector: Vec<u8>,
    stage: Snapshot,
}

impl Observation {
    fn inventory<'a>(&'a self, inputs: &'a Inputs) -> Result<BTreeMap<&'a str, &'a [u8]>, Error> {
        let mut files = BTreeMap::new();
        let product = self
            .stage
            .bytes(&inputs.recipe.primary_path())
            .ok_or_else(|| Error::Usage("missing staged product".into()))?;
        files.insert(inputs.recipe.out.as_str(), product);
        if let Some((_, name)) = inputs.recipe.toml() {
            let template = self
                .stage
                .bytes(&format!("bundle/{name}"))
                .ok_or_else(|| Error::Usage("missing staged TOML starter".into()))?;
            files.insert(name, template);
        }
        if let Some(name) = &inputs.recipe.metadata_out {
            let metadata = self
                .stage
                .bytes("metadata")
                .ok_or_else(|| Error::Usage("missing staged metadata".into()))?;
            files.insert(name.as_str(), metadata);
        }
        Ok(files)
    }

    fn same_generation(&self, other: &Self, inputs: &Inputs) -> bool {
        self.vector == other.vector
            && products(inputs)
                .iter()
                .all(|path| self.stage.bytes(path) == other.stage.bytes(path))
    }

    fn compare_checkout(
        &self,
        inputs: &Inputs,
        disk: &Snapshot,
        result: &mut Comparison,
    ) -> Result<(), Error> {
        if disk.bytes(VECTOR) != Some(self.vector.as_slice()) {
            result.differences.insert(VECTOR.into());
        }
        let mut files = BTreeMap::new();
        for (name, bytes) in self.inventory(inputs)? {
            let path = format!("generated/{name}");
            if disk.bytes(&path) != Some(bytes) {
                result.differences.insert(path);
            }
            files.insert(name, sha256(bytes));
        }
        result
            .runs
            .push(json!({"vectorSha256":sha256(&self.vector),"files":files}));
        Ok(())
    }
}

fn staging(path: &Path, inputs: &Inputs) -> Result<Snapshot, Error> {
    let tree = Snapshot::inspect(path, &[])?;
    let required = products(inputs);
    let mut receipts = 0_u8;
    for member in tree.members() {
        match member {
            ".parley-vous"
            | ".parley-vous/.gitignore"
            | ".parley-vous/receipts"
            | "input.graphql" => (),
            "bundle" if inputs.recipe.toml().is_some() => (),
            name if required.iter().any(|p| p == name) => (),
            name if name
                .strip_prefix(".parley-vous/receipts/")
                .is_some_and(|file| file.ends_with(".jsonl") && !file.contains('/'))
                && tree.bytes(name).is_some() =>
            {
                receipts = receipts.saturating_add(1)
            }
            _ => return Err(Error::Usage(format!("unexpected staging entry {member}"))),
        }
    }
    if receipts != 2
        || tree.bytes(".parley-vous/.gitignore") != Some(b"*\n")
        || tree.bytes("input.graphql") != Some(inputs.source.sdl.as_bytes())
        || required.iter().any(|path| tree.bytes(path).is_none())
    {
        return Err(Error::Usage("incomplete staging inventory".into()));
    }
    Ok(tree)
}

pub(super) struct Replay<'a> {
    generator: &'a Generator<'a>,
    inputs: &'a Inputs,
}

impl<'a> Replay<'a> {
    pub(super) const fn new(generator: &'a Generator<'a>, inputs: &'a Inputs) -> Self {
        Self { generator, inputs }
    }

    fn observe(&self, root: &Path, req: &Request<'_>) -> Result<Observation, Error> {
        if Snapshot::inspect(root, &[])?.members().next().is_some() {
            return Err(Error::Usage("expected empty verification root".into()));
        }
        let mut value: Value = self
            .generator
            .observe(root, &self.inputs.recipe, &self.inputs.source)?
            .vector;
        if value
            .pointer("/inputs/generator/version")
            .and_then(Value::as_str)
            != Some(req.version)
        {
            return Err(Error::Usage("generator version mismatch".into()));
        }
        value.sort_all_objects();
        let vector = canonical_bytes(&value)?;
        let admitted = Vector::generated(value)?;
        let observed = Observation {
            vector,
            stage: staging(root, self.inputs)?,
        };
        for (name, bytes) in observed.inventory(self.inputs)? {
            if admitted
                .files
                .get(name)
                .is_none_or(|record| record.sha256 != sha256(bytes))
            {
                return Err(Error::Usage(format!("unstable staging output at {name}")));
            }
        }
        Ok(observed)
    }

    pub(super) fn compare(
        &self,
        req: &Request<'_>,
        disk: &Snapshot,
        scratch: &Path,
        result: &mut Comparison,
    ) -> Result<(), Error> {
        let scratch = directory(scratch)?;
        disk.require_external(&scratch)?;
        in_private_root(&scratch, |first| {
            in_private_root(&scratch, |second| {
                let left = self.observe(first, req)?;
                req.unchanged(disk)?;
                self.inputs.unchanged(req)?;
                let right = self.observe(second, req)?;
                if left.stage != staging(first, self.inputs)? {
                    return Err(Error::Usage(
                        "first regeneration changed during second run".into(),
                    ));
                }
                result.nondeterministic = !left.same_generation(&right, self.inputs);
                left.compare_checkout(self.inputs, disk, result)?;
                right.compare_checkout(self.inputs, disk, result)
            })
        })
    }
}
