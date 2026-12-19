//! GraphQL operation analysis data.

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use super::ir::TypeReference;

/// Arguments extracted from a directive attached to a GraphQL operation.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OperationDirectiveArgs {
    /// Directive name without the leading `@`.
    pub directive_name: String,
    /// Directive arguments represented as JSON-compatible values.
    pub arguments: IndexMap<String, serde_json::Value>,
}

/// GraphQL root operation type.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OperationType {
    /// GraphQL query root field.
    Query,
    /// GraphQL mutation root field.
    Mutation,
    /// GraphQL subscription root field.
    Subscription,
}

/// A field argument on a schema root operation.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OperationArgument {
    /// Argument name.
    pub name: String,
    /// Argument type reference.
    pub r#type: TypeReference,
    /// Default value, if the schema declares one.
    #[serde(
        default,
        deserialize_with = "deserialize_present_default",
        skip_serializing_if = "Option::is_none"
    )]
    pub default_value: Option<serde_json::Value>,
    /// Generic map of directives attached to the argument.
    pub directives: IndexMap<String, serde_json::Value>,
}

/// A root schema operation field described as domain-empty data.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SchemaOperation {
    /// Root operation kind for the field.
    pub operation_type: OperationType,
    /// Root GraphQL object type that owns this operation field.
    pub root_type_name: String,
    /// Root field name.
    pub field_name: String,
    /// Root field arguments.
    pub arguments: Vec<OperationArgument>,
    /// Root field result type.
    pub result_type: TypeReference,
    /// Generic map of directives attached to the root field.
    pub directives: IndexMap<String, serde_json::Value>,
}

impl SchemaOperation {
    /// Renders the root field's directives as compact JSON in declaration order.
    #[must_use]
    pub fn directives_json(&self) -> String {
        DirectiveObject(&self.directives).to_string()
    }
}

struct DirectiveObject<'a>(&'a IndexMap<String, serde_json::Value>);

// Serde's Option decoder folds explicit JSON null into None. Only a missing
// member means that the GraphQL argument declares no default.
fn deserialize_present_default<'de, D>(
    deserializer: D,
) -> Result<Option<serde_json::Value>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    serde_json::Value::deserialize(deserializer).map(Some)
}

impl std::fmt::Display for DirectiveObject<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("{")?;
        for (index, (name, value)) in self.0.iter().enumerate() {
            if index > 0 {
                formatter.write_str(",")?;
            }
            let key = serde_json::Value::String(name.clone());
            write!(formatter, "{key}:{value}")?;
        }
        formatter.write_str("}")
    }
}

#[cfg(test)]
mod tests {
    use super::{IndexMap, OperationType, SchemaOperation, TypeReference};

    #[test]
    fn operation_directives_json_matches_the_ordered_serde_encoding()
    -> Result<(), serde_json::Error> {
        let mut operation = SchemaOperation {
            operation_type: OperationType::Query,
            root_type_name: "Query".to_owned(),
            field_name: "viewer".to_owned(),
            arguments: Vec::new(),
            result_type: TypeReference {
                base: "String".to_owned(),
                nullable: true,
                is_list: false,
                list_item_nullable: None,
                list_wrappers: Vec::new(),
                leaf_nullable: None,
            },
            directives: IndexMap::new(),
        };
        assert_eq!(
            operation.directives_json(),
            "{}",
            "empty operation directives"
        );

        operation.directives.insert(
            "z\n\"\\🦀".to_owned(),
            serde_json::json!([{"nested": "\u{0000}\t雪"}, null, 12.5]),
        );
        operation
            .directives
            .insert("a".to_owned(), serde_json::json!(false));
        // The previous emitter implementation serialized the ordered map with Serde.
        assert_eq!(
            operation.directives_json(),
            serde_json::to_string(&operation.directives)?,
            "operation directives with escaped keys and values in declaration order"
        );
        Ok(())
    }
}
