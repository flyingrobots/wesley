//! The wire-version check used by targets before reading IR fields.

use std::fmt;

use crate::WesleyIR;

/// Version of the JSON IR that this crate writes, independent of its package version.
///
/// IR 1.2.0 records the schema's operation roots in `operationRoots`.
pub const IR_SCHEMA_VERSION: &str = "1.2.0";
/// Wire version that added enum-value directives. It does not record operation roots.
pub const IR_SCHEMA_VERSION_1_1: &str = "1.1.0";
/// Original wire version. It records neither enum-value directives nor operation roots.
pub const IR_SCHEMA_VERSION_1_0: &str = "1.0.0";

/// A target received IR whose version it does not support.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedIrVersion<'a> {
    /// The version read from the IR.
    pub received: &'a str,
}

impl fmt::Display for UnsupportedIrVersion<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unsupported IR version {:?}, expected {IR_SCHEMA_VERSION_1_0}, {IR_SCHEMA_VERSION_1_1} or {IR_SCHEMA_VERSION}",
            self.received
        )
    }
}

impl std::error::Error for UnsupportedIrVersion<'_> {}

impl WesleyIR {
    /// Checks the wire version before a target interprets the IR's fields.
    ///
    /// # Errors
    ///
    /// Returns the received version if the reader does not implement that version.
    pub fn ensure_supported_version(&self) -> Result<(), UnsupportedIrVersion<'_>> {
        if matches!(
            self.version.as_str(),
            IR_SCHEMA_VERSION_1_0 | IR_SCHEMA_VERSION_1_1 | IR_SCHEMA_VERSION
        ) {
            Ok(())
        } else {
            Err(UnsupportedIrVersion {
                received: &self.version,
            })
        }
    }
}
