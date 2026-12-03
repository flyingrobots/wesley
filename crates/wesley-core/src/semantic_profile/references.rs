//! Reject unresolved names before admitting the shape to a profile.

use std::collections::BTreeSet;

use wesley_ir::{Field, WesleyIR};

use crate::WesleyError;

pub(super) fn validate(shape: &WesleyIR) -> Result<(), WesleyError> {
    let types = shape
        .types
        .iter()
        .map(|definition| definition.name.as_str())
        .chain(["Int", "Float", "String", "Boolean", "ID"])
        .collect::<BTreeSet<_>>();

    for definition in &shape.types {
        for field in &definition.fields {
            validate_field(&types, &definition.name, field)?;
        }
        for reference in definition
            .implements
            .iter()
            .chain(&definition.union_members)
        {
            require_type(&types, reference, &definition.name)?;
        }
    }
    Ok(())
}

fn validate_field(types: &BTreeSet<&str>, owner: &str, field: &Field) -> Result<(), WesleyError> {
    let coordinate = format!("{owner}.{}", field.name);
    require_type(types, &field.r#type.base, &coordinate)?;
    for argument in &field.arguments {
        let argument_coordinate = format!("{coordinate}({}:)", argument.name);
        require_type(types, &argument.r#type.base, &argument_coordinate)?;
    }
    Ok(())
}

fn require_type(
    types: &BTreeSet<&str>,
    reference: &str,
    coordinate: &str,
) -> Result<(), WesleyError> {
    if types.contains(reference) {
        return Ok(());
    }
    Err(WesleyError::LoweringError {
        message: format!("{coordinate} references undefined type '{reference}'"),
        area: "semantic profile shape".to_owned(),
    })
}
