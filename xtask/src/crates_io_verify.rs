//! Verify crates.io sparse-index presence, ownership, and `.crate` SHA-256 checksums.

mod adapters;

pub(crate) use adapters::{CargoCratePackager, CurlCratesIoClient};
use serde::Deserialize;
use std::fmt;

/// Authorized crates.io owner logins (users or teams) permitted to own Wesley crates.
pub(crate) const AUTHORIZED_CRATES_IO_OWNERS: &[&str] = &["flyingrobots"];

const CRATES_IO_API_BASE: &str = "https://crates.io/api/v1";
const CRATES_IO_SPARSE_INDEX_BASE: &str = "https://index.crates.io";

/// Endpoints used to query crates.io metadata and its sparse index.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CratesIoEndpoints {
    pub(crate) api_base: String,
    pub(crate) sparse_index_base: String,
}

impl CratesIoEndpoints {
    /// Returns the production crates.io endpoints.
    pub(crate) fn crates_io() -> Self {
        Self {
            api_base: CRATES_IO_API_BASE.to_owned(),
            sparse_index_base: CRATES_IO_SPARSE_INDEX_BASE.to_owned(),
        }
    }
}

/// Verified crates.io metadata for an already-indexed crate version.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct VerifiedIndexedCrate {
    pub(crate) owners: Vec<String>,
    pub(crate) cksum: String,
}

/// Outcome of querying crates.io for a target crate version.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum IndexedCrateStatus {
    /// The crate or target version does not exist in the crates.io sparse index.
    NotIndexed,
    /// The target version exists and passed owner and archive checksum verification.
    Verified(VerifiedIndexedCrate),
}

/// Raw HTTP response returned by `CratesIoHttpPort`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HttpResponse {
    pub(crate) status: u16,
    pub(crate) body: String,
}

/// Fail-closed verification errors for crates.io ownership and checksum checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum VerificationError {
    InvalidCrateName {
        crate_name: String,
        reason: String,
    },
    HttpTransport {
        url: String,
        detail: String,
    },
    InvalidResponse {
        url: String,
        detail: String,
    },
    UnexpectedHttpStatus {
        url: String,
        status: u16,
        body_preview: String,
    },
    MalformedIndex {
        crate_name: String,
        detail: String,
    },
    DuplicateIndexEntry {
        crate_name: String,
        version: String,
    },
    YankedVersion {
        crate_name: String,
        version: String,
    },
    InvalidChecksum {
        crate_name: String,
        version: String,
        cksum: String,
    },
    MalformedOwners {
        crate_name: String,
        detail: String,
    },
    UnauthorizedOwners {
        crate_name: String,
        observed: Vec<String>,
        expected: Vec<String>,
    },
    LocalArchive {
        crate_name: String,
        version: String,
        detail: String,
    },
    ChecksumMismatch {
        crate_name: String,
        version: String,
        indexed_cksum: String,
        local_cksum: String,
    },
}

impl VerificationError {
    /// Returns true only for transient transport or server errors that may succeed on retry.
    pub(crate) fn is_retryable(&self) -> bool {
        match self {
            Self::HttpTransport { .. } => true,
            Self::UnexpectedHttpStatus { status, .. } => {
                *status == 429 || (500..=599).contains(status)
            }
            Self::InvalidCrateName { .. }
            | Self::InvalidResponse { .. }
            | Self::MalformedIndex { .. }
            | Self::DuplicateIndexEntry { .. }
            | Self::YankedVersion { .. }
            | Self::InvalidChecksum { .. }
            | Self::MalformedOwners { .. }
            | Self::UnauthorizedOwners { .. }
            | Self::LocalArchive { .. }
            | Self::ChecksumMismatch { .. } => false,
        }
    }
}

