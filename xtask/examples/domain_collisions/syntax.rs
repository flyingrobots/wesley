//! Whole-file syntax only. No expansion, type resolution or text fallback.

use super::Coverage;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};
use syn::{Item, visit::Visit};

// Only top-level declarations are candidates, but syntax that limits the
// report can occur anywhere, including in a type, field or initializer.
#[derive(Default)]
struct Limits(BTreeSet<&'static str>);

impl<'ast> Visit<'ast> for Limits {
    fn visit_attribute(&mut self, attribute: &'ast syn::Attribute) {
        self.0.insert("unevaluated_attributes");
        syn::visit::visit_attribute(self, attribute);
    }

    fn visit_macro(&mut self, _: &'ast syn::Macro) {
        self.0.insert("unexpanded_macro");
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        self.0.insert("nested_scope");
        syn::visit::visit_block(self, block);
    }

    fn visit_item(&mut self, item: &'ast Item) {
        match item {
            Item::Mod(_) | Item::Fn(_) | Item::Impl(_) | Item::Trait(_) | Item::ForeignMod(_) => {
                self.0.insert("nested_scope");
            }
            Item::Verbatim(_) => {
                self.0.insert("unresolved_item");
            }
            _ => {}
        }
        syn::visit::visit_item(self, item);
    }
}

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
    let mut limits = Limits::default();
    limits.visit_file(&file);
    for statement in file.items {
        let (ident, kind) = match statement {
            Item::Struct(node) => (node.ident, "struct"),
            Item::Enum(node) => (node.ident, "enum"),
            Item::Type(node) => (node.ident, "alias"),
            _ => continue,
        };
        let Some(declaration) = locate(source, prefix, &ident, kind, spans) else {
            return Coverage::Failed {
                diagnostic: "unresolved identifier location".into(),
            };
        };
        declarations.push(declaration);
    }
    Coverage::Parsed {
        declarations,
        limits: limits.0,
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
