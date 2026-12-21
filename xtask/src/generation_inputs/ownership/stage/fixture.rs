//! A fresh fixture owns its directory descriptors and independent prior pin.
//! Compiler receipts and temporary generation always stay outside this tree.

use super::{
    META, PRODUCT, Recipe, Seed, Trial, VECTOR, Vector, canonical_bytes, changed, native, sha256,
};
use crate::{
    Error,
    generation_inputs::ownership::{Names, Snapshot},
};
use rustix::fs::{Mode, OFlags, mkdirat, openat};
use serde_json::json;
use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

pub(super) struct Images {
    pub(super) product: Vec<u8>,
    pub(super) metadata: Option<Vec<u8>>,
    pub(super) vector: Vec<u8>,
    pub(super) records: Vector,
}

impl Images {
    pub(super) fn from_emission(
        emission: native::Emission,
        recipe: &Recipe,
    ) -> Result<Self, Error> {
        let vector = canonical_bytes(&emission.vector)?;
        let records = Vector::generated(emission.vector)?;
        let product = emission.product;
        let metadata = recipe.metadata_out.as_ref().map(|_| emission.metadata);
        if !records
            .files
            .get(PRODUCT)
            .is_some_and(|record| record.sha256 == sha256(&product))
            || records.files.get(META).map(|record| &record.sha256)
                != metadata.as_deref().map(sha256).as_ref()
        {
            return Err(Error::Usage("native bytes disagree with vector".into()));
        }
        Ok(Self {
            product,
            metadata,
            vector,
            records,
        })
    }
}

fn recipe(seed: Seed) -> Result<Vec<u8>, Error> {
    let mut value = json!({
        "root":"input.graphql", "documents":[{"path":"input.graphql","imports":[]}],
        "target":"le-binary-rust", "out":PRODUCT
    });
    if matches!(seed, Seed::Both) {
        value["metadataOut"] = json!(META);
    }
    value.sort_all_objects();
    canonical_bytes(&value)
}

pub(super) fn baseline(trial: &Trial<'_>) -> Result<Images, Error> {
    let source = tempfile::tempdir_in(&trial.scratch)
        .map_err(|error| Error::with_source("cannot seed baseline", error))?;
    let dir = File::open(source.path()).map_err(failure)?;
    create(&dir, "input.graphql", b"type Parcel { count: Int! }\n")?;
    let old = trial.capture(
        source.path().to_owned(),
        Recipe::parse(&recipe(trial.seed)?)?,
    );
    source.close().map_err(failure)?;
    old
}

fn failure(error: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::with_source("cannot initialize or sync fixture", error)
}

fn directory(parent: &File, name: &str) -> Result<File, Error> {
    mkdirat(parent, name, Mode::RWXU)
        .map_err(|error| Error::with_source("cannot create fixture directory", error))?;
    let flags = OFlags::RDONLY | OFlags::CLOEXEC | OFlags::DIRECTORY | OFlags::NOFOLLOW;
    openat(parent, name, flags, Mode::empty())
        .map(File::from)
        .map_err(failure)
}

pub(super) fn create(dir: &File, name: &str, bytes: &[u8]) -> Result<File, Error> {
    let flags = OFlags::RDWR | OFlags::CLOEXEC | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW;
    let mut file = File::from(
        openat(dir, name, flags, Mode::RUSR | Mode::WUSR)
            .map_err(|error| Error::with_source(format!("cannot create {name}"), error))?,
    );
    file.write_all(bytes).map_err(failure)?;
    file.sync_all().map_err(failure)?;
    Ok(file)
}

pub(super) fn sync(dir: &File) -> Result<(), Error> {
    rustix::fs::fsync(dir).map_err(failure)
}

pub(super) struct Fixture {
    pub(super) root: PathBuf,
    dir: File,
    pub(super) output: File,
    pub(super) state: File,
    pub(super) writer: File,
}

impl Fixture {
    pub(super) fn seed(scratch: &Path, old: &Images) -> Result<Self, Error> {
        let parent = File::open(scratch).map_err(failure)?;
        let dir = directory(&parent, "fixture")?;
        let source = directory(&dir, "source")?;
        let output = directory(&dir, "output")?;
        let state = directory(&dir, "state")?;
        let writer = create(&state, "writer.lock", b"")?;
        create(
            &source,
            "input.graphql",
            b"type Parcel { count: String! }\n",
        )?;
        create(&dir, "recipe.json", &recipe(Seed::Both)?)?;
        create(&output, PRODUCT, &old.product)?;
        if let Some(metadata) = &old.metadata {
            create(&output, META, metadata)?;
        }
        create(&state, VECTOR, &old.vector)?;
        for directory in [&source, &output, &state, &dir, &parent] {
            sync(directory)?;
        }
        Ok(Self {
            root: scratch.join("fixture"),
            dir,
            state,
            output,
            writer,
        })
    }

    pub(super) fn snapshot(&self) -> Result<Snapshot, Error> {
        let tree = Snapshot::capture(&self.root, &Names::default(), &[])?;
        for (name, fd) in [
            ("", &self.dir),
            ("output", &self.output),
            ("state", &self.state),
            ("state/writer.lock", &self.writer),
        ] {
            if !tree.owns(name, fd)? {
                return Err(changed());
            }
        }
        Ok(tree)
    }

    pub(super) fn check_layout(tree: &Snapshot) -> Result<(), Error> {
        for name in tree.paths() {
            if name.starts_with("state/")
                && !matches!(name, "state/vector.json" | "state/writer.lock")
            {
                return Err(Error::Usage("unfinished generation state".into()));
            }
            if name.starts_with("output/") && !tree.files.contains_key(name) {
                return Err(Error::Usage("unexpected output directory".into()));
            }
        }
        Ok(())
    }
}
