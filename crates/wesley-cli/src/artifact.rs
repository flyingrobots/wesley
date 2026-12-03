//! Installation of generated artifacts.
use crate::error::CliError;
use std::fs::{self, File};
use std::io;
use std::path::Path;

pub(crate) fn write_file(path: &Path, content: &str, label: &str) -> Result<(), CliError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| CliError::Io {
            label: format!("{label} directory"),
            path: parent.to_path_buf(),
            source: source.to_string(),
        })?;
    }

    replace(path, |file| {
        std::io::Write::write_all(file, content.as_bytes())
    })
    .map_err(|source| CliError::Io {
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
        Ok(metadata) if metadata.is_file() => {
            File::options().write(true).open(&destination)?;
            Some(metadata.permissions())
        }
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
    write(temporary.as_file_mut())?;
    if let Some(permissions) = existing {
        #[cfg(unix)]
        let permissions = {
            use std::os::unix::fs::PermissionsExt;
            std::fs::Permissions::from_mode(permissions.mode() & 0o777)
        };
        temporary.as_file().set_permissions(permissions)?;
    }
    temporary.as_file().sync_all()?;
    temporary.persist(destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[cfg(target_os = "macos")]
    #[test]
    fn replacement_does_not_drop_a_restrictive_acl() -> io::Result<()> {
        use std::process::Command;

        let dir = tempfile::tempdir()?;
        let path = dir.path().join("out.rs");
        fs::write(&path, b"previous")?;
        assert!(
            Command::new("/bin/chmod")
                .args(["+a", "user:nobody deny read"])
                .arg(&path)
                .status()?
                .success()
        );
        let result = replace(&path, |file| file.write_all(b"new"));
        let acl = Command::new("/bin/ls").arg("-led").arg(&path).output()?;
        assert!(acl.status.success());
        assert!(
            String::from_utf8_lossy(&acl.stdout).contains("user:nobody deny read"),
            "replacement discarded the restrictive ACL"
        );
        let expected: &[u8] = if result.is_ok() { b"new" } else { b"previous" };
        assert_eq!(fs::read(&path)?, expected);
        Ok(())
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
