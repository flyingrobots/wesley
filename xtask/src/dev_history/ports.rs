//! Host port adapters isolating Wesley development history from product receipts.

use parley_vous::NativeEnvironment;
use parley_vous_core::port::{EnvError, Environment, StreamError, StreamName, Streams};
use parley_vous_core::write::HISTORY_ENV;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Environment variable disabling dev-history recording when set to `off`, `0`, or `false`.
pub(super) const DEV_HISTORY_ENV: &str = "WESLEY_DEV_HISTORY";

/// Environment variable overriding the shared development-history root directory.
pub(super) const DEV_HISTORY_DIR_ENV: &str = "WESLEY_DEV_HISTORY_DIR";

/// Ambient product prefix blocked from leaking into development-history runs.
const PARLEY_VOUS_ENV_PREFIX: &str = "PARLEY_VOUS_";

/// Resolved storage root for development-history receipts, sidecars, and daily history segments.
#[derive(Debug, Clone)]
pub(super) struct DevRoot {
    /// Filesystem root passed to `parley-vous-core` as its working directory.
    pub(super) root: PathBuf,
    /// Shared daily history segment directory (`<root>/history`).
    pub(super) history_dir: PathBuf,
    /// Whether the caller pinned the root explicitly via `WESLEY_DEV_HISTORY_DIR`.
    pub(super) explicit_override: bool,
}

/// Whether development-history instrumentation is enabled for the current invocation.
#[derive(Debug, Clone)]
pub(super) enum DevHistoryMode {
    Disabled,
    Enabled(DevRoot),
}

#[derive(Debug, Clone, Copy)]
enum HistoryMirrorMode {
    Enabled,
    Disabled,
}

impl DevRoot {
    /// Creates the storage root directory when absent and verifies it is a directory.
    pub(super) fn ensure_exists(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|err| {
            format!(
                "failed to create dev-history directory `{}`: {err}",
                self.root.display()
            )
        })?;
        if !self.root.is_dir() {
            return Err(format!(
                "dev-history root `{}` is not a directory",
                self.root.display()
            ));
        }
        Ok(())
    }

    /// Returns the normalized POSIX path of this development-history root directory.
    #[cfg(unix)]
    pub(super) fn root_posix(&self) -> Result<String, String> {
        normalize_posix(&self.root)
    }

    /// Builds a `parley-vous-core` [`Environment`] rooted at this development-history directory.
    pub(super) fn environment(&self) -> Result<DevEnvironment, String> {
        self.build_environment(HistoryMirrorMode::Enabled)
    }

    /// Builds a read-only [`Environment`] isolated from ambient `PARLEY_VOUS_*` settings.
    #[cfg(unix)]
    pub(super) fn read_environment(&self) -> Result<DevEnvironment, String> {
        self.build_environment(HistoryMirrorMode::Disabled)
    }

    fn build_environment(
        &self,
        history_mirror: HistoryMirrorMode,
    ) -> Result<DevEnvironment, String> {
        let root_posix = normalize_posix(&self.root)?;
        let history_dir_posix = normalize_posix(&self.history_dir)?;
        Ok(DevEnvironment {
            inner: NativeEnvironment,
            root_posix,
            history_dir_posix,
            explicit_override: self.explicit_override,
            history_mirror,
        })
    }

    /// Lists existing `YYYY-MM-DD.jsonl` shared history segments in deterministic order.
    #[cfg(unix)]
    pub(super) fn discover_history_segments(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(&self.history_dir) else {
            return Vec::new();
        };
        let mut segments = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
                continue;
            };
            if is_daily_segment_name(name)
                && let Ok(posix) = normalize_posix(&path)
            {
                segments.push(posix);
            }
        }
        segments.sort();
        segments
    }
}

/// Resolves the storage root for development history regardless of `WESLEY_DEV_HISTORY=off`
/// (used by read-only `history query` / `history open`).
pub(super) fn resolve_dev_history_root(git_common_dir: Option<&Path>) -> DevRoot {
    if let Ok(override_dir) = env::var(DEV_HISTORY_DIR_ENV) {
        let trimmed = override_dir.trim();
        if !trimmed.is_empty() {
            let root = absolute_path(Path::new(trimmed));
            let history_dir = root.join("history");
            return DevRoot {
                root,
                history_dir,
                explicit_override: true,
            };
        }
    }

    let root = if let Some(common_dir) = git_common_dir {
        common_dir.join("parley-vous-dev")
    } else {
        fallback_state_root()
    };
    let history_dir = root.join("history");
    DevRoot {
        root,
        history_dir,
        explicit_override: false,
    }
}

