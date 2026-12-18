//! Git repository, worktree, and invocation-identity attribution for development history.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const TRIGGER_ENV: &str = "WESLEY_XTASK_TRIGGER";

/// Git repository and worktree attribution captured for a development-history receipt.
#[derive(Debug, Clone)]
pub(super) struct GitIdentity {
    pub(super) head: Option<String>,
    pub(super) branch: Option<String>,
    pub(super) worktree: Option<String>,
    pub(super) git_common_dir: Option<PathBuf>,
    pub(super) dirty: Option<bool>,
    pub(super) tree_state: String,
}

/// Discovers Git revision, branch, worktree, common directory, and working-tree state.
pub(super) fn discover_git_identity() -> GitIdentity {
    let cwd = env::current_dir().ok();
    let head = git_capture(&["rev-parse", "HEAD"]);
    let branch = git_capture(&["rev-parse", "--abbrev-ref", "HEAD"]);
    let worktree = git_capture(&["rev-parse", "--show-toplevel"]).map(|raw| {
        let path = PathBuf::from(&raw);
        fs::canonicalize(&path)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    });
    let git_common_dir = git_capture(&["rev-parse", "--git-common-dir"]).map(|raw| {
        let raw_path = PathBuf::from(raw);
        let resolved = if raw_path.is_absolute() {
            raw_path
        } else if let Some(base) = cwd.as_deref() {
            base.join(raw_path)
        } else {
            raw_path
        };
        fs::canonicalize(&resolved).unwrap_or(resolved)
    });
    let porcelain = git_capture_raw(&["status", "--porcelain"]);
    let (dirty, tree_state) = match porcelain {
        Some(status) if status.is_empty() => (Some(false), "clean".to_owned()),
        Some(status) => {
            let digest = Sha256::digest(status.as_bytes());
            let mut short = String::with_capacity(16);
            for byte in digest.iter().take(8) {
                let _ = write!(short, "{byte:02x}");
            }
            (Some(true), format!("dirty:{short}"))
        }
        None => (None, "unknown".to_owned()),
    };

    GitIdentity {
        head,
        branch,
        worktree,
        git_common_dir,
        dirty,
        tree_state,
    }
}

/// Builds the question-defining `resolved` map hashed into Parley-vous `inv`.
///
/// Omits trigger and worktree path so retries of the same check at the same commit and
/// working-tree state share one `inv` across triggers and linked worktrees.
pub(super) fn build_inv_resolved(
    command: &str,
    selected_checks: &[&str],
    git: &GitIdentity,
) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("command".to_owned(), Value::String(command.to_owned()));
    map.insert("selected_checks".to_owned(), json!(selected_checks));
    if let Some(head) = &git.head {
        map.insert("git_head".to_owned(), Value::String(head.clone()));
    }
    map.insert(
        "tree_state".to_owned(),
        Value::String(git.tree_state.clone()),
    );
    map
}

/// Builds the full `resolved` map recorded in the receipt head, including worktree and trigger.
pub(super) fn build_head_resolved(
    command: &str,
    selected_checks: &[&str],
    git: &GitIdentity,
) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("command".to_owned(), Value::String(command.to_owned()));
    map.insert("trigger".to_owned(), Value::String(resolve_trigger()));
    map.insert("selected_checks".to_owned(), json!(selected_checks));
    map.insert(
        "tree_state".to_owned(),
        Value::String(git.tree_state.clone()),
    );

    let mut git_map = Map::new();
    if let Some(head) = &git.head {
        git_map.insert("head".to_owned(), Value::String(head.clone()));
    }
    if let Some(branch) = &git.branch {
        git_map.insert("branch".to_owned(), Value::String(branch.clone()));
    }
    if let Some(worktree) = &git.worktree {
        git_map.insert("worktree".to_owned(), Value::String(worktree.clone()));
    }
    if let Some(common) = &git.git_common_dir {
        git_map.insert(
            "git_common_dir".to_owned(),
            Value::String(common.to_string_lossy().replace('\\', "/")),
        );
    }
    if let Some(dirty) = git.dirty {
        git_map.insert("dirty".to_owned(), Value::Bool(dirty));
    }
    map.insert("git".to_owned(), Value::Object(git_map));
    map
}

/// Declares bookkeeping effects covering both the receipt directory and the shared history dir.
pub(super) fn build_bookkeeping(
    receipt_dir: &str,
    history: &[parley_vous_core::write::Bookkeeping],
) -> Vec<Value> {
    let scope = format!("{}/", receipt_dir.trim_end_matches('/'));
    let mut entries: Vec<Value> = ["create", "append", "delete"]
        .into_iter()
        .map(|op| json!({ "op": op, "scope": scope }))
        .collect();
    for item in history {
        entries.push(json!({ "op": item.op, "scope": item.scope }));
    }
    entries
}

fn resolve_trigger() -> String {
    if let Ok(value) = env::var(TRIGGER_ENV) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return trimmed.to_owned();
        }
    }
    if env::var("CI").is_ok_and(|value| matches!(value.as_str(), "true" | "1")) {
        return "ci".to_owned();
    }
    "manual".to_owned()
}

fn git_capture(args: &[&str]) -> Option<String> {
    git_capture_raw(args)
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn git_capture_raw(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    if output.status.success() {
        Some(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        None
    }
}
