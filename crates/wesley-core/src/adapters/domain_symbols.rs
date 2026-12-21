//! Apollo source coordinates for the advisory Rust name experiment.
//! Locations refer to the original SDL and never enter the structural IR.

use std::{collections::BTreeMap, ops::Range};

use crate::{TypeKind, WesleyError, lower_schema_sdl};
use apollo_parser::{
    Parser,
    cst::{CstNode, Definition},
};

/// Map object, input object, interface and enum names to their defining
/// identifier tokens. Ranges are half-open byte offsets into `sdl`; extensions
/// do not move the definition. Performs no I/O and allocates in proportion
/// to the input. The ordinary Wesley lowerer remains the admission boundary.
///
/// # Errors
///
/// Returns Wesley's lowering error, or a location error if a validated name
/// cannot be tied to its original bytes. Inputs are limited to one MiB.
///
/// # Examples
///
/// ```
/// use wesley_core::adapters::domain_symbols::definition_spans;
/// let spans = definition_spans("type Plan { title: String }")?;
/// assert_eq!(spans.get("Plan"), Some(&(5..9)));
/// # Ok::<(), wesley_core::WesleyError>(())
/// ```
pub fn definition_spans(sdl: &str) -> Result<BTreeMap<String, Range<usize>>, WesleyError> {
    if sdl.len() > 1_048_576 {
        return Err(location_error("schema exceeds 1 MiB"));
    }
    let ir = lower_schema_sdl(sdl)?;
    // The IR deliberately does not retain the syntax tree. Only this opt-in
    // observer pays for a second traversal of the same immutable Apollo input.
    let tree = Parser::new(sdl).parse();
    let mut spans = BTreeMap::new();
    for definition in tree.document().definitions() {
        let name = match definition {
            Definition::ObjectTypeDefinition(node) => node.name(),
            Definition::InputObjectTypeDefinition(node) => node.name(),
            Definition::InterfaceTypeDefinition(node) => node.name(),
            Definition::EnumTypeDefinition(node) => node.name(),
            _ => continue,
        }
        .ok_or_else(|| location_error("missing definition name"))?;
        let range = name.syntax().text_range();
        let span = usize::from(range.start())..usize::from(range.end());
        let symbol = name.text().to_string();
        if sdl.get(span.clone()) != Some(&symbol) || spans.insert(symbol, span).is_some() {
            return Err(location_error("ambiguous definition location"));
        }
    }
    for ty in ir.types {
        if matches!(
            ty.kind,
            TypeKind::Object | TypeKind::InputObject | TypeKind::Interface | TypeKind::Enum
        ) && !spans.contains_key(&ty.name)
        {
            return Err(location_error("missing canonical definition location"));
        }
    }
    Ok(spans)
}

fn location_error(message: &str) -> WesleyError {
    WesleyError::LoweringError {
        area: "domain symbols".to_owned(),
        message: message.to_owned(),
    }
}
