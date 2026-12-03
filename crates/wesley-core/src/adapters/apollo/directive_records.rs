//! Collects executable directives with their operation and response paths.

use super::executable_value::executable_value_to_json;
use super::{
    SchemaIndex, fragment_type_condition, named_type_name, operation_error, operation_error_value,
    required_name, stable_json_string, validate_fragment_type_condition,
};
use crate::domain::error::WesleyError;
use crate::domain::operation_artifact::DirectiveRecord;
use apollo_parser::cst;
use indexmap::IndexMap;
use std::collections::BTreeMap;

pub(super) fn directive_records_for_operation(
    op: &cst::OperationDefinition,
    root_type: &str,
    root_field: &cst::Field,
    schema: &SchemaIndex<'_>,
    fragments: &BTreeMap<String, cst::FragmentDefinition>,
) -> Result<Vec<DirectiveRecord>, WesleyError> {
    let operation_coordinate = op
        .name()
        .map(|name| format!("Operation.{}", name.text()))
        .unwrap_or_else(|| "Operation.<anonymous>".to_string());
    let mut collector = DirectiveCollector {
        schema,
        fragments,
        active_fragments: Vec::new(),
        records: Vec::new(),
    };
    push_directive_records(
        &operation_coordinate,
        op.directives(),
        &mut collector.records,
    )?;
    collector.collect_field(root_field, root_type)?;
    Ok(collector.records)
}

struct DirectiveCollector<'a> {
    schema: &'a SchemaIndex<'a>,
    fragments: &'a BTreeMap<String, cst::FragmentDefinition>,
    active_fragments: Vec<String>,
    records: Vec<DirectiveRecord>,
}

impl DirectiveCollector<'_> {
    fn collect_field(&mut self, field: &cst::Field, parent_type: &str) -> Result<(), WesleyError> {
        let field_name = required_name(field.name(), "Field selection missing name")?;
        let schema_field = self.schema.field(parent_type, &field_name)?;
        let coordinate = format!("{parent_type}.{field_name}");
        push_directive_records(&coordinate, field.directives(), &mut self.records)?;

        if let Some(selection_set) = field.selection_set() {
            let nested_parent = schema_field.r#type.base.as_str();
            self.schema.require_type(nested_parent)?;
            self.collect_set(&selection_set, nested_parent, &coordinate)?;
        }

        Ok(())
    }

    fn collect_set(
        &mut self,
        selection_set: &cst::SelectionSet,
        parent_type: &str,
        context_coordinate: &str,
    ) -> Result<(), WesleyError> {
        for selection in selection_set.selections() {
            match selection {
                cst::Selection::Field(field) => {
                    self.collect_field(&field, parent_type)?;
                }
                cst::Selection::FragmentSpread(spread) => {
                    let name = spread
                        .fragment_name()
                        .and_then(|fragment_name| fragment_name.name())
                        .map(|name| name.text().to_string())
                        .ok_or_else(|| {
                            operation_error_value("Fragment spread missing name".to_string())
                        })?;

                    if self.active_fragments.contains(&name) {
                        return operation_error(format!(
                            "Cyclic fragment spread detected for fragment '{name}'"
                        ));
                    }

                    let fragment = self.fragments.get(&name).ok_or_else(|| {
                        operation_error_value(format!("Unknown fragment spread '{name}'"))
                    })?;
                    let fragment_parent = fragment_type_condition(fragment)?;
                    validate_fragment_type_condition(
                        parent_type,
                        &fragment_parent,
                        self.schema,
                        &name,
                    )?;

                    let spread_coordinate = if context_coordinate.is_empty() {
                        format!("{parent_type}...{name}")
                    } else {
                        format!("{context_coordinate}...{name}")
                    };
                    push_directive_records(
                        &spread_coordinate,
                        spread.directives(),
                        &mut self.records,
                    )?;
                    push_directive_records(
                        &format!("Fragment.{name}"),
                        fragment.directives(),
                        &mut self.records,
                    )?;

                    self.active_fragments.push(name);
                    if let Some(fragment_selection_set) = fragment.selection_set() {
                        self.collect_set(
                            &fragment_selection_set,
                            &fragment_parent,
                            context_coordinate,
                        )?;
                    }
                    self.active_fragments.pop();
                }
                cst::Selection::InlineFragment(fragment) => {
                    let inline_parent = if let Some(type_condition) = fragment.type_condition() {
                        named_type_name(
                            type_condition.named_type(),
                            "Inline fragment missing type",
                        )?
                    } else {
                        parent_type.to_string()
                    };
                    validate_fragment_type_condition(
                        parent_type,
                        &inline_parent,
                        self.schema,
                        "inline",
                    )?;

                    let inline_coordinate = if context_coordinate.is_empty() {
                        format!("{parent_type}...on {inline_parent}")
                    } else {
                        format!("{context_coordinate}...on {inline_parent}")
                    };
                    push_directive_records(
                        &inline_coordinate,
                        fragment.directives(),
                        &mut self.records,
                    )?;

                    if let Some(inline_selection_set) = fragment.selection_set() {
                        self.collect_set(
                            &inline_selection_set,
                            &inline_parent,
                            &inline_coordinate,
                        )?;
                    }
                }
            }
        }

        Ok(())
    }
}

fn push_directive_records(
    coordinate: &str,
    directives: Option<cst::Directives>,
    records: &mut Vec<DirectiveRecord>,
) -> Result<(), WesleyError> {
    let Some(directives) = directives else {
        return Ok(());
    };

    for directive in directives.directives() {
        let name = required_name(directive.name(), "Directive missing name")?;
        let arguments = extract_executable_directive_arguments(directive.arguments())?;
        let arguments_canonical_json =
            stable_json_string(&arguments, "operation artifact directive")?;
        records.push(DirectiveRecord {
            coordinate: coordinate.to_string(),
            name,
            arguments_canonical_json,
        });
    }

    Ok(())
}

fn extract_executable_directive_arguments(
    arguments: Option<cst::Arguments>,
) -> Result<IndexMap<String, serde_json::Value>, WesleyError> {
    let mut values = IndexMap::new();

    let Some(arguments) = arguments else {
        return Ok(values);
    };

    for argument in arguments.arguments() {
        let name = required_name(argument.name(), "Directive argument missing name")?;
        let value = argument.value().ok_or_else(|| {
            operation_error_value(format!("Directive argument '{name}' missing value"))
        })?;
        if values
            .insert(name.clone(), executable_value_to_json(value)?)
            .is_some()
        {
            return operation_error(format!(
                "Directive argument '{name}' is declared more than once"
            ));
        }
    }

    Ok(values)
}
