//! Collect declaration sites from the same syntax tree used for shape lowering.

use std::collections::BTreeMap;

use super::{
    ApolloLoweringAdapter, directive_definitions, lowering_error_value, parse_document,
    schema_directives,
};
use crate::{
    DeclarationKind, DirectiveDefinition, SchemaDirectiveApplication, SourceDeclaration,
    SourceDirective, WesleyError, WesleyIR,
};
use apollo_parser::{
    SyntaxNode,
    cst::{self, CstNode},
};

pub(crate) struct Parsed {
    document: cst::Document,
    pub(crate) declarations: Vec<SourceDeclaration>,
    pub(crate) definitions: BTreeMap<String, DirectiveDefinition>,
}

impl Parsed {
    pub(crate) fn lower(&self) -> Result<(WesleyIR, Vec<SchemaDirectiveApplication>), WesleyError> {
        let shape = ApolloLoweringAdapter::new(0).lower_document(&self.document)?;
        Ok((
            shape,
            schema_directives::schema_directive_applications(&self.document)?,
        ))
    }
}

pub(crate) fn parse(sdl: &str) -> Result<Parsed, WesleyError> {
    if sdl.len() > 262_144 {
        return Err(lowering_error_value(
            "profile source",
            "schema exceeds 256 KiB".into(),
        ));
    }
    let document = parse_document(sdl)?;
    if document
        .syntax()
        .descendants()
        .filter_map(cst::Name::cast)
        .any(|name| name.text().len() > 256)
    {
        return Err(lowering_error_value(
            "profile source",
            "name exceeds 256 bytes".into(),
        ));
    }
    let repeatable = schema_directives::repeatable_directive_names_from_document(&document)?;
    let definitions =
        directive_definitions::directive_definitions_from_document(&document, &repeatable)?;
    let mut declarations = Vec::new();
    for definition in document.definitions() {
        collect(&definition, &mut declarations)?;
    }
    Ok(Parsed {
        document,
        definitions,
        declarations,
    })
}

fn collect(
    definition: &cst::Definition,
    declarations: &mut Vec<SourceDeclaration>,
) -> Result<(), WesleyError> {
    use cst::Definition as D;
    let name = definition.name();
    let owner = name
        .as_ref()
        .map_or_else(|| "schema".into(), |name| name.text().to_string());
    let kind = match definition {
        D::DirectiveDefinition(_) => DeclarationKind::Directive,
        D::SchemaDefinition(_)
        | D::SchemaExtension(_)
        | D::OperationDefinition(_)
        | D::FragmentDefinition(_) => DeclarationKind::Other,
        _ if definition.is_extension_definition() => DeclarationKind::Extension,
        _ => DeclarationKind::Type,
    };
    let coordinate = if kind == DeclarationKind::Directive {
        format!("@{owner}")
    } else {
        owner.clone()
    };
    record(definition.syntax(), name, coordinate, kind, declarations)?;
    for node in definition.syntax().descendants().skip(1) {
        let (kind, name) = member(&node);
        if kind == DeclarationKind::Other
            && !node
                .children()
                .any(|child| cst::Directives::can_cast(child.kind()))
        {
            continue;
        }
        let coordinate = member_coordinate(&node, &owner, name.as_ref())?;
        record(&node, name, coordinate, kind, declarations)?;
    }
    Ok(())
}

fn member_coordinate(
    node: &SyntaxNode,
    owner: &str,
    name: Option<&cst::Name>,
) -> Result<String, WesleyError> {
    let Some(name) = name else {
        return Ok(owner.to_owned());
    };
    let member = name.text();
    let Some(arguments) = node.parent().and_then(cst::ArgumentsDefinition::cast) else {
        return Ok(format!("{owner}.{member}"));
    };
    // GraphQL arguments belong to the field or directive that declared them.
    let parent = arguments.syntax().parent();
    if let Some(field) = parent.clone().and_then(cst::FieldDefinition::cast) {
        let field = super::schema_types::type_node_name(field.name(), "field missing name")?;
        return Ok(format!("{owner}.{field}({member}:)"));
    }
    if parent.and_then(cst::DirectiveDefinition::cast).is_some() {
        return Ok(format!("@{owner}({member}:)"));
    }
    Err(lowering_error_value(
        "profile source",
        format!("no field or directive declares argument '{member}'"),
    ))
}

fn member(node: &SyntaxNode) -> (DeclarationKind, Option<cst::Name>) {
    if let Some(field) = cst::FieldDefinition::cast(node.clone()) {
        return (DeclarationKind::Field, field.name());
    }
    if let Some(input) = cst::InputValueDefinition::cast(node.clone()) {
        let kind = if node
            .parent()
            .and_then(cst::InputFieldsDefinition::cast)
            .is_some()
        {
            DeclarationKind::Field
        } else {
            DeclarationKind::Other
        };
        return (kind, input.name());
    }
    if let Some(value) = cst::EnumValueDefinition::cast(node.clone()) {
        return (
            DeclarationKind::EnumValue,
            value.enum_value().and_then(|value| value.name()),
        );
    }
    (DeclarationKind::Other, None)
}

fn record(
    node: &SyntaxNode,
    name: Option<cst::Name>,
    coordinate: String,
    kind: DeclarationKind,
    declarations: &mut Vec<SourceDeclaration>,
) -> Result<(), WesleyError> {
    let offset = usize::from(
        name.as_ref()
            .map_or(node, CstNode::syntax)
            .text_range()
            .start(),
    );
    let directives = node
        .children()
        .filter_map(cst::Directives::cast)
        .flat_map(|directives| directives.directives())
        .map(application)
        .collect::<Result<_, _>>()?;
    let field_type = if kind == DeclarationKind::Field {
        let name = node
            .children()
            .find_map(cst::Type::cast)
            .and_then(|ty| ty.syntax().descendants().find_map(cst::NamedType::cast))
            .and_then(|named| named.name());
        Some(super::schema_types::type_node_name(
            name,
            "field type missing name",
        )?)
    } else {
        None
    };
    declarations.push(SourceDeclaration {
        coordinate,
        field_type,
        kind,
        offset,
        directives,
    });
    Ok(())
}

fn application(directive: cst::Directive) -> Result<SourceDirective, WesleyError> {
    let name = super::schema_types::type_node_name(directive.name(), "directive missing name")?;
    let mut arguments = Vec::new();
    for argument in directive
        .arguments()
        .iter()
        .flat_map(cst::Arguments::arguments)
    {
        let key = super::schema_types::type_node_name(argument.name(), "argument missing name")?;
        let string = match argument.value() {
            Some(cst::Value::StringValue(value)) => Some(String::from(value)),
            _ => None,
        };
        arguments.push((key, string));
    }
    Ok(SourceDirective { name, arguments })
}
