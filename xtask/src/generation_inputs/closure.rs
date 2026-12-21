//! Resolve the declared composition before giving one captured SDL document to Wesley.

use super::{
    canonical_bytes, read,
    recipe::{Recipe, logical},
    sha256,
};
use crate::Error;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

const MAX_DOCUMENTS: usize = 64;
const MAX_BYTES: u64 = 1_048_576;

pub(super) struct Closure {
    pub(super) sdl: String,
    pub(super) digest: String,
    pub(super) documents: BTreeMap<String, Value>,
}

type Graph<'a> = BTreeMap<&'a str, &'a [String]>;

fn resolve(recipe: &Recipe) -> Result<Graph<'_>, Error> {
    if recipe.documents.len() > MAX_DOCUMENTS {
        return Err(Error::Usage(format!("more than {MAX_DOCUMENTS} documents")));
    }
    let mut graph = Graph::new();
    let mut names = BTreeSet::new();
    for doc in &recipe.documents {
        logical(&doc.path)?;
        if !names.insert(doc.path.to_lowercase()) {
            return Err(Error::Usage(format!("duplicate document {}", doc.path)));
        }
        let mut imports = BTreeSet::new();
        for name in &doc.imports {
            logical(name)?;
            if !imports.insert(name) {
                return Err(Error::Usage(format!("duplicate import {name}")));
            }
        }
        graph.insert(&doc.path, &doc.imports);
    }
    check_ancestors(&names)?;
    Ok(graph)
}

// A prior vector has no source tree to consult. Each document must be able
// to exist as a regular file beside all the others, in any declaration order.
fn check_ancestors(names: &BTreeSet<String>) -> Result<(), Error> {
    for name in names {
        let mut path = name.as_str();
        while let Some((parent, _)) = path.rsplit_once('/') {
            if names.contains(parent) {
                return Err(Error::Usage(format!(
                    "document path collision: {parent} is a directory in {name}"
                )));
            }
            path = parent;
        }
    }
    Ok(())
}

// Depth is bounded by the number of distinct declared nodes. Shared imports
// contribute their declarations exactly once at their first dependency visit.
fn visit<'a>(
    path: &'a str,
    graph: &Graph<'a>,
    active: &mut BTreeSet<&'a str>,
    order: &mut Vec<&'a str>,
) -> Result<(), Error> {
    if order.contains(&path) {
        return Ok(());
    }
    let imports = graph
        .get(path)
        .ok_or_else(|| Error::Usage(format!("undeclared document {path}")))?;
    if !active.insert(path) {
        return Err(Error::Usage(format!("cyclic import at {path}")));
    }
    for child in *imports {
        visit(child, graph, active, order)?;
    }
    active.remove(path);
    order.push(path);
    Ok(())
}

fn document(root: &Path, name: &str, remaining: u64) -> Result<String, Error> {
    let mut path = root.to_owned();
    for part in name.split('/') {
        path.push(part);
        let meta = fs::symlink_metadata(&path)
            .map_err(|_| Error::Usage(format!("cannot read document {name}")))?;
        if meta.is_symlink() {
            return Err(Error::Usage(format!("link in document path {name}")));
        }
    }
    let text = String::from_utf8(read(&path, remaining, "document")?)
        .map_err(|_| Error::Usage(format!("invalid UTF-8 in {name}")))?;
    if text.starts_with('\u{feff}') {
        return Err(Error::Usage(format!("byte order mark in {name}")));
    }
    Ok(text)
}

pub(super) fn ordered(recipe: &Recipe) -> Result<(Graph<'_>, Vec<&str>), Error> {
    let graph = resolve(recipe)?;
    let mut order = Vec::new();
    visit(&recipe.root, &graph, &mut BTreeSet::new(), &mut order)?;
    if graph.len() != order.len() {
        return Err(Error::Usage(
            "unreachable document in declared graph".into(),
        ));
    }
    Ok((graph, order))
}

pub(super) fn capture(root: &Path, recipe: &Recipe) -> Result<Closure, Error> {
    let (graph, order) = ordered(recipe)?;
    let mut documents = BTreeMap::new();
    let mut normalized = BTreeMap::new();
    let mut remaining = MAX_BYTES;
    let mut sdl = String::new();
    for path in order {
        let raw = document(root, path, remaining)?;
        remaining = remaining
            .checked_sub(u64::try_from(raw.len()).unwrap_or(u64::MAX))
            .ok_or_else(|| Error::Usage("SDL exceeds closure limit".into()))?;
        let text = raw.replace("\r\n", "\n").replace('\r', "\n");
        if !documents.is_empty() {
            sdl.push('\n');
        }
        sdl.push_str(&text);
        documents.insert(
            path.to_owned(),
            json!({
                "imports": graph.get(path), "sha256": sha256(raw.as_bytes())
            }),
        );
        normalized.insert(path, text);
    }
    if documents
        .keys()
        .map(String::as_str)
        .ne(graph.keys().copied())
    {
        return Err(Error::Usage(
            "document reads differ from declared graph".into(),
        ));
    }
    let pairs = Value::Array(
        normalized
            .iter()
            .map(|(name, text)| json!([name, text]))
            .collect(),
    );
    Ok(Closure {
        sdl,
        digest: sha256(&canonical_bytes(&pairs)?),
        documents,
    })
}