impl fmt::Display for VerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCrateName { crate_name, reason } => {
                write!(f, "invalid crate name `{crate_name}`: {reason}")
            }
            Self::HttpTransport { url, detail } => {
                write!(f, "failed to fetch `{url}`: {detail}")
            }
            Self::InvalidResponse { url, detail } => {
                write!(f, "invalid HTTP response from `{url}`: {detail}")
            }
            Self::UnexpectedHttpStatus {
                url,
                status,
                body_preview,
            } => write!(
                f,
                "unexpected HTTP status {status} from `{url}` ({body_preview})"
            ),
            Self::MalformedIndex { crate_name, detail } => {
                write!(
                    f,
                    "malformed crates.io sparse index entry for `{crate_name}`: {detail}"
                )
            }
            Self::DuplicateIndexEntry {
                crate_name,
                version,
            } => write!(
                f,
                "duplicate crates.io sparse index entries for `{crate_name}@{version}`"
            ),
            Self::YankedVersion {
                crate_name,
                version,
            } => write!(
                f,
                "crates.io version `{crate_name}@{version}` is yanked and cannot be accepted"
            ),
            Self::InvalidChecksum {
                crate_name,
                version,
                cksum,
            } => write!(
                f,
                "crates.io sparse index checksum for `{crate_name}@{version}` is invalid (`{cksum}`)"
            ),
            Self::MalformedOwners { crate_name, detail } => {
                write!(
                    f,
                    "malformed crates.io owners response for `{crate_name}`: {detail}"
                )
            }
            Self::UnauthorizedOwners {
                crate_name,
                observed,
                expected,
            } => write!(
                f,
                "crates.io crate `{crate_name}` is not owned by an authorized Wesley owner (observed: {:?}, expected one of: {:?})",
                observed, expected
            ),
            Self::LocalArchive {
                crate_name,
                version,
                detail,
            } => write!(
                f,
                "could not compute local `.crate` checksum for `{crate_name}@{version}`: {detail}"
            ),
            Self::ChecksumMismatch {
                crate_name,
                version,
                indexed_cksum,
                local_cksum,
            } => write!(
                f,
                "crates.io archive SHA-256 mismatch for `{crate_name}@{version}` (crates.io index: `{indexed_cksum}`, local `.crate`: `{local_cksum}`)"
            ),
        }
    }
}

impl std::error::Error for VerificationError {}

/// Port for fetching crates.io HTTP endpoints.
pub(crate) trait CratesIoHttpPort {
    fn get(&self, url: &str) -> Result<HttpResponse, VerificationError>;
}

/// Port for packaging a workspace crate and returning its `.crate` archive SHA-256 hex digest.
pub(crate) trait LocalCratePackager {
    fn package_crate_sha256(
        &self,
        crate_name: &str,
        version: &str,
    ) -> Result<String, VerificationError>;
}

/// Computes the Cargo sparse-index relative path for `crate_name`.
pub(crate) fn sparse_index_path(crate_name: &str) -> Result<String, VerificationError> {
    if crate_name.is_empty() {
        return Err(VerificationError::InvalidCrateName {
            crate_name: crate_name.to_owned(),
            reason: "crate name must not be empty".to_owned(),
        });
    }
    if !crate_name
        .as_bytes()
        .first()
        .is_some_and(u8::is_ascii_alphabetic)
    {
        return Err(VerificationError::InvalidCrateName {
            crate_name: crate_name.to_owned(),
            reason: "crate name must start with an ASCII letter".to_owned(),
        });
    }
    if !crate_name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(VerificationError::InvalidCrateName {
            crate_name: crate_name.to_owned(),
            reason: "crate name must contain only ASCII letters, digits, `-`, or `_`".to_owned(),
        });
    }
    let lower = crate_name.to_ascii_lowercase();
    match lower.len() {
        1 => Ok(format!("1/{lower}")),
        2 => Ok(format!("2/{lower}")),
        3 => {
            let first = lower.get(..1).unwrap_or_default();
            Ok(format!("3/{first}/{lower}"))
        }
        _ => {
            let first = lower.get(..2).unwrap_or_default();
            let second = lower.get(2..4).unwrap_or_default();
            Ok(format!("{first}/{second}/{lower}"))
        }
    }
}

