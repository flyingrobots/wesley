//! Installation of generated artifacts.
mod access;

use crate::error::CliError;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn ensure_distinct_output_entries(left: &Path, right: &Path) -> Result<(), CliError> {
    #[cfg(target_os = "linux")]
    let open = opened_entry_path;
    #[cfg(not(target_os = "linux"))]
    let open = |_: &Path| None;
    compare_output_entries(left, right, comparable_path, open)
}

fn compare_output_entries(
    left: &Path,
    right: &Path,
    resolve: impl Fn(&Path) -> Option<PathBuf>,
    _open: impl Fn(&Path) -> Option<PathBuf>,
) -> Result<(), CliError> {
    #[cfg(unix)]
    if requires_directory(left) || requires_directory(right) {
        return Ok(());
    }

    let resolved = resolve(left).zip(resolve(right));
    if left == right || resolved.as_ref().is_some_and(|(left, right)| left == right) {
        return Err(output_collision());
    }

    // Some Unix filesystems keep the spelling used for lookup.
    #[cfg(unix)]
    if let (Ok(left_file), Ok(right_file)) = (left.metadata(), right.metadata()) {
        use std::os::unix::fs::MetadataExt;
        let same_file = left_file.is_file()
            && right_file.is_file()
            && (left_file.dev(), left_file.ino()) == (right_file.dev(), right_file.ino());
        if same_file {
            if left_file.nlink() == 1 && right_file.nlink() == 1 {
                return Err(output_collision());
            }
            // Procfs reports the directory entry opened by each lookup.
            if let Some((left, right)) = _open(left).zip(_open(right)) {
                return if left == right {
                    Err(output_collision())
                } else {
                    Ok(())
                };
            }

            let comparison = resolved
                .as_ref()
                .map_or(EntryComparison::Unverified, |(left, right)| {
                    compare_directory_entries(left, right)
                });
            return match comparison {
                EntryComparison::Same => Err(output_collision()),
                EntryComparison::Distinct => Ok(()),
                EntryComparison::Unverified => Err(CliError::usage(
                    "--out and --metadata-out could not be verified as distinct output files. Use names stored in a directory that can be listed.",
                )),
            };
        }
    }

    Ok(())
}

fn output_collision() -> CliError {
    CliError::usage("--out and --metadata-out must name different output files")
}

#[cfg(unix)]
fn requires_directory(path: &Path) -> bool {
    let bytes = path.as_os_str().as_encoded_bytes();
    // Path equality discards a trailing separator or dot.
    matches!(
        bytes.rsplit(|byte| *byte == b'/').next(),
        Some(b"" | b"." | b"..")
    )
}

#[cfg(unix)]
#[derive(Debug, Eq, PartialEq)]
enum EntryComparison {
    Same,
    Distinct,
    Unverified,
}

#[cfg(unix)]
fn compare_directory_entries(left: &Path, right: &Path) -> EntryComparison {
    use std::os::unix::fs::MetadataExt;

    let (Some(left_parent), Some(right_parent)) = (left.parent(), right.parent()) else {
        return EntryComparison::Unverified;
    };
    let (Ok(left_dir), Ok(right_dir)) = (left_parent.metadata(), right_parent.metadata()) else {
        return EntryComparison::Unverified;
    };
    if (left_dir.dev(), left_dir.ino()) != (right_dir.dev(), right_dir.ino()) {
        return EntryComparison::Distinct;
    }

    let (Some(left_name), Some(right_name)) = (left.file_name(), right.file_name()) else {
        return EntryComparison::Unverified;
    };
    if left_name == right_name {
        return EntryComparison::Same;
    }

    let Ok(entries) = fs::read_dir(left_parent) else {
        return EntryComparison::Unverified;
    };
    let mut left_found = false;
    let mut right_found = false;
    for entry in entries.flatten() {
        let name = entry.file_name();
        left_found |= name == left_name;
        right_found |= name == right_name;
        if left_found && right_found {
            return EntryComparison::Distinct;
        }
    }
    EntryComparison::Unverified
}

#[cfg(target_os = "linux")]
fn opened_entry_path(path: &Path) -> Option<PathBuf> {
    use std::os::fd::AsRawFd;
    let file = File::open(path)
        .or_else(|_| File::options().write(true).open(path))
        .ok()?;
    fs::read_link(Path::new("/proc/self/fd").join(file.as_raw_fd().to_string())).ok()
}

