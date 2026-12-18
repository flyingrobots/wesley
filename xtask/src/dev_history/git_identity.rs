//! Git repository, worktree, and invocation-identity attribution for development history.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::env;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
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
    let toplevel_path = git_capture(&["rev-parse", "--show-toplevel"]).map(PathBuf::from);
    let worktree = toplevel_path.as_ref().map(|path| {
        fs::canonicalize(path)
            .unwrap_or_else(|_| path.clone())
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
    let (dirty, tree_state) = compute_tree_state(toplevel_path.as_deref());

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
/// Includes the normalized executed command (when present) and working-tree content digest,
/// while omitting trigger and worktree path so retries of the same check at the same commit
/// and content state share one `inv` across triggers and linked worktrees.
pub(super) fn build_inv_resolved(
    command: &str,
    selected_checks: &[&str],
    executed_command: Option<&[String]>,
    git: &GitIdentity,
) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("command".to_owned(), Value::String(command.to_owned()));
    map.insert("selected_checks".to_owned(), json!(selected_checks));
    if let Some(cmd) = executed_command {
        map.insert("executed_command".to_owned(), json!(cmd));
    }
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
    executed_command: Option<&[String]>,
    git: &GitIdentity,
) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert("command".to_owned(), Value::String(command.to_owned()));
    map.insert("trigger".to_owned(), Value::String(resolve_trigger()));
    map.insert("selected_checks".to_owned(), json!(selected_checks));
    if let Some(cmd) = executed_command {
        map.insert("executed_command".to_owned(), json!(cmd));
    }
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

fn compute_tree_state(toplevel: Option<&Path>) -> (Option<bool>, String) {
    let Some(status) = git_capture_bytes(toplevel, &["status", "--porcelain=v1", "-z"]) else {
        return (None, "unknown".to_owned());
    };
    if status.is_empty() {
        return (Some(false), "clean".to_owned());
    }

    let mut hasher = Sha256::new();
    hash_section(&mut hasher, b"status", &status);
    if let Some(staged) =
        git_capture_bytes(toplevel, &["diff", "--cached", "--binary", "--no-ext-diff"])
    {
        hash_section(&mut hasher, b"staged", &staged);
    }
    if let Some(unstaged) = git_capture_bytes(toplevel, &["diff", "--binary", "--no-ext-diff"]) {
        hash_section(&mut hasher, b"unstaged", &unstaged);
    }
    if let (Some(root), Some(untracked_raw)) = (
        toplevel,
        git_capture_bytes(
            toplevel,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        ),
    ) {
        let mut untracked: Vec<&[u8]> = untracked_raw
            .split(|byte| *byte == 0)
            .filter(|entry| !entry.is_empty())
            .collect();
        untracked.sort_unstable();
        for rel_bytes in untracked {
            let rel_str = String::from_utf8_lossy(rel_bytes);
            hash_untracked_entry(&mut hasher, root, rel_bytes, Path::new(rel_str.as_ref()));
        }
    }

    let digest = hasher.finalize();
    let mut short = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        let _ = write!(short, "{byte:02x}");
    }
    (Some(true), format!("dirty:{short}"))
}

fn hash_section(hasher: &mut Sha256, label: &[u8], payload: &[u8]) {
    hasher.update(label);
    hasher.update([0]);
    hasher.update(
        u64::try_from(payload.len())
            .unwrap_or(u64::MAX)
            .to_le_bytes(),
    );
    hasher.update(payload);
    hasher.update([0]);
}

fn hash_untracked_entry(hasher: &mut Sha256, root: &Path, rel_bytes: &[u8], rel_path: &Path) {
    let full_path = root.join(rel_path);
    hasher.update(b"untracked\0");
    hasher.update(rel_bytes);
    hasher.update([0]);
    let Ok(meta) = fs::symlink_metadata(&full_path) else {
        hasher.update(b"missing\0");
        return;
    };
    if meta.file_type().is_symlink() {
        hasher.update(b"symlink\0");
        if let Ok(target) = fs::read_link(&full_path) {
            hasher.update(target.to_string_lossy().as_bytes());
        }
        hasher.update([0]);
        return;
    }
    if meta.is_file() {
        hasher.update(b"file\0");
        if let Ok(mut file) = File::open(&full_path) {
            let mut buf = [0_u8; 8192];
            while let Ok(count) = file.read(&mut buf) {
                if count == 0 {
                    break;
                }
                if let Some(chunk) = buf.get(..count) {
                    hasher.update(chunk);
                }
            }
        }
        hasher.update([0]);
    } else {
        hasher.update(b"other\0");
    }
}

fn git_capture(args: &[&str]) -> Option<String> {
    git_capture_bytes(None, args)
        .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn git_capture_bytes(cwd: Option<&Path>, args: &[&str]) -> Option<Vec<u8>> {
    let mut command = Command::new("git");
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    let output = command.args(args).output().ok()?;
    if output.status.success() {
        Some(output.stdout)
    } else {
        None
    }
}
