//! This module owns the canonical spelling of a schema's own definition in
//! normalized SDL: its description, its schema-level directives and its
//! operation root bindings.

use super::normalized_sdl::push_description;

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

/// Renders the schema's own definition, or `None` when nothing needs writing.
///
/// `directives` is the rendered schema-level directive list: empty, or a
/// leading space followed by the applications. With implicit roots the
/// directives go on `extend schema`, which adds no binding; otherwise they go
/// on the `schema` definition.
pub(crate) fn render_schema_definition(
    form: &SchemaDefinitionForm,
    directives: &str,
) -> Option<String> {
    match form {
        SchemaDefinitionForm::ImplicitRoots if directives.is_empty() => None,
        SchemaDefinitionForm::ImplicitRoots => Some(format!("extend schema{directives}")),
        SchemaDefinitionForm::Definition { description, roots } => {
            let mut lines = Vec::new();
            push_description(&mut lines, "", description.as_deref());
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
