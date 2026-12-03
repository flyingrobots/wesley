//! Capability ABI versions and compatibility ranges.

use std::fmt;

/// Stable name of the first Wesley capability ABI.
pub const WESLEY_CAPABILITY_ABI: &str = "wesley-capability-abi";

/// Current capability ABI version supported by the Rust host policy layer.
pub const CURRENT_CAPABILITY_ABI_VERSION: CapabilityContractVersion =
    CapabilityContractVersion::new(0, 1, 0);

/// Semver-like capability contract version.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityContractVersion {
    /// Major version.
    pub major: u64,
    /// Minor version.
    pub minor: u64,
    /// Patch version.
    pub patch: u64,
}

impl CapabilityContractVersion {
    /// Builds a capability contract version.
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for CapabilityContractVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Capability ABI version range required by a module target.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilityVersionRequirement {
    /// Capability ABI name.
    pub abi: String,
    /// Inclusive minimum ABI version.
    pub minimum: CapabilityContractVersion,
    /// Exclusive maximum ABI version.
    pub maximum_exclusive: CapabilityContractVersion,
}

impl CapabilityVersionRequirement {
    /// Builds a capability ABI range.
    pub fn new(
        abi: impl Into<String>,
        minimum: CapabilityContractVersion,
        maximum_exclusive: CapabilityContractVersion,
    ) -> Self {
        Self {
            abi: abi.into(),
            minimum,
            maximum_exclusive,
        }
    }

    /// Returns the current first-profile compatibility range.
    pub fn current() -> Self {
        Self::new(
            WESLEY_CAPABILITY_ABI,
            CURRENT_CAPABILITY_ABI_VERSION,
            CapabilityContractVersion::new(0, 2, 0),
        )
    }

    /// Whether the named ABI version satisfies this range.
    pub fn allows(&self, abi: &str, version: CapabilityContractVersion) -> bool {
        self.abi == abi && self.minimum <= version && version < self.maximum_exclusive
    }
}

impl fmt::Display for CapabilityVersionRequirement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} >={} <{}",
            self.abi, self.minimum, self.maximum_exclusive
        )
    }
}
