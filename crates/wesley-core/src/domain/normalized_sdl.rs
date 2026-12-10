use crate::domain::ir::{
    DirectiveDefinition, EnumMemberDirectives, Field, FieldArgument, TypeDefinition, TypeKind,
    TypeReference, WesleyIR,
};
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type DirectiveArgumentTypes = BTreeMap<String, BTreeMap<String, TypeReference>>;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct SchemaRoots {
    pub(crate) query: Option<String>,
    pub(crate) mutation: Option<String>,
    pub(crate) subscription: Option<String>,
}

impl SchemaRoots {
    pub(crate) fn is_empty(&self) -> bool {
        self.query.is_none() && self.mutation.is_none() && self.subscription.is_none()
    }
}

pub(crate) fn render_normalized_sdl(
    ir: &WesleyIR,
    directive_argument_types: &DirectiveArgumentTypes,
    schema_roots: &SchemaRoots,
) -> String {
    let mut directive_definitions = ir.directive_definitions.iter().collect::<Vec<_>>();
    directive_definitions.sort_by(|left, right| left.name.cmp(&right.name));

    let mut types = ir.types.iter().collect::<Vec<_>>();
    types.sort_by(|left, right| left.name.cmp(&right.name));
    let enum_type_names = ir
        .types
        .iter()
        .filter(|definition| definition.kind == TypeKind::Enum)
        .map(|definition| definition.name.clone())
        .collect::<BTreeSet<_>>();

    let schema_block = render_schema_roots(schema_roots);

    schema_block
        .into_iter()
        .chain(directive_definitions.into_iter().map(|definition| {
            render_directive_definition(definition, directive_argument_types, &enum_type_names)
        }))
        .chain(types.into_iter().map(|definition| {
            render_type_definition(
                definition,
                ir.enum_value_directives.get(&definition.name),
                directive_argument_types,
                &enum_type_names,
            )
        }))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn render_schema_roots(roots: &SchemaRoots) -> Option<String> {
    if roots.is_empty() {
        return None;
    }

    let mut lines = Vec::with_capacity(5);
    lines.push("schema {".to_string());
    if let Some(query) = roots.query.as_deref() {
        lines.push(format!("  query: {query}"));
    }
    if let Some(mutation) = roots.mutation.as_deref() {
        lines.push(format!("  mutation: {mutation}"));
    }
    if let Some(subscription) = roots.subscription.as_deref() {
        lines.push(format!("  subscription: {subscription}"));
    }
    lines.push("}".to_string());
    Some(lines.join("\n"))
}

fn render_directive_definition(
    definition: &DirectiveDefinition,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    let mut lines = Vec::new();
    push_description(&mut lines, "", definition.description.as_deref());

    let arguments = render_arguments(
        &definition.arguments,
        directive_argument_types,
        enum_type_names,
    );
    let repeatable = if definition.repeatable {
        " repeatable"
    } else {
        ""
    };
    let mut locations = definition.locations.clone();
    locations.sort();
    locations.dedup();
    let locations_text = locations
        .into_iter()
        .map(|location| location.as_str())
        .collect::<Vec<_>>()
        .join(" | ");

    lines.push(format!(
        "directive @{}{}{} on {}",
        definition.name, arguments, repeatable, locations_text
    ));
    lines.join("\n")
}

fn render_type_definition(
    definition: &TypeDefinition,
    enum_member_directives: Option<&EnumMemberDirectives>,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    let mut lines = Vec::new();
    push_description(&mut lines, "", definition.description.as_deref());

    let keyword = match definition.kind {
        TypeKind::Scalar => "scalar",
        TypeKind::Enum => "enum",
        TypeKind::Union => "union",
        TypeKind::Object => "type",
        TypeKind::Interface => "interface",
        TypeKind::InputObject => "input",
    };
    let name = &definition.name;
    let directives = render_directives(
        &definition.directives,
        directive_argument_types,
        enum_type_names,
    );
    match definition.kind {
        TypeKind::Scalar => lines.push(format!("{keyword} {name}{directives}")),
        TypeKind::Enum => {
            lines.push(format!("{keyword} {name}{directives} {{"));
            let mut values = definition.enum_values.clone();
            values.sort();
            for value in values {
                let mut line = format!("  {value}");
                if let Some(applications) = enum_member_directives.and_then(|m| m.get(&value)) {
                    for application in applications {
                        line.push(' ');
                        line.push_str(&render_applied_directive(
                            &application.name,
                            &application.arguments,
                            directive_argument_types,
                            enum_type_names,
                        ));
                    }
                }
                lines.push(line);
            }
            lines.push("}".to_string());
        }
        TypeKind::Union => {
            let mut members = definition.union_members.clone();
            members.sort();
            let member_text = if members.is_empty() {
                String::new()
            } else {
                format!(" = {}", members.join(" | "))
            };
            lines.push(format!("{keyword} {name}{directives}{member_text}"));
        }
        TypeKind::Object | TypeKind::Interface | TypeKind::InputObject => {
            let implements = render_implements(&definition.implements);
            lines.push(format!("{keyword} {name}{implements}{directives} {{"));
            let mut fields = definition.fields.iter().collect::<Vec<_>>();
            fields.sort_by(|left, right| left.name.cmp(&right.name));
            for field in fields {
                push_description(&mut lines, "  ", field.description.as_deref());
                lines.push(render_field(
                    field,
                    definition.kind == TypeKind::InputObject,
                    directive_argument_types,
                    enum_type_names,
                ));
            }
            lines.push("}".to_string());
        }
    }

    lines.join("\n")
}

fn render_implements(implements: &[String]) -> String {
    if implements.is_empty() {
        return String::new();
    }

    let mut sorted = implements.to_vec();
    sorted.sort();
    format!(" implements {}", sorted.join(" & "))
}

fn render_field(
    field: &Field,
    input_field: bool,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    let arguments = if input_field {
        String::new()
    } else {
        render_arguments(&field.arguments, directive_argument_types, enum_type_names)
    };
    let default_value = field
        .default_value
        .as_ref()
        .map(|value| {
            format!(
                " = {}",
                render_graphql_value(value, Some(&field.r#type), enum_type_names)
            )
        })
        .unwrap_or_default();

    format!(
        "  {}{}: {}{}{}",
        field.name,
        arguments,
        render_type_reference(&field.r#type),
        default_value,
        render_directives(&field.directives, directive_argument_types, enum_type_names)
    )
}

fn render_arguments(
    arguments: &[FieldArgument],
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    if arguments.is_empty() {
        return String::new();
    }

    let mut sorted = arguments.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| left.name.cmp(&right.name));
    let rendered = sorted
        .into_iter()
        .map(|argument| {
            let default_value = argument
                .default_value
                .as_ref()
                .map(|value| {
                    format!(
                        " = {}",
                        render_graphql_value(value, Some(&argument.r#type), enum_type_names)
                    )
                })
                .unwrap_or_default();
            format!(
                "{}: {}{}{}",
                argument.name,
                render_type_reference(&argument.r#type),
                default_value,
                render_directives(
                    &argument.directives,
                    directive_argument_types,
                    enum_type_names
                )
            )
        })
        .collect::<Vec<_>>()
        .join(", ");

    format!("({rendered})")
}

fn render_type_reference(type_reference: &TypeReference) -> String {
    if type_reference.list_wrappers.is_empty() {
        if type_reference.is_list {
            let inner = format!(
                "{}{}",
                type_reference.base,
                bang_if_false(type_reference.list_item_nullable.unwrap_or(true))
            );
            return format!("[{inner}]{}", bang_if_false(type_reference.nullable));
        }

        return format!(
            "{}{}",
            type_reference.base,
            bang_if_false(type_reference.nullable)
        );
    }

    let mut rendered = format!(
        "{}{}",
        type_reference.base,
        bang_if_false(type_reference.leaf_nullable.unwrap_or(true))
    );
    for wrapper in type_reference.list_wrappers.iter().rev() {
        rendered = format!("[{rendered}]{}", bang_if_false(wrapper.nullable));
    }

    rendered
}

fn render_directives(
    directives: &IndexMap<String, serde_json::Value>,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    if directives.is_empty() {
        return String::new();
    }

    let mut rendered = Vec::new();
    let mut entries = directives.iter().collect::<Vec<_>>();
    entries.sort_by_key(|(name, _)| *name);
    for (name, value) in entries {
        match value {
            serde_json::Value::Array(values) => {
                for value in values {
                    rendered.push(render_directive(
                        name,
                        value,
                        directive_argument_types,
                        enum_type_names,
                    ));
                }
            }
            value => rendered.push(render_directive(
                name,
                value,
                directive_argument_types,
                enum_type_names,
            )),
        }
    }

    format!(" {}", rendered.join(" "))
}

fn render_directive(
    name: &str,
    value: &serde_json::Value,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    let argument_types = directive_argument_types.get(name);
    match value {
        serde_json::Value::Bool(true) => format!("@{name}"),
        serde_json::Value::Object(arguments) => {
            render_applied_directive(name, arguments, directive_argument_types, enum_type_names)
        }
        value => {
            let expected_type = argument_types.and_then(|types| types.get("value"));
            format!(
                "@{name}(value: {})",
                render_graphql_value(value, expected_type, enum_type_names)
            )
        }
    }
}

fn render_applied_directive(
    name: &str,
    arguments: &serde_json::Map<String, serde_json::Value>,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
) -> String {
    if arguments.is_empty() {
        return format!("@{name}");
    }
    let argument_types = directive_argument_types.get(name);
    let mut entries = arguments.iter().collect::<Vec<_>>();
    entries.sort_by_key(|(key, _)| *key);
    let rendered = entries
        .into_iter()
        .map(|(key, value)| {
            let expected_type = argument_types.and_then(|types| types.get(key));
            format!(
                "{key}: {}",
                render_graphql_value(value, expected_type, enum_type_names)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("@{name}({rendered})")
}

fn render_graphql_value(
    value: &serde_json::Value,
    expected_type: Option<&TypeReference>,
    enum_type_names: &BTreeSet<String>,
) -> String {
    match value {
        serde_json::Value::Null => "null".to_string(),
        serde_json::Value::Bool(value) => value.to_string(),
        serde_json::Value::Number(value) => value.to_string(),
        serde_json::Value::String(text) => {
            if expected_type
                .filter(|type_reference| {
                    !type_reference.is_list && enum_type_names.contains(&type_reference.base)
                })
                .is_some()
            {
                return text.clone();
            }

            value.to_string()
        }
        serde_json::Value::Array(values) => {
            let item_type = expected_type.and_then(list_item_type_reference);
            let rendered = values
                .iter()
                .map(|value| render_graphql_value(value, item_type.as_ref(), enum_type_names))
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{rendered}]")
        }
        serde_json::Value::Object(fields) => {
            if fields.is_empty() {
                return "{}".to_string();
            }

            let mut entries = fields.iter().collect::<Vec<_>>();
            entries.sort_by_key(|(key, _)| *key);
            let rendered = entries
                .into_iter()
                .map(|(key, value)| {
                    format!(
                        "{key}: {}",
                        render_graphql_value(value, None, enum_type_names)
                    )
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!("{{ {rendered} }}")
        }
    }
}

fn list_item_type_reference(type_reference: &TypeReference) -> Option<TypeReference> {
    if !type_reference.is_list {
        return None;
    }

    if type_reference.list_wrappers.is_empty() {
        return Some(TypeReference {
            base: type_reference.base.clone(),
            nullable: type_reference.list_item_nullable.unwrap_or(true),
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        });
    }

    let remaining_wrappers = type_reference.list_wrappers[1..].to_vec();
    if remaining_wrappers.is_empty() {
        return Some(TypeReference {
            base: type_reference.base.clone(),
            nullable: type_reference.leaf_nullable.unwrap_or(true),
            is_list: false,
            list_item_nullable: None,
            list_wrappers: Vec::new(),
            leaf_nullable: None,
        });
    }

    Some(TypeReference {
        base: type_reference.base.clone(),
        nullable: remaining_wrappers[0].nullable,
        is_list: true,
        list_item_nullable: Some(
            remaining_wrappers
                .get(1)
                .map(|wrapper| wrapper.nullable)
                .unwrap_or(type_reference.leaf_nullable.unwrap_or(true)),
        ),
        list_wrappers: remaining_wrappers,
        leaf_nullable: type_reference.leaf_nullable,
    })
}

fn push_description(lines: &mut Vec<String>, indent: &str, description: Option<&str>) {
    if let Some(description) = description {
        let escaped = description.replace("\"\"\"", "\\\"\\\"\\\"");
        lines.push(format!("{indent}\"\"\"{escaped}\"\"\""));
    }
}

fn bang_if_false(nullable: bool) -> &'static str {
    if nullable { "" } else { "!" }
}