fn comparable_path(path: &Path) -> Option<PathBuf> {
    let absolute = std::path::absolute(path).ok()?;
    // Canonicalize the existing ancestor when the output or its parent has
    // yet to be created. Retain unresolved components in filesystem order.
    for ancestor in absolute.ancestors() {
        match ancestor.canonicalize() {
            Ok(resolved) if ancestor == absolute => return Some(resolved),
            Ok(resolved) => return Some(resolved.join(absolute.strip_prefix(ancestor).ok()?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    None
}

pub(crate) fn write_file(path: &Path, content: &str, label: &str) -> Result<(), CliError> {
    write_file_checked(path, content, label, || Ok(()))
}

pub(crate) fn write_bytes(path: &Path, content: &[u8], label: &str) -> Result<(), CliError> {
    write_bytes_checked(path, content, label, || Ok(()))
}

pub(crate) fn write_file_checked(
    path: &Path,
    content: &str,
    label: &str,
    check: impl FnOnce() -> Result<(), CliError>,
) -> Result<(), CliError> {
    write_bytes_checked(path, content.as_bytes(), label, check)
}

fn write_bytes_checked(
    path: &Path,
    content: &[u8],
    label: &str,
    check: impl FnOnce() -> Result<(), CliError>,
) -> Result<(), CliError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| CliError::Io {
            label: format!("{label} directory"),
            path: parent.to_path_buf(),
            source: source.to_string(),
        })?;
    }

    check()?;
    replace(path, |file| std::io::Write::write_all(file, content)).map_err(|source| CliError::Io {
        label: label.to_string(),
        path: path.to_path_buf(),
        source: source.to_string(),
    })
}

fn replace(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    // Resolve existing links so their targets receive the new contents.
    let destination = match path.symlink_metadata() {
        Ok(metadata) if metadata.is_symlink() => path.canonicalize()?,
        Ok(_) => path.to_owned(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => path.to_owned(),
        Err(error) => return Err(error),
    };
    let existing = match destination.metadata() {
        Ok(metadata) if metadata.is_file() => Some(File::options().write(true).open(&destination)?),
        Ok(_) => return Err(io::Error::other("output must be a regular file")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };

    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let builder = tempfile::Builder::new();
    #[cfg(unix)]
    let builder = {
        let mut builder = builder;
        if existing.is_none() {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(std::fs::Permissions::from_mode(0o666));
        }
        builder
    };
    let mut temporary = builder.tempfile_in(parent)?;
    let replacing = existing.is_some();
    if let Some(original) = existing {
        access::prepare(&destination, &original, &temporary)?;
        #[cfg(windows)]
        {
            drop(original);
            temporary = copy_windows_streams(&destination, temporary)?;
        }
    }
    write(temporary.as_file_mut())?;
    temporary.as_file().sync_all()?;
    if !replacing {
        // A concurrently created destination has never had its access checked.
        temporary.persist_noclobber(destination)?;
    } else {
        install_existing(temporary, &destination)?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn install_existing(temporary: tempfile::NamedTempFile, destination: &Path) -> io::Result<()> {
    temporary.persist(destination)?;
    Ok(())
}

#[cfg(windows)]
fn copy_windows_streams(
    destination: &Path,
    temporary: tempfile::NamedTempFile,
) -> io::Result<tempfile::NamedTempFile> {
    // Windows CopyFileEx copies all NTFS data streams. Close the original
    // staging handle for the copy, then truncate only the unnamed stream.
    let path = temporary.into_temp_path();
    fs::copy(destination, &path)?;
    let file = File::options().read(true).write(true).open(&path)?;
    let staging = tempfile::NamedTempFile::from_parts(file, path);
    let original = File::open(destination)?;
    access::prepare(destination, &original, &staging)?;
    staging.as_file().set_len(0)?;
    Ok(staging)
}

#[cfg(windows)]
fn install_existing(temporary: tempfile::NamedTempFile, destination: &Path) -> io::Result<()> {
    // A same-directory rename publishes a single complete entry. ReplaceFileW
    // can remove the old destination even when it reports a failed installation.
    let mut staging = temporary.into_temp_path();
    fs::rename(&staging, destination)?;
    staging.disable_cleanup(true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[cfg(unix)]
    #[test]
    fn multiple_links_require_distinct_directory_entries() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let artifact = directory.path().join("Model.rs");
        let backup = directory.path().join("backup.rs");
        let other_dir = directory.path().join("other");
        fs::create_dir(&other_dir)?;
        let other = other_dir.join("Model.rs");
        fs::write(&artifact, "prior contents")?;
        fs::hard_link(&artifact, &backup)?;
        fs::hard_link(&artifact, &other)?;

        assert_eq!(
            compare_directory_entries(&artifact, &backup),
            EntryComparison::Distinct
        );
        assert_eq!(
            compare_directory_entries(&artifact, &other),
            EntryComparison::Distinct
        );
        assert_eq!(
            compare_directory_entries(&artifact, &directory.path().join("model.rs")),
            EntryComparison::Unverified
        );
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn unavailable_entry_paths_refuse_an_unverifiable_output_before_writing() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let artifact = directory.path().join("Model.rs");
        let alias = directory.path().join("alias.rs");
        let backup = directory.path().join("backup.rs");
        fs::write(&artifact, "prior contents")?;
        fs::hard_link(&artifact, &backup)?;
        std::os::unix::fs::symlink(&artifact, &alias)?;

        let resolve = |path: &Path| {
            Some(if path == alias {
                directory.path().join("model.rs")
            } else {
                path.to_owned()
            })
        };
        let check = || compare_output_entries(&artifact, &alias, resolve, |_| None);
        let error = write_file_checked(&artifact, "new contents", "output", check)
            .expect_err("ambiguous aliases must be refused");

        assert_eq!(fs::read(&artifact)?, b"prior contents");
        assert_eq!(fs::read(&backup)?, b"prior contents");
        assert!(
            error
                .to_string()
                .contains("could not be verified as distinct")
        );
        write_file_checked(&artifact, "new contents", "output", || {
            compare_output_entries(&artifact, &backup, resolve, |_| None)
        })
        .expect("stored names identify distinct links");
        assert_eq!(fs::read(&artifact)?, b"new contents");
        assert_eq!(fs::read(&backup)?, b"prior contents");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn identical_entries_under_aliased_parents_report_a_collision() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let artifact = directory.path().join("Model.rs");
        let backup = directory.path().join("backup.rs");
        let linked_parent = directory.path().join("linked");
        fs::write(&artifact, "prior contents")?;
        fs::hard_link(&artifact, &backup)?;
        std::os::unix::fs::symlink(directory.path(), &linked_parent)?;
        let alias = linked_parent.join("Model.rs");

        let error = write_file_checked(&artifact, "new contents", "output", || {
            compare_output_entries(&artifact, &alias, |path| Some(path.to_owned()), |_| None)
        })
        .expect_err("the same entry must be refused");

        assert_eq!(fs::read(&artifact)?, b"prior contents");
        assert_eq!(fs::read(&backup)?, b"prior contents");
        assert!(
            error
                .to_string()
                .contains("must name different output files")
        );
        Ok(())
    }

    #[test]
    fn a_destination_created_during_generation_keeps_its_contents() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("new.rs");
        let result = replace(&path, |file| {
            fs::write(&path, b"other writer")?;
            file.write_all(b"generated")
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(path)?, b"other writer");
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn replacement_preserves_a_named_posix_acl() -> io::Result<()> {
        use xattr::FileExt;

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("out.rs");
        fs::write(&path, b"old")?;
        // Linux POSIX ACL xattr version 2; a named user gets no access,
        // while the other class has read permission.
        let mut acl = 2_u32.to_le_bytes().to_vec();
        for (tag, perm, id) in [
            (1_u16, 6_u16, u32::MAX),
            (2, 0, 65534),
            (4, 4, u32::MAX),
            (16, 4, u32::MAX),
            (32, 4, u32::MAX),
        ] {
            acl.extend(tag.to_le_bytes());
            acl.extend(perm.to_le_bytes());
            acl.extend(id.to_le_bytes());
        }
        let attr = "system.posix_acl_access";
        File::open(&path)?.set_xattr(attr, &acl)?;
        replace(&path, |file| file.write_all(b"new"))?;
        assert_eq!(File::open(&path)?.get_xattr(attr)?, Some(acl));
        assert_eq!(fs::read(path)?, b"new");
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn replacement_preserves_windows_named_streams() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("out.rs");
        let stream = dir.path().join("out.rs:Zone.Identifier");
        fs::write(&path, b"old")?;
        fs::write(&stream, b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
        replace(&path, |file| file.write_all(b"new"))?;
        assert_eq!(fs::read(path)?, b"new");
        assert_eq!(fs::read(stream)?, b"[ZoneTransfer]\r\nZoneId=3\r\n");
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn unrelated_file_data_survives_generation() -> io::Result<()> {
        use xattr::FileExt;
        #[cfg(target_os = "linux")]
        let names = ["user.wesley.example"];
        #[cfg(target_os = "macos")]
        let names = ["user.wesley.example", "com.apple.ResourceFork"];
        for name in names {
            let dir = tempfile::tempdir()?;
            let path = dir.path().join("out.rs");
            fs::write(&path, b"previous")?;
            File::open(&path)?.set_xattr(name, b"independent data")?;
            let result = replace(&path, |file| file.write_all(b"new"));
            assert_eq!(
                File::open(&path)?.get_xattr(name)?,
                Some(b"independent data".to_vec()),
                "replacement discarded {name}"
            );
            let expected: &[u8] = if result.is_ok() { b"new" } else { b"previous" };
            assert_eq!(fs::read(path)?, expected);
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_unrelated_inherited_acl_is_refused_before_writing() -> io::Result<()> {
        use std::process::Command;
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("generated.rs");
        fs::write(&path, b"previous")?;
        assert!(
            Command::new("/bin/chmod")
                .args(["+a", "user:nobody allow read,file_inherit"])
                .arg(dir.path())
                .status()?
                .success()
        );
        let result = replace(&path, |_| {
            panic!("staging permissions must be checked first")
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read(path)?, b"previous");
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn replacement_does_not_drop_a_restrictive_acl() -> io::Result<()> {
        use std::process::Command;

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("out.rs");
        fs::write(&path, b"previous")?;
        let setup = Command::new("/bin/chmod")
            .args(["+a", "user:nobody deny read"])
            .arg(&path)
            .output()?;
        assert!(
            setup.status.success(),
            "could not install the deny-read ACL on {} ({})\n{}",
            path.display(),
            setup.status,
            String::from_utf8_lossy(&setup.stderr)
        );

        let before = numeric_acl_listing(&path)?;
        let original_acl: Vec<_> = before.lines().skip(1).collect();
        assert!(
            original_acl
                .iter()
                .any(|entry| entry.ends_with(" deny read")),
            "the fixture did not receive a deny-read ACL\n{before}"
        );

        let result = replace(&path, |file| file.write_all(b"new"));
        let after = numeric_acl_listing(&path).map_err(|error| {
            io::Error::other(format!(
                "could not inspect the destination after {result:?}\n{error}\noriginal listing\n{before}"
            ))
        })?;
        let current_acl: Vec<_> = after.lines().skip(1).collect();
        assert_eq!(
            current_acl, original_acl,
            "replacement changed the restrictive ACL ({result:?})\noriginal listing\n{before}\ncurrent listing\n{after}"
        );
        let expected: &[u8] = if result.is_ok() { b"new" } else { b"previous" };
        let actual = fs::read(&path);
        assert_eq!(
            actual.as_deref().ok(),
            Some(expected),
            "file read after {result:?} returned {actual:?}\noriginal listing\n{before}\ncurrent listing\n{after}"
        );
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn numeric_acl_listing(path: &Path) -> io::Result<String> {
        use std::process::Command;

        // Numeric mode prints the ACE's UUID rather than resolving an account name.
        // Quote nonprinting path characters so the file header stays on one line.
        let output = Command::new("/bin/ls").arg("-lednq").arg(path).output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "could not list the ACL on {} ({})\n{}",
                path.display(),
                output.status,
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    #[test]
    fn failed_write_preserves_the_complete_previous_artifact() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("generated.rs");
        std::fs::write(&path, "previous")?;
        let result = replace(&path, |file| {
            file.write_all(b"incomplete")?;
            Err(io::Error::other("injected write failure"))
        });
        assert_eq!(result.unwrap_err().to_string(), "injected write failure");
        assert_eq!(std::fs::read_to_string(path)?, "previous");
        assert_eq!(dir.path().read_dir()?.count(), 1);
        Ok(())
    }
}
