use crate::Error;
use semver::Version;

pub(super) fn version_from_tag(tag: &str) -> Result<String, Error> {
    let Some(version) = tag.strip_prefix('v') else {
        return Err(Error::CheckFailed {
            check: "release tag".to_string(),
            failures: vec![format!("tag `{tag}` must start with `v`")],
        });
    };

    version_from_release_arg(version)
}

pub(super) fn version_from_release_arg(version: &str) -> Result<String, Error> {
    let parsed = Version::parse(version).map_err(|source| Error::CheckFailed {
        check: "release version".to_string(),
        failures: vec![format!(
            "version `{version}` must be valid SemVer without build metadata: {source}"
        )],
    })?;
    if !parsed.build.is_empty() {
        return Err(Error::CheckFailed {
            check: "release version".to_string(),
            failures: vec![format!(
                "version `{version}` must not include build metadata"
            )],
        });
    }
    Ok(parsed.to_string())
}
