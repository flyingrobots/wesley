//! Git repository, worktree, and invocation-identity attribution for development history.

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::env;
use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command;

const TRIGGER_ENV: &str = "WESLEY_XTASK_TRIGGER";
const MAX_NESTED_GIT_DEPTH: u8 = 2;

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

/// Resolves only the shared `.git` common directory without fingerprinting the working tree.
pub(super) fn discover_git_common_dir() -> Option<PathBuf> {
    let cwd = env::current_dir().ok();
    git_capture(&["rev-parse", "--git-common-dir"]).map(|raw| {
        let raw_path = PathBuf::from(raw);
        let resolved = if raw_path.is_absolute() {
            raw_path
        } else if let Some(base) = cwd.as_deref() {
            base.join(raw_path)
        } else {
            raw_path
        };
        fs::canonicalize(&resolved).unwrap_or(resolved)
    })
}

/// Discovers Git revision, branch, worktree, common directory, and working-tree state.
pub(super) fn discover_git_identity() -> GitIdentity {
    let head = git_capture(&["rev-parse", "HEAD"]);
    let branch = git_capture(&["rev-parse", "--abbrev-ref", "HEAD"]);
    let toplevel_path = git_capture(&["rev-parse", "--show-toplevel"]).map(PathBuf::from);
    let worktree = toplevel_path.as_ref().map(|path| {
        fs::canonicalize(path)
            .unwrap_or_else(|_| path.clone())
            .to_string_lossy()
            .into_owned()
    });
    let git_common_dir = discover_git_common_dir();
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
            Value::String(common.to_string_lossy().into_owned()),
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
    let Some(status) = git_capture_bytes(
        toplevel,
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=normal",
            "--ignore-submodules=none",
        ],
    ) else {
        return (None, "unknown".to_owned());
    };
    if status.is_empty() {
        return (Some(false), "clean".to_owned());
    }

    let mut hasher = Sha256::new();
    hash_repo_tree(&mut hasher, toplevel, &status, 0);

    let digest = hasher.finalize();
    let mut short = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        let _ = write!(short, "{byte:02x}");
    }
    (Some(true), format!("dirty:{short}"))
}

fn hash_repo_tree(hasher: &mut Sha256, toplevel: Option<&Path>, status: &[u8], depth: u8) {
    hash_section(hasher, b"status", status);
    hash_diff_section(
        hasher,
        toplevel,
        b"staged",
        &[
            "diff",
            "--cached",
            "--binary",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=none",
        ],
    );
    hash_diff_section(
        hasher,
        toplevel,
        b"unstaged",
        &[
            "diff",
            "--binary",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=none",
        ],
    );
    let Some(root) = toplevel else {
        return;
    };
    hash_untracked_files(hasher, root, depth);
    if depth < MAX_NESTED_GIT_DEPTH {
        hash_submodules(hasher, root, depth);
    }
}

fn hash_diff_section(hasher: &mut Sha256, toplevel: Option<&Path>, label: &[u8], args: &[&str]) {
    match git_capture_bytes(toplevel, args) {
        Some(diff) => hash_section(hasher, label, &diff),
        None => hash_section(hasher, b"diff_unavailable", label),
    }
}

fn hash_untracked_files(hasher: &mut Sha256, root: &Path, depth: u8) {
    let Some(untracked_raw) = git_capture_bytes(
        Some(root),
        &["ls-files", "--others", "--exclude-standard", "-z"],
    ) else {
        hash_section(hasher, b"untracked_unavailable", b"");
        return;
    };
    let mut untracked: Vec<&[u8]> = untracked_raw
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
        .collect();
    untracked.sort_unstable();
    for rel_bytes in untracked {
        let rel_path = path_from_git_bytes(rel_bytes);
        hash_untracked_entry(hasher, root, rel_bytes, &rel_path, depth);
    }
}

fn hash_submodules(hasher: &mut Sha256, root: &Path, depth: u8) {
    let Some(stage_raw) = git_capture_bytes(Some(root), &["ls-files", "--stage", "-z"]) else {
        return;
    };
    let mut submodules: Vec<&[u8]> = stage_raw
        .split(|byte| *byte == 0)
        .filter_map(|entry| {
            let entry = entry.strip_prefix(b"160000 ")?;
            let tab = entry.iter().position(|byte| *byte == b'\t')?;
            entry.get(tab.saturating_add(1)..).filter(|p| !p.is_empty())
        })
        .collect();
    submodules.sort_unstable();
    submodules.dedup();
    for rel_bytes in submodules {
        let rel_path = path_from_git_bytes(rel_bytes);
        let full_path = root.join(&rel_path);
        if full_path.is_dir() {
            hash_nested_git_repo(
                hasher,
                &full_path,
                b"submodule",
                rel_bytes,
                depth.saturating_add(1),
            );
        }
    }
}

