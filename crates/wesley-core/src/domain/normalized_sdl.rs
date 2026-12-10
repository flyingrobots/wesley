use super::normalized_literal::{
    InputObjectFieldTypes, UNTYPED_INPUT_OBJECTS, render_graphql_value,
};
use super::normalized_schema_definition::{SchemaDefinitionForm, render_schema_definition};
use crate::domain::ir::{
    DirectiveDefinition, EnumMemberDirectives, Field, FieldArgument, TypeDefinition, TypeKind,
    TypeReference, WesleyIR,
};
use indexmap::IndexMap;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type DirectiveArgumentTypes = BTreeMap<String, BTreeMap<String, TypeReference>>;

pub(crate) fn render_normalized_sdl(
    ir: &WesleyIR,
    directive_argument_types: &DirectiveArgumentTypes,
    schema_definition: &SchemaDefinitionForm,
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

    // Schema-level directives are new in normalized SDL, so their arguments are
    // written with input object field types from the start. The other sites
    // keep the untyped spelling until its digests are decided.
    let input_object_field_types = ir
        .types
        .iter()
        .filter(|definition| definition.kind == TypeKind::InputObject)
        .map(|definition| {
            let fields = definition
                .fields
                .iter()
                .map(|field| (field.name.clone(), field.r#type.clone()))
                .collect();
            (definition.name.clone(), fields)
        })
        .collect::<InputObjectFieldTypes>();
    let schema_directives = render_directives(
        &ir.schema_directives,
        directive_argument_types,
        &enum_type_names,
        &input_object_field_types,
    );

    render_schema_definition(schema_definition, &schema_directives)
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
        &UNTYPED_INPUT_OBJECTS,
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
                            &UNTYPED_INPUT_OBJECTS,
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
                render_graphql_value(
                    value,
                    Some(&field.r#type),
                    enum_type_names,
                    &UNTYPED_INPUT_OBJECTS
                )
            )
        })
        .unwrap_or_default();

    format!(
        "  {}{}: {}{}{}",
        field.name,
        arguments,
        render_type_reference(&field.r#type),
        default_value,
        render_directives(
            &field.directives,
            directive_argument_types,
            enum_type_names,
            &UNTYPED_INPUT_OBJECTS
        )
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
                        render_graphql_value(
                            value,
                            Some(&argument.r#type),
                            enum_type_names,
                            &UNTYPED_INPUT_OBJECTS
                        )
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
                    enum_type_names,
                    &UNTYPED_INPUT_OBJECTS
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
    input_object_field_types: &InputObjectFieldTypes,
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
                        input_object_field_types,
                    ));
                }
            }
            value => rendered.push(render_directive(
                name,
                value,
                directive_argument_types,
                enum_type_names,
                input_object_field_types,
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
    input_object_field_types: &InputObjectFieldTypes,
) -> String {
    let argument_types = directive_argument_types.get(name);
    match value {
        serde_json::Value::Bool(true) => format!("@{name}"),
        serde_json::Value::Object(arguments) => render_applied_directive(
            name,
            arguments,
            directive_argument_types,
            enum_type_names,
            input_object_field_types,
        ),
        value => {
            let expected_type = argument_types.and_then(|types| types.get("value"));
            format!(
                "@{name}(value: {})",
                render_graphql_value(
                    value,
                    expected_type,
                    enum_type_names,
                    input_object_field_types
                )
            )
        }
    }
}

fn render_applied_directive(
    name: &str,
    arguments: &serde_json::Map<String, serde_json::Value>,
    directive_argument_types: &DirectiveArgumentTypes,
    enum_type_names: &BTreeSet<String>,
    input_object_field_types: &InputObjectFieldTypes,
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
                render_graphql_value(
                    value,
                    expected_type,
                    enum_type_names,
                    input_object_field_types
                )
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("@{name}({rendered})")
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
