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
    pub(super) symbol: String,
    kind: &'static str,
    span: [usize; 2],
    canonical: Option<Location>,
    disposition: &'static str,
    exception: Option<String>,
    #[serde(skip)]
    declaration_sha256: Option<String>,
}

impl Declaration {
    pub(super) fn matched(&self) -> bool {
        self.canonical.is_some()
    }

    pub(super) fn suppress(&mut self, reviewed_digest: &str, reference: &str) -> bool {
        if !self.matched() || self.declaration_sha256.as_deref() != Some(reviewed_digest) {
            return false;
        }
        self.disposition = "suppressed";
        self.exception = Some(reference.to_owned());
        true
    }
}

#[derive(Serialize)]
struct Location {
    span: [usize; 2],
}

pub(super) fn inspect(bytes: &[u8], spans: &Spans, mode: super::ReviewMode) -> Coverage {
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
        let (ident, kind, identity) = match &statement {
            Item::Struct(node) => {
                let digest = match mode {
                    super::ReviewMode::Off => None,
                    super::ReviewMode::Ws03 => struct_digest(node, bytes, prefix),
                };
                (&node.ident, "struct", digest)
            }
            Item::Enum(node) => (&node.ident, "enum", None),
            Item::Type(node) => (&node.ident, "alias", None),
            _ => continue,
        };
        let Some(mut declaration) = locate(source, prefix, ident, kind, spans) else {
            return Coverage::Failed {
                diagnostic: "unresolved identifier location".into(),
            };
        };
        declaration.declaration_sha256 = identity;
        declarations.push(declaration);
    }
    Coverage::Parsed {
        declarations,
        limits: limits.0,
    }
}

// The only reviewed shape is an unattributed public struct with named fields.
// Hash the original bytes, including trivia within the declaration. A new
// attribute must not inherit a digest that starts at the old visibility token.
fn struct_digest(node: &syn::ItemStruct, bytes: &[u8], prefix: usize) -> Option<String> {
    let ([], syn::Visibility::Public(vis), syn::Fields::Named(fields)) =
        (node.attrs.as_slice(), &node.vis, &node.fields)
    else {
        return None;
    };
    let start = vis.span.byte_range().start.checked_add(prefix)?;
    let end = fields
        .brace_token
        .span
        .close()
        .byte_range()
        .end
        .checked_add(prefix)?;
    bytes.get(start..end).map(super::digest)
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
        declaration_sha256: None,
    })
}
