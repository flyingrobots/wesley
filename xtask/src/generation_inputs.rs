//! Advisory generation input vectors for a separately pinned native Wesley.

use crate::Error;
use std::ffi::OsString;

pub(super) fn run(_args: &[OsString]) -> Result<(), Error> {
    Err(Error::Usage(
        "generation-inputs is not implemented yet (#1175)".into(),
    ))
}
