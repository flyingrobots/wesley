//! Concrete I/O adapters for crates.io HTTP fetches and local `.crate` packaging.

use super::{CratesIoHttpPort, HttpResponse, LocalCratePackager, VerificationError};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use tempfile::TempDir;

const USER_AGENT: &str = "wesley-xtask (https://github.com/flyingrobots/wesley)";
const MAX_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_RESPONSE_BYTES_ARG: &str = "16777216";

/// Production HTTP adapter backed by `curl`.
pub(crate) struct CurlCratesIoClient {
    https_only: bool,
    #[cfg(test)]
    curl_home: Option<PathBuf>,
}

impl CurlCratesIoClient {
    /// Creates an HTTPS-only client for production crates.io requests.
    pub(crate) fn crates_io() -> Self {
        Self {
            https_only: true,
            #[cfg(test)]
            curl_home: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn for_local_http_test() -> Self {
        Self {
            https_only: false,
            curl_home: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_curl_home(mut self, dir: PathBuf) -> Self {
        self.curl_home = Some(dir);
        self
    }

    fn build_command(&self, url: &str, body_path: &Path) -> Command {
        let mut command = Command::new("curl");
        // `-q` must be curl's first argument so ambient `~/.curlrc` / `$CURL_HOME/.curlrc`
        // cannot inject `-k/--insecure`, `--fail`, `--include`, or `--write-out`.
        command.args([
            "-q",
            "--silent",
            "--show-error",
            "--location",
            "--max-redirs",
            "3",
            "--connect-timeout",
            "15",
            "--max-time",
            "30",
            "--max-filesize",
            MAX_RESPONSE_BYTES_ARG,
            "--user-agent",
            USER_AGENT,
        ]);
        if self.https_only {
            command.args(["--proto", "=https", "--proto-redir", "=https"]);
        }
        #[cfg(test)]
        if let Some(dir) = &self.curl_home {
            command.env("CURL_HOME", dir);
        }
        command
            .arg("--output")
            .arg(body_path)
            .args(["--write-out", "%{http_code}"])
            .arg("--")
            .arg(url);
        command
    }
}

impl CratesIoHttpPort for CurlCratesIoClient {
    fn get(&self, url: &str) -> Result<HttpResponse, VerificationError> {
        let response_dir = TempDir::new().map_err(|source| VerificationError::HttpTransport {
            url: url.to_owned(),
            detail: format!("failed to create response buffer directory: {source}"),
        })?;
        let body_path = response_dir.path().join("response.body");
        let output = self
            .build_command(url, &body_path)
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
                .map_err(|source| VerificationError::InvalidResponse {
                    url: url.to_owned(),
                    detail: format!("invalid HTTP status `{status_text}` from curl: {source}"),
                })?;
        let body = read_bounded_utf8(&body_path, url)?;
        Ok(HttpResponse { status, body })
    }
}

fn read_bounded_utf8(path: &Path, url: &str) -> Result<String, VerificationError> {
    let file = File::open(path).map_err(|source| VerificationError::HttpTransport {
        url: url.to_owned(),
        detail: format!("failed to open curl response body: {source}"),
    })?;
    let mut bytes = Vec::new();
    file.take(MAX_RESPONSE_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|source| VerificationError::HttpTransport {
            url: url.to_owned(),
            detail: format!("failed to read curl response body: {source}"),
        })?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_RESPONSE_BYTES {
        return Err(VerificationError::InvalidResponse {
            url: url.to_owned(),
            detail: format!("response body exceeded {MAX_RESPONSE_BYTES} byte limit"),
        });
    }
    String::from_utf8(bytes).map_err(|source| VerificationError::InvalidResponse {
        url: url.to_owned(),
        detail: format!("response body is not valid UTF-8: {source}"),
    })
}

/// Production packager that builds `<crate>-<version>.crate` in a fresh scratch directory and hashes it.
pub(crate) struct CargoCratePackager {
    working_dir: Option<PathBuf>,
    offline: bool,
}

impl CargoCratePackager {
    /// Creates a production packager operating on the current workspace.
    pub(crate) fn workspace() -> Self {
        Self {
            working_dir: None,
            offline: false,
        }
    }

    #[cfg(test)]
    pub(crate) fn in_dir_offline(dir: PathBuf) -> Self {
        Self {
            working_dir: Some(dir),
            offline: true,
        }
    }
}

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
        let mut command = Command::new("cargo");
        command.args(["package", "--no-verify", "--locked"]);
        if self.offline {
            command.arg("--offline");
        }
        command
            .args(["-p", crate_name])
            .arg("--target-dir")
            .arg(scratch.path())
            .env("CARGO_TARGET_DIR", scratch.path())
            .env("CARGO_BUILD_BUILD_DIR", scratch.path());
        if let Some(dir) = &self.working_dir {
            command.current_dir(dir);
        }
        let output = command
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
