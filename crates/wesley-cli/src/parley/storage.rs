//! Receipt reservation. Never replace an existing receipt or an existing ignore file.
use sha2::{Digest, Sha256};
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(super) fn reserve(run: &str, cwd: &Path) -> io::Result<(String, File, Option<io::Error>)> {
    let local = cwd.join(".parley-vous");
    let local_error =
        match hygienic_directory(&local).and_then(|()| create(&local.join("receipts"), run)) {
            Ok((path, file)) => return Ok((path, file, None)),
            Err(error) => error,
        };
    let root = cwd
        .ancestors()
        .find(|path| path.join(".git").exists())
        .unwrap_or(cwd);
    let canonical = root.canonicalize().unwrap_or_else(|_| root.to_owned());
    let key = hex::encode(Sha256::digest(canonical.as_os_str().as_encoded_bytes()));
    let key_prefix = key
        .get(..16)
        .ok_or_else(|| io::Error::other("invalid receipt directory key"))?;
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(".local/state"))
        })
        .ok_or_else(|| io::Error::other("no usable state directory"))?;
    let (path, file) = create(
        &state.join("parley-vous").join(key_prefix).join("receipts"),
        run,
    )?;
    Ok((path, file, Some(local_error)))
}

fn hygienic_directory(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    if fs::symlink_metadata(dir)?.file_type().is_symlink() {
        return Err(io::Error::other("receipt directory is a symbolic link"));
    }
    let path = dir.join(".gitignore");
    match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(mut ignore) => ignore.write_all(b"*\n"),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(&path)?.file_type().is_symlink() {
                return Err(io::Error::other("ignore file is a symbolic link"));
            }
            let rules = fs::read_to_string(path)?;
            if rules.lines().any(|s| s == "*") && !rules.lines().any(|s| s.starts_with('!')) {
                Ok(())
            } else {
                Err(io::Error::other(
                    "existing ignore file does not protect receipts",
                ))
            }
        }
        Err(e) => Err(e),
    }
}

fn create(dir: &Path, run: &str) -> io::Result<(String, File)> {
    let path = dir
        .join(format!("{run}.jsonl"))
        .into_os_string()
        .into_string()
        .map_err(|_| io::Error::other("receipt path is not UTF-8"))?;
    fs::create_dir_all(dir)?;
    if fs::symlink_metadata(dir)?.file_type().is_symlink() {
        return Err(io::Error::other("receipt directory is a symbolic link"));
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(&path)?;
    Ok((path, file))
}