/// Resolves whether development-history recording is enabled for the current invocation.
pub(super) fn resolve_dev_history_mode(git_common_dir: Option<&Path>) -> DevHistoryMode {
    if let Ok(value) = env::var(DEV_HISTORY_ENV) {
        let normalized = value.trim().to_ascii_lowercase();
        if matches!(normalized.as_str(), "off" | "0" | "false" | "no") {
            return DevHistoryMode::Disabled;
        }
    }
    DevHistoryMode::Enabled(resolve_dev_history_root(git_common_dir))
}

fn fallback_state_root() -> PathBuf {
    if let Ok(xdg_state) = env::var("XDG_STATE_HOME")
        && !xdg_state.trim().is_empty()
    {
        return PathBuf::from(xdg_state)
            .join("wesley")
            .join("parley-vous-dev");
    }
    if let Some(home) = env::home_dir() {
        return home
            .join(".local")
            .join("state")
            .join("wesley")
            .join("parley-vous-dev");
    }
    env::temp_dir().join("wesley-parley-vous-dev")
}

fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else if let Ok(cwd) = env::current_dir() {
        cwd.join(path)
    } else {
        path.to_path_buf()
    }
}

fn normalize_posix(path: &Path) -> Result<String, String> {
    let abs = absolute_path(path);
    let resolved = fs::canonicalize(&abs).unwrap_or(abs);
    let text = resolved
        .to_str()
        .ok_or_else(|| format!("non-UTF-8 path `{}`", resolved.display()))?;
    Ok(text.replace('\\', "/"))
}

#[cfg(unix)]
fn is_daily_segment_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".jsonl") else {
        return false;
    };
    let bytes = stem.as_bytes();
    bytes.len() == 10
        && bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes
            .iter()
            .enumerate()
            .all(|(idx, byte)| idx == 4 || idx == 7 || byte.is_ascii_digit())
}

/// Parley-vous [`Environment`] adapter pinned to the repository's development-history root.
#[derive(Debug)]
pub(super) struct DevEnvironment {
    inner: NativeEnvironment,
    root_posix: String,
    history_dir_posix: String,
    explicit_override: bool,
    history_mirror: HistoryMirrorMode,
}

impl Environment for DevEnvironment {
    fn var(&self, name: &str) -> Result<Option<String>, EnvError> {
        if name == HISTORY_ENV {
            return match self.history_mirror {
                HistoryMirrorMode::Disabled => Ok(Some("off".to_owned())),
                HistoryMirrorMode::Enabled => Ok(Some(self.history_dir_posix.clone())),
            };
        }
        if name.starts_with(PARLEY_VOUS_ENV_PREFIX) {
            return Ok(None);
        }
        if self.explicit_override && name == "XDG_STATE_HOME" {
            let trimmed = self.root_posix.trim_end_matches('/');
            return Ok(Some(format!("{trimmed}/state")));
        }
        self.inner.var(name)
    }

    fn current_dir(&self) -> Result<String, EnvError> {
        Ok(self.root_posix.clone())
    }

    fn home_dir(&self) -> Result<Option<String>, EnvError> {
        if self.explicit_override {
            return Ok(None);
        }
        self.inner.home_dir()
    }
}

/// Parley-vous [`Streams`] sink that suppresses protocol JSONL on stdout/stderr so child live
/// output stays clean while surfacing Parley-vous `warning` diagnostics on stderr.
#[derive(Debug, Default)]
pub(super) struct SilentStreams;

impl Streams for SilentStreams {
    fn write(&mut self, stream: StreamName, bytes: &[u8]) -> Result<(), StreamError> {
        if matches!(stream, StreamName::Stderr)
            && let Ok(text) = std::str::from_utf8(bytes)
        {
            for line in text.lines() {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(line)
                    && value.get("event").and_then(serde_json::Value::as_str) == Some("warning")
                {
                    let code = value
                        .get("code")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("warning");
                    let problem = value
                        .get("problem")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("recorder warning");
                    eprintln!("xtask: dev-history warning ({code}): {problem}");
                }
            }
        }
        Ok(())
    }
}
