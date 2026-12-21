//! Append-only recovery cursor outside the v1 fixture. A complete intent
//! admits only its exact before image or the one projected transition.
//! A partial record never grants permission to remove anything.

use super::{Fixture, Pace, canonical_bytes, changed, fixture::sync, sha256};
use crate::Error;
use rustix::fs::{AtFlags, Mode, OFlags, openat, statat, unlinkat};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs::File,
    io::Write,
    os::unix::fs::{FileExt, MetadataExt},
};

const NAME: &str = ".generation-recovery";
const LIMIT: usize = 32_768;

fn failure(error: impl std::error::Error + Send + Sync + 'static) -> Error {
    Error::with_source("cannot persist fixture recovery", error)
}

pub(super) fn present(parent: &File) -> Result<bool, Error> {
    match statat(parent, NAME, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(_) => Ok(true),
        Err(rustix::io::Errno::NOENT) => Ok(false),
        Err(error) => Err(failure(error)),
    }
}

pub(super) fn require_idle(parent: &File) -> Result<(), Error> {
    if present(parent)? {
        return Err(Error::Usage("unfinished generation state".into()));
    }
    Ok(())
}

/// A rollback freezes the published prefix it is undoing. Index counts
/// completed operations on the selected route, including cleanup.
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Cursor(pub(super) Option<usize>, pub(super) usize);

impl Cursor {
    pub(super) fn next(self) -> Result<Self, Error> {
        Ok(Self(self.0, self.1.checked_add(1).ok_or_else(changed)?))
    }
}

#[derive(Clone, Deserialize, Serialize, PartialEq, Eq)]
pub(super) struct Record(
    pub(super) Cursor,
    pub(super) String,
    pub(super) Option<String>,
);

impl Record {
    fn validate(&self) -> Result<(), Error> {
        let Self(Cursor(cut, index), before, after) = self;
        let digest = |s: &str| {
            s.len() == 64
                && s.bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        };
        if cut.is_some_and(|n| n > 10)
            || *index > 15
            || !digest(before)
            || after.as_deref().is_some_and(|s| !digest(s))
        {
            return Err(changed());
        }
        Ok(())
    }
}

#[must_use]
pub(super) struct Progress<'a> {
    parent: &'a File,
    file: File,
    mode: u32,
    prefix: Vec<u8>,
    chain: String,
    last: Option<Record>,
}

impl<'a> Progress<'a> {
    pub(super) fn begin(fixture: &'a Fixture, subject: &str) -> Result<Self, Error> {
        Self::open(fixture, subject, OFlags::CREATE | OFlags::EXCL)
    }

    fn open(fixture: &'a Fixture, subject: &str, extra: OFlags) -> Result<Self, Error> {
        let parent = &fixture.parent;
        let flags = OFlags::RDWR
            | OFlags::CLOEXEC
            | OFlags::APPEND
            | OFlags::NOFOLLOW
            | OFlags::NONBLOCK
            | extra;
        let file =
            File::from(openat(parent, NAME, flags, Mode::RUSR | Mode::WUSR).map_err(failure)?);
        let meta = file.metadata().map_err(failure)?;
        if !meta.is_file() || meta.nlink() != 1 {
            return Err(changed());
        }
        let chain = sha256(&canonical_bytes(&json!([
            "WG04",
            subject,
            meta.dev(),
            meta.ino(),
            meta.mode()
        ]))?);
        Ok(Self {
            parent,
            file,
            mode: meta.mode(),
            prefix: Vec::new(),
            chain,
            last: None,
        })
    }

    fn contents(&self) -> Result<Vec<u8>, Error> {
        let meta = self.file.metadata().map_err(failure)?;
        let stat = statat(self.parent, NAME, AtFlags::SYMLINK_NOFOLLOW).map_err(failure)?;
        let size = usize::try_from(meta.len()).map_err(|_| changed())?;
        if size > LIMIT
            || meta.nlink() != 1
            || stat.st_ino != meta.ino()
            || i128::from(stat.st_dev) != i128::from(meta.dev())
            || meta.mode() != self.mode
        {
            return Err(changed());
        }
        let mut bytes = vec![0; size];
        self.file.read_exact_at(&mut bytes, 0).map_err(failure)?;
        Ok(bytes)
    }

    pub(super) fn check(&self) -> Result<(), Error> {
        if self.contents()? != self.prefix {
            return Err(changed());
        }
        Ok(())
    }

    fn encode(&mut self, record: &Record) -> Result<Vec<u8>, Error> {
        record.validate()?;
        self.chain = sha256(&canonical_bytes(&json!([self.chain, record]))?);
        canonical_bytes(&json!([1, record, self.chain]))
    }

    pub(super) fn resume(fixture: &'a Fixture, subject: &str) -> Result<(Self, Record), Error> {
        super::fixture::single_file(&fixture.parent, NAME)?;
        let mut log = Self::open(fixture, subject, OFlags::empty())?;
        let bytes = log.contents()?;
        let mut last = None;
        for line in bytes.split_inclusive(|b| *b == b'\n') {
            let (_, record, _): (u8, Record, String) =
                serde_json::from_slice(line).map_err(|_| changed())?;
            if last.is_none() && (record.0 != Cursor::default() || record.2.is_some()) {
                return Err(changed());
            }
            if log.encode(&record)? != line {
                return Err(changed());
            }
            last = Some(record);
        }
        log.prefix = bytes;
        log.check()?;
        log.last.clone_from(&last);
        Ok((log, last.ok_or_else(changed)?))
    }

    pub(super) fn resync(&self, pace: Pace) -> Result<(), Error> {
        self.file.sync_all().map_err(failure)?;
        pace.trace("restart-log-synced")?;
        self.check()
    }

    pub(super) fn append(&mut self, record: Record, pace: Pace) -> Result<(), Error> {
        self.persist(record, pace, "record-synced")
    }

    pub(super) fn persist(
        &mut self,
        record: Record,
        pace: Pace,
        synced: &str,
    ) -> Result<(), Error> {
        self.check()?;
        let first = self.prefix.is_empty();
        // An interrupted retry must not consume log capacity merely for
        // re-observing the same exact checkpoint or pending operation.
        if self.last.as_ref() != Some(&record) {
            let row = self.encode(&record)?;
            if row.len() > LIMIT.saturating_sub(self.prefix.len()) {
                return Err(changed());
            }
            self.file.write_all(&row).map_err(failure)?;
            self.prefix.extend(row);
            self.last = Some(record);
            pace.trace("record-written")?;
        }
        self.file.sync_all().map_err(failure)?;
        if first {
            pace.trace("record-file-synced")?;
            sync(self.parent)?;
        }
        pace.trace(synced)?;
        self.check()
    }

    pub(super) fn finish(self, pace: Pace) -> Result<(), Error> {
        self.check()?;
        unlinkat(self.parent, NAME, AtFlags::empty()).map_err(failure)?;
        pace.trace("progress-removed")?;
        sync(self.parent)?;
        pace.trace("parent-synced")
    }
}
