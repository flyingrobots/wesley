//! Concrete I/O adapters for crates.io HTTP fetches and local `.crate` packaging.

use super::{CratesIoHttpPort, HttpResponse, LocalCratePackager, VerificationError};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process::Command;
use tempfile::{NamedTempFile, TempDir};

const USER_AGENT: &str = "wesley-xtask (https://github.com/flyingrobots/wesley)";

/// Production HTTP adapter backed by `curl`.
pub(crate) struct CurlCratesIoClient {
    https_only: bool,
}

impl CurlCratesIoClient {
    /// Creates an HTTPS-only client for production crates.io requests.
    pub(crate) fn crates_io() -> Self {
        Self { https_only: true }
    }

    #[cfg(test)]
    pub(crate) fn for_local_http_test() -> Self {
        Self { https_only: false }
    }
}

impl CratesIoHttpPort for CurlCratesIoClient {
    fn get(&self, url: &str) -> Result<HttpResponse, VerificationError> {
        let body_file =
            NamedTempFile::new().map_err(|source| VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: format!("failed to create response buffer: {source}"),
            })?;
        let mut command = Command::new("curl");
        command.args([
            "--silent",
            "--show-error",
            "--location",
            "--max-redirs",
            "3",
            "--connect-timeout",
            "15",
            "--max-time",
            "30",
            "--user-agent",
            USER_AGENT,
        ]);
        if self.https_only {
            command.args(["--proto", "=https", "--proto-redir", "=https"]);
        }
        command
            .arg("--output")
            .arg(body_file.path())
            .args(["--write-out", "%{http_code}"])
            .arg(url);

        let output = command
            .output()
            .map_err(|source| VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: format!("failed to spawn curl: {source}"),
            })?;
        if !output.status.success() {
            return Err(VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        let status_text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        let status =
            status_text
                .parse::<u16>()
                .map_err(|source| VerificationError::HttpTransport {
                    url: url.to_owned(),
                    detail: format!("invalid HTTP status `{status_text}` from curl: {source}"),
                })?;
        let body_bytes =
            fs::read(body_file.path()).map_err(|source| VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: format!("failed to read curl response body: {source}"),
            })?;
        let body =
            String::from_utf8(body_bytes).map_err(|source| VerificationError::HttpTransport {
                url: url.to_owned(),
                detail: format!("response body is not valid UTF-8: {source}"),
            })?;
        Ok(HttpResponse { status, body })
    }
}

/// Production packager that builds `<crate>-<version>.crate` in a fresh target directory and hashes it.
pub(crate) struct CargoCratePackager;

impl LocalCratePackager for CargoCratePackager {
    fn package_crate_sha256(
        &self,
        crate_name: &str,
        version: &str,
    ) -> Result<String, VerificationError> {
        let scratch = TempDir::new().map_err(|source| VerificationError::LocalArchive {
            crate_name: crate_name.to_owned(),
            version: version.to_owned(),
            detail: format!("failed to create scratch target directory: {source}"),
        })?;
        let output = Command::new("cargo")
            .args(["package", "--no-verify", "--locked", "-p", crate_name])
            .arg("--target-dir")
            .arg(scratch.path())
            .output()
            .map_err(|source| VerificationError::LocalArchive {
                crate_name: crate_name.to_owned(),
                version: version.to_owned(),
                detail: format!("failed to spawn cargo package: {source}"),
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(VerificationError::LocalArchive {
                crate_name: crate_name.to_owned(),
                version: version.to_owned(),
                detail: format!("`cargo package --no-verify --locked` failed: {stderr}"),
            });
        }
        let archive_path = scratch
            .path()
            .join("package")
            .join(format!("{crate_name}-{version}.crate"));
        sha256_file_hex(&archive_path).map_err(|source| VerificationError::LocalArchive {
            crate_name: crate_name.to_owned(),
            version: version.to_owned(),
            detail: format!("failed to hash `{}`: {source}", archive_path.display()),
        })
    }
}

fn sha256_file_hex(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 8192];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        if let Some(chunk) = buffer.get(..count) {
            hasher.update(chunk);
        }
    }
    Ok(encode_lower_hex(&hasher.finalize()))
}

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len().saturating_mul(2));
    for &byte in bytes {
        let hi = usize::from(byte >> 4);
        let lo = usize::from(byte & 0x0f);
        out.push(char::from(HEX.get(hi).copied().unwrap_or(b'0')));
        out.push(char::from(HEX.get(lo).copied().unwrap_or(b'0')));
    }
    out
}