#[derive(Deserialize)]
struct SparseIndexEntry {
    name: String,
    vers: String,
    cksum: String,
    #[serde(default)]
    yanked: bool,
}

#[derive(Deserialize)]
struct OwnersResponse {
    users: Vec<OwnerEntry>,
}

#[derive(Deserialize)]
struct OwnerEntry {
    kind: String,
    login: String,
}

/// Target crate name and release version being verified against crates.io.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CrateTarget<'a> {
    pub(crate) name: &'a str,
    pub(crate) version: &'a str,
}

/// Checks whether `target` is indexed on crates.io, and if so verifies
/// that it is not yanked, is owned by an authorized Wesley owner, and matches the
/// SHA-256 of the locally packaged `.crate` archive.
pub(crate) fn verify_indexed_crate_with(
    http: &dyn CratesIoHttpPort,
    packager: &dyn LocalCratePackager,
    endpoints: &CratesIoEndpoints,
    authorized_owners: &[&str],
    target: CrateTarget<'_>,
) -> Result<IndexedCrateStatus, VerificationError> {
    let crate_name = target.name;
    let version = target.version;
    let rel_path = sparse_index_path(crate_name)?;
    let Some(indexed_cksum) = fetch_sparse_index_checksum(http, endpoints, target, &rel_path)?
    else {
        return Ok(IndexedCrateStatus::NotIndexed);
    };

    let owners = fetch_and_verify_owners(http, endpoints, authorized_owners, crate_name)?;
    let local_cksum = packager.package_crate_sha256(crate_name, version)?;
    if !is_valid_sha256_hex(&local_cksum) {
        return Err(VerificationError::LocalArchive {
            crate_name: crate_name.to_owned(),
            version: version.to_owned(),
            detail: format!("local packager returned invalid SHA-256 `{local_cksum}`"),
        });
    }
    if indexed_cksum != local_cksum {
        return Err(VerificationError::ChecksumMismatch {
            crate_name: crate_name.to_owned(),
            version: version.to_owned(),
            indexed_cksum,
            local_cksum,
        });
    }

    Ok(IndexedCrateStatus::Verified(VerifiedIndexedCrate {
        owners,
        cksum: indexed_cksum,
    }))
}

/// Verifies a crate version against production crates.io using `curl` and `cargo package`.
pub(crate) fn verify_indexed_crate(
    crate_name: &str,
    version: &str,
) -> Result<IndexedCrateStatus, VerificationError> {
    let client = CurlCratesIoClient::crates_io();
    let packager = CargoCratePackager::workspace();
    let endpoints = CratesIoEndpoints::crates_io();
    verify_indexed_crate_with(
        &client,
        &packager,
        &endpoints,
        AUTHORIZED_CRATES_IO_OWNERS,
        CrateTarget {
            name: crate_name,
            version,
        },
    )
}

fn fetch_sparse_index_checksum(
    http: &dyn CratesIoHttpPort,
    endpoints: &CratesIoEndpoints,
    target: CrateTarget<'_>,
    rel_path: &str,
) -> Result<Option<String>, VerificationError> {
    let index_url = format!(
        "{}/{}",
        endpoints.sparse_index_base.trim_end_matches('/'),
        rel_path
    );
    let response = http.get(&index_url)?;
    if response.status == 404 {
        return Ok(None);
    }
    if response.status != 200 {
        return Err(VerificationError::UnexpectedHttpStatus {
            url: index_url,
            status: response.status,
            body_preview: preview_body(&response.body),
        });
    }
    parse_sparse_index_checksum(&response.body, target)
}