fn hash_nested_git_repo(
    hasher: &mut Sha256,
    repo_dir: &Path,
    kind: &[u8],
    rel_bytes: &[u8],
    depth: u8,
) {
    hasher.update(kind);
    hasher.update([0]);
    hasher.update(rel_bytes);
    hasher.update([0]);
    if let Some(head) = git_capture_bytes(Some(repo_dir), &["rev-parse", "HEAD"]) {
        hash_section(hasher, b"nested_head", &head);
    } else {
        hash_section(hasher, b"nested_head_unavailable", b"");
    }
    if let Some(status) = git_capture_bytes(
        Some(repo_dir),
        &[
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=normal",
            "--ignore-submodules=none",
        ],
    ) {
        if !status.is_empty() {
            hash_repo_tree(hasher, Some(repo_dir), &status, depth);
        }
    } else {
        hash_section(hasher, b"nested_status_unavailable", b"");
    }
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

fn hash_untracked_entry(
    hasher: &mut Sha256,
    root: &Path,
    rel_bytes: &[u8],
    rel_path: &Path,
    depth: u8,
) {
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
            hash_symlink_target(hasher, target.as_os_str());
        }
        hasher.update([0]);
        return;
    }
    if meta.is_file() {
        hash_regular_file(hasher, &full_path);
    } else if meta.is_dir() {
        if depth < MAX_NESTED_GIT_DEPTH && full_path.join(".git").exists() {
            hash_nested_git_repo(
                hasher,
                &full_path,
                b"nested_git",
                rel_bytes,
                depth.saturating_add(1),
            );
        } else {
            hasher.update(b"dir\0");
        }
    } else {
        hasher.update(b"other\0");
    }
}

fn hash_regular_file(hasher: &mut Sha256, full_path: &Path) {
    match File::open(full_path) {
        Ok(mut file) => {
            let mut file_hasher = Sha256::new();
            let mut file_len = 0_u64;
            let mut buf = [0_u8; 8192];
            loop {
                match file.read(&mut buf) {
                    Ok(0) => {
                        let digest = file_hasher.finalize();
                        hasher.update(b"file\0");
                        hasher.update(file_len.to_le_bytes());
                        hasher.update(digest);
                        hasher.update([0]);
                        break;
                    }
                    Ok(count) => {
                        if let Some(chunk) = buf.get(..count) {
                            file_len =
                                file_len.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
                            file_hasher.update(chunk);
                        }
                    }
                    Err(err) => {
                        let digest = file_hasher.finalize();
                        hasher.update(b"read_error\0");
                        hasher.update(file_len.to_le_bytes());
                        hasher.update(digest);
                        hasher.update(format!("{:?}", err.kind()).as_bytes());
                        hasher.update([0]);
                        break;
                    }
                }
            }
        }
        Err(err) => {
            hasher.update(b"unreadable\0");
            hasher.update(format!("{:?}", err.kind()).as_bytes());
            hasher.update([0]);
        }
    }
}

fn hash_symlink_target(hasher: &mut Sha256, target: &std::ffi::OsStr) {
    use std::os::unix::ffi::OsStrExt;
    let bytes = target.as_bytes();
    hasher.update(u64::try_from(bytes.len()).unwrap_or(u64::MAX).to_le_bytes());
    hasher.update(bytes);
}

fn path_from_git_bytes(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(OsString::from(std::ffi::OsStr::from_bytes(bytes)))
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

#[cfg(test)]
mod tests {
    use super::hash_symlink_target;
    use sha2::{Digest, Sha256};
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn symlink_target_hash_distinguishes_raw_non_utf8_bytes() {
        let mut h1 = Sha256::new();
        hash_symlink_target(&mut h1, OsStr::from_bytes(&[0xff]));
        let mut h2 = Sha256::new();
        hash_symlink_target(&mut h2, OsStr::from_bytes(&[0xfe]));
        assert_ne!(h1.finalize(), h2.finalize());
    }
}
