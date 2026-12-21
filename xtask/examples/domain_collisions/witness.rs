//! One frozen WS01 recipe. The input tree cannot choose which file to exempt.

use super::{Ownership, digest, inventory};
use std::{io, path::Path};
use wesley_emit_rust::{GENERATOR_VERSION, emit_rust};

const SDL: &str = include_str!("../../../docs/rfc/collision-corpus/fixtures/domain.graphql");
const INPUT: &str = "64b36a6efc7d39e01ed046e97884c80c15a2579eefe16058310dae8976288a62";
const OUTPUT: &str = "143116101486198ec6f932ff9ab041b47523b54b2fe27f5e16378e148523469e";
const MANIFEST: &str = "37b7162c3ae41806a856663a9cdb7ab3bb959ad1df001ab94799ea5aac794390";

pub(super) enum Witness {
    Unknown(&'static str),
    Regenerated(String),
}

impl Witness {
    pub(super) fn verify(root: &Path, schema: &str, sdl: &str, policy: Ownership) -> Self {
        if matches!(policy, Ownership::Unknown) {
            return Self::Unknown("no_verification");
        }
        if schema != "corpus/domain.graphql" || sdl != SDL || digest(SDL.as_bytes()) != INPUT {
            return Self::Unknown("input_changed");
        }
        match inventory::read(root, "SHA256SUMS") {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Self::Unknown("manifest_missing");
            }
            Err(_) => return Self::Unknown("manifest_unreadable"),
            Ok(bytes) if digest(&bytes) != MANIFEST => return Self::Unknown("manifest_changed"),
            Ok(_) => {}
        }
        // Each pass starts with only the compiled-in, independently pinned
        // SDL. The pure emitter has no filesystem inputs or output directory.
        let regenerate = || wesley_core::lower_schema_sdl(SDL).map(|ir| emit_rust(&ir));
        match (regenerate(), regenerate()) {
            (Ok(first), Ok(second))
                if GENERATOR_VERSION == "0.4.0-alpha.2"
                    && first == second
                    && digest(first.as_bytes()) == OUTPUT =>
            {
                Self::Regenerated(first)
            }
            _ => Self::Unknown("regeneration_unverified"),
        }
    }

    pub(super) fn exclusion(&self, path: &str, bytes: &[u8]) -> Result<(), &'static str> {
        match self {
            Self::Unknown(reason) => Err(reason),
            Self::Regenerated(_) if path != "corpus/generated.rs" => Err("outside_recipe"),
            Self::Regenerated(output) if bytes == output.as_bytes() => Ok(()),
            Self::Regenerated(_) => Err("output_changed"),
        }
    }
}
