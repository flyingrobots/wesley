//! Whole-file syntax only. No expansion, type resolution or text fallback.

use super::Coverage;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};
use syn::Item;

pub(super) type Spans = BTreeMap<String, Range<usize>>;

#[derive(Serialize)]
pub(super) struct Declaration {
    symbol: String,
    kind: &'static str,
    span: [usize; 2],
    canonical: Option<Location>,
    disposition: &'static str,
    exception: Option<String>,
}

impl Declaration {
    pub(super) fn matched(&self) -> bool {
        self.canonical.is_some()
    }
}

#[derive(Serialize)]
struct Location {
    span: [usize; 2],
}

pub(super) fn inspect(bytes: &[u8], spans: &Spans) -> Coverage {
    let source = match std::str::from_utf8(bytes) {
        Ok(source) => source,
        Err(error) => {
            return Coverage::Failed {
                diagnostic: error.to_string(),
            };
        }
    };
    let file = match syn::parse_file(source) {
        Ok(file) => file,
        Err(error) => {
            return Coverage::Failed {
                diagnostic: error.to_string(),
            };
        }
    };
    // syn strips these prefixes before computing proc-macro2 byte ranges.
    let prefix = source
        .strip_prefix('\u{feff}')
        .map_or(0, |_| '\u{feff}'.len_utf8())
        .saturating_add(file.shebang.as_ref().map_or(0, String::len));
    let mut declarations = Vec::new();
    let mut limits = BTreeSet::new();
    for statement in file.items {
        let (ident, kind, attrs) = match statement {
            Item::Struct(node) => (node.ident, "struct", node.attrs),
            Item::Enum(node) => (node.ident, "enum", node.attrs),
            Item::Type(node) => (node.ident, "alias", node.attrs),
            Item::Macro(_) => {
                limits.insert("unexpanded_macro");
                continue;
            }
            Item::Mod(_) | Item::Fn(_) | Item::Impl(_) | Item::Trait(_) | Item::ForeignMod(_) => {
                limits.insert("nested_scope");
                continue;
            }
            Item::Verbatim(_) => {
                limits.insert("unresolved_item");
                continue;
            }
            _ => continue,
        };
        if !attrs.is_empty() {
            limits.insert("unevaluated_attributes");
        }
        let Some(declaration) = locate(source, prefix, &ident, kind, spans) else {
            return Coverage::Failed {
                diagnostic: "unresolved identifier location".into(),
            };
        };
        declarations.push(declaration);
    }
    Coverage::Parsed {
        declarations,
        limits,
    }
}

fn locate(
    source: &str,
    prefix: usize,
    ident: &syn::Ident,
    kind: &'static str,
    spans: &Spans,
) -> Option<Declaration> {
    let range = ident.span().byte_range();
    let start = range.start.checked_add(prefix)?;
    let end = range.end.checked_add(prefix)?;
    let token = source.get(start..end)?;
    if ident != token {
        return None;
    }
    let symbol = token.strip_prefix("r#").unwrap_or(token);
    let canonical = spans.get(symbol).map(|range| Location {
        span: [range.start, range.end],
    });
    Some(Declaration {
        symbol: symbol.to_owned(),
        kind,
        span: [start, end],
        disposition: if canonical.is_some() {
            "collision"
        } else {
            "no_match"
        },
        canonical,
        exception: None,
    })
}