fn parse_sparse_index_checksum(
    body: &str,
    target: CrateTarget<'_>,
) -> Result<Option<String>, VerificationError> {
    let mut non_empty_lines = 0_usize;
    let mut matched_entry: Option<SparseIndexEntry> = None;
    for (line_idx, raw_line) in body.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        non_empty_lines += 1;
        let entry: SparseIndexEntry =
            serde_json::from_str(line).map_err(|source| VerificationError::MalformedIndex {
                crate_name: target.name.to_owned(),
                detail: format!("line {} failed JSON parse: {source}", line_idx + 1),
            })?;
        if entry.name.eq_ignore_ascii_case(target.name) && entry.vers == target.version {
            if matched_entry.is_some() {
                return Err(VerificationError::DuplicateIndexEntry {
                    crate_name: target.name.to_owned(),
                    version: target.version.to_owned(),
                });
            }
            matched_entry = Some(entry);
        }
    }
    if non_empty_lines == 0 {
        return Err(VerificationError::MalformedIndex {
            crate_name: target.name.to_owned(),
            detail: "sparse index response body is empty".to_owned(),
        });
    }
    let Some(entry) = matched_entry else {
        return Ok(None);
    };
    if entry.yanked {
        return Err(VerificationError::YankedVersion {
            crate_name: target.name.to_owned(),
            version: target.version.to_owned(),
        });
    }
    if !is_valid_sha256_hex(&entry.cksum) {
        return Err(VerificationError::InvalidChecksum {
            crate_name: target.name.to_owned(),
            version: target.version.to_owned(),
            cksum: entry.cksum,
        });
    }
    Ok(Some(entry.cksum))
}

/// Fetches crates.io `/owners` and verifies at least one accepted owner matches `authorized_owners`.
///
/// crates.io only lists accepted owners (never pending invitations) and prefixes team logins with
/// `github:<org>:<team>`, so matching against `authorized_owners` cannot be spoofed by an
/// unauthorized squatter.
fn fetch_and_verify_owners(
    http: &dyn CratesIoHttpPort,
    endpoints: &CratesIoEndpoints,
    authorized_owners: &[&str],
    crate_name: &str,
) -> Result<Vec<String>, VerificationError> {
    let owners_url = format!(
        "{}/crates/{crate_name}/owners",
        endpoints.api_base.trim_end_matches('/')
    );
    let response = http.get(&owners_url)?;
    if response.status != 200 {
        return Err(VerificationError::UnexpectedHttpStatus {
            url: owners_url,
            status: response.status,
            body_preview: preview_body(&response.body),
        });
    }
    let observed = parse_owner_logins(&response.body, crate_name)?;
    let authorized = observed.iter().any(|login| {
        authorized_owners
            .iter()
            .any(|expected| login.eq_ignore_ascii_case(expected))
    });
    if !authorized {
        return Err(VerificationError::UnauthorizedOwners {
            crate_name: crate_name.to_owned(),
            observed,
            expected: authorized_owners
                .iter()
                .map(|owner| (*owner).to_owned())
                .collect(),
        });
    }
    Ok(observed)
}

fn parse_owner_logins(body: &str, crate_name: &str) -> Result<Vec<String>, VerificationError> {
    let parsed: OwnersResponse =
        serde_json::from_str(body).map_err(|source| VerificationError::MalformedOwners {
            crate_name: crate_name.to_owned(),
            detail: format!("failed JSON parse: {source}"),
        })?;
    if parsed.users.is_empty() {
        return Err(VerificationError::MalformedOwners {
            crate_name: crate_name.to_owned(),
            detail: "owners list is empty".to_owned(),
        });
    }
    let mut observed = Vec::with_capacity(parsed.users.len());
    for owner in parsed.users {
        if owner.kind != "user" && owner.kind != "team" {
            return Err(VerificationError::MalformedOwners {
                crate_name: crate_name.to_owned(),
                detail: format!("unexpected owner kind `{}`", owner.kind),
            });
        }
        let login = owner.login.trim();
        if login.is_empty() {
            return Err(VerificationError::MalformedOwners {
                crate_name: crate_name.to_owned(),
                detail: "owner entry has empty login".to_owned(),
            });
        }
        observed.push(login.to_owned());
    }
    Ok(observed)
}

fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn preview_body(body: &str) -> String {
    let trimmed = body.trim();
    let preview: String = trimmed.chars().take(160).collect();
    if preview.is_empty() {
        "<empty body>".to_owned()
    } else {
        preview
    }
}

#[cfg(test)]
mod tests;
