//! Whole-file syntax only. No expansion, type resolution or text fallback.

use super::{ApprovalRef, Coverage, DeclarationDigest, Symbol};
use serde::{Serialize, Serializer, ser::SerializeStruct};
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
    pub(super) symbol: Symbol,
    kind: &'static str,
    span: [usize; 2],
    #[serde(flatten)]
    finding: Finding,
}

enum Finding {
    NoMatch,
    Collision {
        canonical: Location,
        identity: Option<DeclarationDigest>,
    },
    Suppressed {
        canonical: Location,
        reference: ApprovalRef,
    },
}

// Report v1 keeps these fields flat, including explicit nulls. The digest
// used to check the transition stays private.
impl Serialize for Finding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (canonical, disposition, exception) = match self {
            Self::NoMatch => (None, "no_match", None),
            Self::Collision { canonical, .. } => (Some(canonical), "collision", None),
            Self::Suppressed {
                canonical,
                reference,
            } => (Some(canonical), "suppressed", Some(reference)),
        };
        let mut fields = serializer.serialize_struct("Finding", 3)?;
        fields.serialize_field("canonical", &canonical)?;
        fields.serialize_field("disposition", disposition)?;
        fields.serialize_field("exception", &exception)?;
        fields.end()
    }
}

impl Declaration {
    pub(super) fn matched(&self) -> bool {
        !matches!(self.finding, Finding::NoMatch)
    }

    pub(super) fn suppress(
        &mut self,
        reviewed_digest: &DeclarationDigest,
        reference: &ApprovalRef,
    ) -> bool {
        let Finding::Collision {
            canonical,
            identity: Some(observed),
        } = &self.finding
        else {
            return false;
        };
        if observed != reviewed_digest {
            return false;
        }
        self.finding = Finding::Suppressed {
            canonical: *canonical,
            reference: reference.clone(),
        };
        true
    }
}

#[derive(Clone, Copy, Serialize)]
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
        let Some(declaration) = locate(source, prefix, ident, (kind, identity), spans) else {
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

// The only reviewed shape is an unattributed public struct with named fields.
// Hash the original bytes, including trivia within the declaration. A new
// attribute must not inherit a digest that starts at the old visibility token.
fn struct_digest(node: &syn::ItemStruct, bytes: &[u8], prefix: usize) -> Option<DeclarationDigest> {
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
    bytes
        .get(start..end)
        .map(super::digest)
        .map(DeclarationDigest)
}

fn locate(
    source: &str,
    prefix: usize,
    ident: &syn::Ident,
    (kind, identity): (&'static str, Option<DeclarationDigest>),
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
    let finding = spans
        .get(symbol)
        .map_or(Finding::NoMatch, |range| Finding::Collision {
            canonical: Location {
                span: [range.start, range.end],
            },
            identity,
        });
    Some(Declaration {
        symbol: Symbol(symbol.to_owned()),
        kind,
        span: [start, end],
        finding,
    })
}
