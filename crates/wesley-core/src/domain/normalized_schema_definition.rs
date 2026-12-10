//! This module owns the canonical spelling of a schema's own definition in
//! normalized SDL: its description, its schema-level directives and its
//! operation root bindings.

use std::collections::BTreeMap;

/// The effective operation roots of a schema: for each operation kind, the
/// name of the type that serves it, or `None` when the schema has no such root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RootBindings {
    pub(crate) query: Option<String>,
    pub(crate) mutation: Option<String>,
    pub(crate) subscription: Option<String>,
}

impl RootBindings {
    pub(crate) const fn is_empty(&self) -> bool {
        self.query.is_none() && self.mutation.is_none() && self.subscription.is_none()
    }
}

/// How normalized SDL writes a schema's own definition.
///
/// Two documents that mean the same get the same form, and two that differ in
/// a root binding or in the description get different ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SchemaDefinitionForm {
    /// The effective roots are exactly the implicit defaults and the schema has
    /// no description. No root binding is written, so the text matches what an
    /// implicit-root document has always normalized to.
    ImplicitRoots,
    /// A `schema` definition lists every effective root. Leaving a kind out of
    /// that list is how an absent root is written, so the list is complete.
    Definition {
        description: Option<String>,
        roots: RootBindings,
    },
}

/// One directive application on the schema, with each argument already spelled
/// as a canonical GraphQL literal.
///
/// The literals come from the source, not from the IR: the IR holds argument
/// values as JSON, where an enum name, a string, and an integer too wide for
/// 64 bits share one form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SchemaDirectiveSpelling {
    pub(crate) name: String,
    pub(crate) arguments: BTreeMap<String, String>,
}

/// Everything a schema says about itself, as normalized SDL writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SchemaDefinition {
    pub(crate) form: SchemaDefinitionForm,
    /// Applications from the `schema` definition and its extensions, in
    /// document order.
    pub(crate) directives: Vec<SchemaDirectiveSpelling>,
}

/// Renders the schema's own definition, or `None` when nothing needs writing.
///
/// With implicit roots the directives go on `extend schema`, which adds no
/// binding; otherwise they go on the `schema` definition.
pub(crate) fn render_schema_definition(definition: &SchemaDefinition) -> Option<String> {
    let directives = render_directives(&definition.directives);
    match &definition.form {
        SchemaDefinitionForm::ImplicitRoots if directives.is_empty() => None,
        SchemaDefinitionForm::ImplicitRoots => Some(format!("extend schema{directives}")),
        SchemaDefinitionForm::Definition { description, roots } => {
            let mut lines = description
                .iter()
                .map(|text| render_description(text))
                .collect::<Vec<_>>();
            lines.push(format!("schema{directives} {{"));
            let bindings = [
                ("query", &roots.query),
                ("mutation", &roots.mutation),
                ("subscription", &roots.subscription),
            ];
            for (kind, root) in bindings {
                if let Some(type_name) = root {
                    lines.push(format!("  {kind}: {type_name}"));
                }
            }
            lines.push("}".to_string());
            Some(lines.join("\n"))
        }
    }
}

/// Renders the applications as they are ordered at every other site: by
/// directive name, repeats of one name in document order, arguments by name.
/// The result is empty, or a leading space followed by the applications.
fn render_directives(directives: &[SchemaDirectiveSpelling]) -> String {
    let mut ordered = directives.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.name.cmp(&right.name));
    ordered
        .into_iter()
        .map(|directive| {
            if directive.arguments.is_empty() {
                return format!(" @{}", directive.name);
            }
            let arguments = directive
                .arguments
                .iter()
                .map(|(name, literal)| format!("{name}: {literal}"))
                .collect::<Vec<_>>()
                .join(", ");
            format!(" @{}({arguments})", directive.name)
        })
        .collect()
}

/// Writes a description as a GraphQL string that reads back as exactly `text`.
///
/// A block string is used when it holds the value as written, which is the
/// spelling type descriptions have. Any other value is written as a quoted
/// string with escapes, on one line.
fn render_description(text: &str) -> String {
    if block_string_holds(text) {
        format!("\"\"\"{text}\"\"\"")
    } else {
        serde_json::Value::from(text).to_string()
    }
}

/// Whether `"""text"""` reads back as `text` (GraphQL October 2021, section
/// 2.9.4). Reading a block string drops the indentation its later lines share
/// and its blank first and last lines, turns a carriage return into a line
/// feed, and ends at the first `"""`; a closing quote or backslash would run
/// into the delimiter.
fn block_string_holds(text: &str) -> bool {
    if text.is_empty() {
        return true;
    }
    if text.contains("\"\"\"") || text.ends_with(['"', '\\']) {
        return false;
    }
    if text
        .chars()
        .any(|character| character.is_control() && !matches!(character, '\n' | '\t'))
    {
        return false;
    }

    let is_blank = |line: &str| {
        line.chars()
            .all(|character| matches!(character, ' ' | '\t'))
    };
    let mut lines = text.split('\n');
    let first = lines.next().unwrap_or_default();
    let later = lines.collect::<Vec<_>>();
    let last = later.last().copied().unwrap_or(first);
    if is_blank(first) || is_blank(last) {
        return false;
    }
    // The shared indentation is zero when some later line with text starts at
    // the margin. The last line has text, so such a line can exist.
    later.is_empty()
        || later
            .iter()
            .any(|line| !is_blank(line) && !line.starts_with([' ', '\t']))
}
