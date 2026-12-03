//! Check documentation links, packaged READMEs, forbidden literals and the retirement ledger.

use crate::node_retirement::check_node_retirement_ledger;
use crate::{EXIT_FAILURE, Error, display_path, package_readme};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub(super) fn run_docs_check() -> Result<(), Error> {
    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    check_doc_links(&root)?;
    package_readme::check()?;
    check_forbidden_literals()?;
    check_node_retirement_ledger()?;
    Ok(())
}

fn check_doc_links(root: &Path) -> Result<(), Error> {
    let mut markdown_files = Vec::new();
    collect_markdown_files(root, &mut markdown_files)?;

    let mut failures = Vec::new();
    for file in markdown_files {
        let content = fs::read_to_string(&file).map_err(|source| {
            Error::Usage(format!("failed to read `{}`: {source}", file.display()))
        })?;

        for link in markdown_links(&content) {
            let mut target_link = link.trim().to_string();
            if target_link.is_empty()
                || target_link.starts_with("http://")
                || target_link.starts_with("https://")
                || target_link.starts_with("mailto:")
                || target_link.starts_with("//")
            {
                continue;
            }

            if let Some((without_anchor, _anchor)) = target_link.split_once('#') {
                target_link = without_anchor.to_string();
            }
            if target_link.is_empty() {
                continue;
            }

            let Some(base) = file.parent() else {
                continue;
            };
            let target = match target_link.strip_prefix('/') {
                Some(root_relative) => root.join(root_relative),
                None => base.join(&target_link),
            };
            if !target.is_file() && !target.is_dir() {
                failures.push(format!("{}: {link}", display_path(root, &file)));
            }
        }
    }

    if failures.is_empty() {
        println!("✅ No broken relative links found in markdown docs");
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "doc links".to_string(),
            failures,
        })
    }
}

fn collect_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), Error> {
    const IGNORED_DIRS: &[&str] = &[".git", "node_modules", ".wesley", "out", "target"];

    let entries = fs::read_dir(dir)
        .map_err(|source| Error::Usage(format!("failed to read `{}`: {source}", dir.display())))?;

    for entry in entries {
        let entry = entry.map_err(|source| {
            Error::Usage(format!(
                "failed to read entry in `{}`: {source}",
                dir.display()
            ))
        })?;
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| {
            Error::Usage(format!("failed to inspect `{}`: {source}", path.display()))
        })?;
        let name = entry.file_name();
        let name = name.to_string_lossy();

        if name.starts_with(".DS_Store") {
            continue;
        }

        if file_type.is_dir() {
            if IGNORED_DIRS.contains(&name.as_ref()) {
                continue;
            }
            collect_markdown_files(&path, out)?;
        } else if file_type.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
        {
            out.push(path);
        }
    }

    Ok(())
}

pub(super) fn markdown_links(content: &str) -> Vec<String> {
    use pulldown_cmark::{Event, LinkType, Parser, Tag};

    Parser::new(content)
        .filter_map(|event| match event {
            Event::Start(Tag::Link {
                link_type: LinkType::Email,
                dest_url,
                ..
            }) => Some(format!("mailto:{dest_url}")),
            Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.into_string()),
            _ => None,
        })
        .collect()
}

fn check_forbidden_literals() -> Result<(), Error> {
    let root = env::current_dir()
        .map_err(|source| Error::Usage(format!("failed to resolve current directory: {source}")))?;
    let mut literals = vec![["", "Users", "james", ""].join("/")];
    if let Ok(extra) = env::var("WESLEY_FORBIDDEN_LITERALS") {
        literals.extend(
            extra
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToOwned::to_owned),
        );
    }

    let output = Command::new("git")
        .args(["ls-files", "-z"])
        .output()
        .map_err(|source| Error::Usage(format!("failed to run `git ls-files`: {source}")))?;
    if !output.status.success() {
        return Err(Error::CommandFailed {
            command: "git ls-files -z".to_string(),
            code: output.status.code().unwrap_or(i32::from(EXIT_FAILURE)),
        });
    }

    let mut failures = Vec::new();
    for raw_path in output.stdout.split(|byte| *byte == 0) {
        if raw_path.is_empty() {
            continue;
        }
        let pathname = String::from_utf8_lossy(raw_path);
        let path = root.join(pathname.as_ref());
        let Ok(content) = fs::read(&path) else {
            continue;
        };

        for literal in &literals {
            if content
                .windows(literal.len())
                .any(|window| window == literal.as_bytes())
            {
                failures.push(format!("{pathname}: {literal}"));
            }
        }
    }

    if failures.is_empty() {
        println!("✅ No forbidden machine-local path literals found");
        Ok(())
    } else {
        Err(Error::CheckFailed {
            check: "forbidden literals".to_string(),
            failures,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documentation_links_beginning_with_a_slash_use_the_repository_root() {
        let repo = tempfile::tempdir().expect("open a temporary repository");
        let guide = repo.path().join("guide");
        fs::create_dir(&guide).expect("create the guide directory");
        let target = repo
            .path()
            .file_name()
            .expect("temporary repository has a name");
        let target = format!("{}.md", target.to_string_lossy());
        fs::write(repo.path().join(&target), "# Welcome\n").expect("write a root document");
        fs::write(
            guide.join("README.md"),
            format!("[Welcome](/{target}#welcome)\n"),
        )
        .expect("write a root-relative link from a nested guide");

        check_doc_links(repo.path()).expect("root-relative link resolves");
    }

    #[test]
    fn documentation_leaves_protocol_relative_urls_outside_local_checks() {
        let repo = tempfile::tempdir().expect("open a temporary repository");
        fs::write(
            repo.path().join("README.md"),
            "[Guide](//example.invalid/guide.md)\n",
        )
        .expect("write the protocol-relative link");

        check_doc_links(repo.path()).expect("protocol-relative link is outside local checks");
    }
}
