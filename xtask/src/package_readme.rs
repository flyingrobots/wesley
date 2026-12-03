//! Resolve local links in each published README against Cargo's package file list.

use crate::docs_check::markdown_links;
use crate::package_archives::cargo_package_file_list;
use crate::release_crates::PUBLISH_CRATES;
use crate::{Error, finish_check};
use std::path::{Component, Path, PathBuf};

pub(super) fn check() -> Result<(), Error> {
    let mut failures = Vec::new();
    for package in PUBLISH_CRATES {
        let readme = Path::new(package.path).join("README.md");
        let content = std::fs::read_to_string(&readme)
            .map_err(|source| Error::Usage(format!("read {}: {source}", readme.display())))?;
        let links = local_links(&content);
        if links.is_empty() {
            continue;
        }
        let files = cargo_package_file_list(package.name)?;
        for link in links {
            if !resolves_in_package(&link, &files) {
                failures.push(format!(
                    "{}: {link} is outside the package or absent",
                    readme.display()
                ));
            }
        }
    }
    finish_check("published README links", failures)
}

fn local_links(content: &str) -> Vec<String> {
    markdown_links(content)
        .into_iter()
        .filter_map(|link| {
            let path = link.split('#').next().unwrap_or_default().trim();
            if path.is_empty()
                || path.starts_with("https://")
                || path.starts_with("http://")
                || path.starts_with("mailto:")
            {
                None
            } else {
                Some(path.to_owned())
            }
        })
        .collect()
}

fn resolves_in_package(link: &str, files: &[String]) -> bool {
    let mut target = PathBuf::new();
    for component in Path::new(link).components() {
        match component {
            Component::Normal(name) => target.push(name),
            Component::CurDir => {}
            Component::ParentDir if target.pop() => {}
            _ => return false,
        }
    }
    files
        .iter()
        .any(|file| Path::new(file).starts_with(&target))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readme_local_links_must_resolve_inside_the_published_file_set() {
        // Class 1: crates ship only the paths Cargo includes in their package.
        let content = "Contact <someone@example.test>. The example is `[ignored](../../)`. [Guide][guide] [Missing](absent.md) [Escapes](../README.md)\n\n[guide]: ./docs/guide.md#intro";
        let files = vec!["docs/guide.md".to_owned(), "README.md".to_owned()];
        let local = local_links(content);
        assert_eq!(
            local,
            ["./docs/guide.md", "absent.md", "../README.md"],
            "local Markdown link destinations"
        );
        let missing: Vec<_> = local
            .into_iter()
            .filter(|path| !resolves_in_package(path, &files))
            .collect();
        assert_eq!(
            missing,
            ["absent.md", "../README.md"],
            "unavailable package link destinations"
        );
    }
}
