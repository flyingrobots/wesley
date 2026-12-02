//! Lower enum member names and their directive applications together.

use super::{directive_application, lowering_error_value, push_unique, TypeBuildAccumulator};
use crate::WesleyError;
use apollo_parser::cst;

pub(super) fn collect(
    values: cst::EnumValuesDefinition,
    acc: &mut TypeBuildAccumulator,
) -> Result<(), WesleyError> {
    for member in values.enum_value_definitions() {
        let name = member
            .enum_value()
            .and_then(|value| value.name())
            .map(|name| name.text().to_string())
            .ok_or_else(|| lowering_error_value("enum", "Enum value missing name".to_owned()))?;
        if let Some(applications) = member.directives() {
            let uses = acc.enum_value_directives.entry(name.clone()).or_default();
            // The document checker reports unlawful repeats with the source coordinate.
            for directive in applications.directives() {
                uses.push(directive_application::parse(directive)?);
            }
        }
        push_unique(&mut acc.enum_values, name);
    }
    Ok(())
}
