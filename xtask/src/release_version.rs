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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_prep_version_does_not_require_existing_git_tag() {
        assert_eq!(version_from_release_arg("0.0.1").unwrap(), "0.0.1");
        assert_eq!(
            version_from_release_arg("0.0.1-alpha.1").unwrap(),
            "0.0.1-alpha.1"
        );
    }

    #[test]
    fn semver_rejects_leading_zeroes_and_empty_prereleases() {
        assert!(version_from_tag("v01.2.3").is_err());
        assert!(version_from_tag("v1.2.3-").is_err());
    }
}
