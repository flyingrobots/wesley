//! Consumer-owned test [`SemanticProfile`] and JSON Schema validators for the
//! KEN M02 structural transport contract (`flyingrobots/wesley#1244`).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;
use wesley_core::{
    Field, SchemaDirectiveApplication, SemanticProfile, TypeDefinition, TypeKind, WesleyIR,
};
use wesley_ir::SemanticProfileId;

pub(crate) const KEN_VOCABULARY_HEADER: &str = r#"
enum KenEvidenceRole {
  DIRECT
  PSEUDONYMOUS
  PUBLIC
  QUASI
  SENSITIVE
  UNKNOWN
}

enum KenRelationshipCardinality {
  MANY_TO_ONE
}

enum KenRelationshipAlignment {
  SAME_CUT
}

directive @kenUnit(domain: String!, key: [String!]!) on OBJECT
directive @kenField(domain: String, roles: [KenEvidenceRole!]) on FIELD_DEFINITION
directive @kenLink(
  name: String!
  key: [String!]!
  to: String!
  target: [String!]!
  cardinality: KenRelationshipCardinality!
  alignment: KenRelationshipAlignment!
  roles: [KenEvidenceRole!]!
) repeatable on OBJECT
"#;

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct UnitTransport {
    pub(crate) domain: String,
    pub(crate) key: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct FieldTransport {
    pub(crate) base_type: String,
    pub(crate) nullable: bool,
    pub(crate) domain: Option<String>,
    pub(crate) roles: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RelationTransport {
    pub(crate) privacy_unit: Option<UnitTransport>,
    pub(crate) fields: BTreeMap<String, FieldTransport>,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LinkTransport {
    pub(crate) name: String,
    pub(crate) from: String,
    pub(crate) key: Vec<String>,
    pub(crate) to: String,
    pub(crate) target: Vec<String>,
    pub(crate) cardinality: String,
    pub(crate) alignment: String,
    pub(crate) roles: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct KenTransportSnapshot {
    pub(crate) relations: BTreeMap<String, RelationTransport>,
    pub(crate) links: Vec<LinkTransport>,
}

#[derive(Debug, Error)]
pub(crate) enum KenTransportError {
    #[error("{coordinate} carries unsupported directive @{directive}")]
    UnsupportedDirective {
        coordinate: String,
        directive: String,
    },
    #[error("{coordinate} has malformed directive @{directive}: {detail}")]
    MalformedDirective {
        coordinate: String,
        directive: String,
        detail: String,
    },
    #[error("{coordinate} references unknown field '{field}' on type '{relation}'")]
    UnknownFieldReference {
        coordinate: String,
        relation: String,
        field: String,
    },
    #[error("{coordinate} references unknown target type '{target}'")]
    UnknownTargetType { coordinate: String, target: String },
}

pub(crate) struct KenM02TransportProfile {
    identity: SemanticProfileId,
    calls: Cell<u8>,
}

impl KenM02TransportProfile {
    pub(crate) fn new() -> Self {
        Self {
            identity: SemanticProfileId::try_from("ken.m02.transport/v1".to_owned())
                .expect("fixture profile identity is valid"),
            calls: Cell::new(0),
        }
    }

    pub(crate) fn call_count(&self) -> u8 {
        self.calls.get()
    }
}

impl SemanticProfile for KenM02TransportProfile {
    type Model = KenTransportSnapshot;
    type Error = KenTransportError;

    fn identity(&self) -> &SemanticProfileId {
        &self.identity
    }

    fn normalize(&self, ir: &WesleyIR) -> Result<Self::Model, Self::Error> {
        self.calls.set(self.calls.get().saturating_add(1));

        reject_unsupported_non_object_directives(ir)?;

        let objects: BTreeMap<&str, &TypeDefinition> = ir
            .types
            .iter()
            .filter(|ty| ty.kind == TypeKind::Object)
            .map(|ty| (ty.name.as_str(), ty))
            .collect();

        let mut relations = BTreeMap::new();
        let mut links = Vec::new();

        for (&type_name, &ty) in &objects {
            reject_unsupported_object_directives(type_name, ty)?;

            let field_names: BTreeSet<&str> =
                ty.fields.iter().map(|field| field.name.as_str()).collect();
            let privacy_unit = ty
                .directives
                .get("kenUnit")
                .map(|val| parse_unit(type_name, val, &field_names))
                .transpose()?;

            let mut fields = BTreeMap::new();
            for field in &ty.fields {
                fields.insert(field.name.clone(), parse_field(type_name, field)?);
            }

            if let Some(link_value) = ty.directives.get("kenLink") {
                collect_links(type_name, link_value, &field_names, &objects, &mut links)?;
            }

            relations.insert(
                type_name.to_owned(),
                RelationTransport {
                    privacy_unit,
                    fields,
                },
            );
        }

        Ok(KenTransportSnapshot { relations, links })
    }

    fn normalize_schema(
        &self,
        ir: &WesleyIR,
        schema_directives: &[SchemaDirectiveApplication],
    ) -> Result<Self::Model, Self::Error> {
        if let Some(first) = schema_directives.first() {
            self.calls.set(self.calls.get().saturating_add(1));
            return Err(KenTransportError::UnsupportedDirective {
                coordinate: "schema".to_owned(),
                directive: first.name().to_owned(),
            });
        }
        self.normalize(ir)
    }
}

fn reject_unsupported_non_object_directives(ir: &WesleyIR) -> Result<(), KenTransportError> {
    for ty in &ir.types {
        if ty.kind == TypeKind::Object {
            continue;
        }
        if let Some(directive) = ty.directives.keys().next() {
            return Err(KenTransportError::UnsupportedDirective {
                coordinate: ty.name.clone(),
                directive: directive.clone(),
            });
        }
        for field in &ty.fields {
            if let Some(directive) = field.directives.keys().next() {
                return Err(KenTransportError::UnsupportedDirective {
                    coordinate: format!("{}.{}", ty.name, field.name),
                    directive: directive.clone(),
                });
            }
            for arg in &field.arguments {
                if let Some(directive) = arg.directives.keys().next() {
                    return Err(KenTransportError::UnsupportedDirective {
                        coordinate: format!("{}.{}({})", ty.name, field.name, arg.name),
                        directive: directive.clone(),
                    });
                }
            }
        }
    }
    for (enum_name, members) in &ir.enum_value_directives {
        for (member_name, apps) in members {
            if let Some(app) = apps.first() {
                return Err(KenTransportError::UnsupportedDirective {
                    coordinate: format!("{enum_name}.{member_name}"),
                    directive: app.name.clone(),
                });
            }
        }
    }
    Ok(())
}

fn reject_unsupported_object_directives(
    type_name: &str,
    ty: &TypeDefinition,
) -> Result<(), KenTransportError> {
    if let Some(unknown) = ty
        .directives
        .keys()
        .find(|name| !matches!(name.as_str(), "kenUnit" | "kenLink"))
    {
        return Err(KenTransportError::UnsupportedDirective {
            coordinate: type_name.to_owned(),
            directive: unknown.clone(),
        });
    }
    Ok(())
}

fn require_object<'a>(
    coordinate: &str,
    directive: &str,
    value: &'a Value,
) -> Result<&'a Map<String, Value>, KenTransportError> {
    value
        .as_object()
        .ok_or_else(|| KenTransportError::MalformedDirective {
            coordinate: coordinate.to_owned(),
            directive: directive.to_owned(),
            detail: "expected directive argument object".to_owned(),
        })
}

fn require_string(
    coordinate: &str,
    directive: &str,
    map: &Map<String, Value>,
    key: &str,
) -> Result<String, KenTransportError> {
    map.get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
        .ok_or_else(|| KenTransportError::MalformedDirective {
            coordinate: coordinate.to_owned(),
            directive: directive.to_owned(),
            detail: format!("missing non-empty string argument '{key}'"),
        })
}

fn require_string_list(
    coordinate: &str,
    directive: &str,
    map: &Map<String, Value>,
    key: &str,
) -> Result<Vec<String>, KenTransportError> {
    let items = map.get(key).and_then(Value::as_array).ok_or_else(|| {
        KenTransportError::MalformedDirective {
            coordinate: coordinate.to_owned(),
            directive: directive.to_owned(),
            detail: format!("missing list argument '{key}'"),
        }
    })?;
    if items.is_empty() {
        return Err(KenTransportError::MalformedDirective {
            coordinate: coordinate.to_owned(),
            directive: directive.to_owned(),
            detail: format!("list argument '{key}' must be non-empty"),
        });
    }
    items
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .filter(|text| !text.is_empty())
                .map(ToOwned::to_owned)
                .ok_or_else(|| KenTransportError::MalformedDirective {
                    coordinate: coordinate.to_owned(),
                    directive: directive.to_owned(),
                    detail: format!("list argument '{key}' expects non-empty strings"),
                })
        })
        .collect()
}

fn parse_unit(
    type_name: &str,
    value: &Value,
    field_names: &BTreeSet<&str>,
) -> Result<UnitTransport, KenTransportError> {
    let map = require_object(type_name, "kenUnit", value)?;
    let domain = require_string(type_name, "kenUnit", map, "domain")?;
    let key = require_string_list(type_name, "kenUnit", map, "key")?;
    for component in &key {
        if !field_names.contains(component.as_str()) {
            return Err(KenTransportError::UnknownFieldReference {
                coordinate: format!("{type_name}.@kenUnit"),
                relation: type_name.to_owned(),
                field: component.clone(),
            });
        }
    }
    Ok(UnitTransport { domain, key })
}

fn parse_field(type_name: &str, field: &Field) -> Result<FieldTransport, KenTransportError> {
    let coordinate = format!("{type_name}.{}", field.name);
    if let Some(unknown) = field.directives.keys().find(|name| *name != "kenField") {
        return Err(KenTransportError::UnsupportedDirective {
            coordinate,
            directive: unknown.clone(),
        });
    }
    for arg in &field.arguments {
        if let Some(directive) = arg.directives.keys().next() {
            return Err(KenTransportError::UnsupportedDirective {
                coordinate: format!("{coordinate}({})", arg.name),
                directive: directive.clone(),
            });
        }
    }
    let (domain, roles) = match field.directives.get("kenField") {
        None => (None, None),
        Some(value) => {
            let map = require_object(&coordinate, "kenField", value)?;
            let domain = match map.get("domain") {
                None | Some(Value::Null) => None,
                Some(Value::String(text)) if !text.is_empty() => Some(text.clone()),
                Some(_) => {
                    return Err(KenTransportError::MalformedDirective {
                        coordinate,
                        directive: "kenField".to_owned(),
                        detail: "argument 'domain' must be a non-empty string".to_owned(),
                    });
                }
            };
            let roles = match map.get("roles") {
                None | Some(Value::Null) => None,
                Some(_) => Some(require_string_list(&coordinate, "kenField", map, "roles")?),
            };
            (domain, roles)
        }
    };
    Ok(FieldTransport {
        base_type: field.r#type.base.clone(),
        nullable: field.r#type.nullable,
        domain,
        roles,
    })
}

fn collect_links(
    type_name: &str,
    value: &Value,
    source_fields: &BTreeSet<&str>,
    objects: &BTreeMap<&str, &TypeDefinition>,
    out: &mut Vec<LinkTransport>,
) -> Result<(), KenTransportError> {
    let entries: Vec<&Value> = match value {
        Value::Array(items) => items.iter().collect(),
        single => vec![single],
    };
    for entry in entries {
        out.push(parse_single_link(type_name, entry, source_fields, objects)?);
    }
    Ok(())
}

fn parse_single_link(
    type_name: &str,
    value: &Value,
    source_fields: &BTreeSet<&str>,
    objects: &BTreeMap<&str, &TypeDefinition>,
) -> Result<LinkTransport, KenTransportError> {
    let coordinate = format!("{type_name}.@kenLink");
    let map = require_object(&coordinate, "kenLink", value)?;
    let name = require_string(&coordinate, "kenLink", map, "name")?;
    let key = require_string_list(&coordinate, "kenLink", map, "key")?;
    let to = require_string(&coordinate, "kenLink", map, "to")?;
    let target = require_string_list(&coordinate, "kenLink", map, "target")?;
    let cardinality = require_string(&coordinate, "kenLink", map, "cardinality")?;
    let alignment = require_string(&coordinate, "kenLink", map, "alignment")?;
    let roles = require_string_list(&coordinate, "kenLink", map, "roles")?;

    for component in &key {
        if !source_fields.contains(component.as_str()) {
            return Err(KenTransportError::UnknownFieldReference {
                coordinate,
                relation: type_name.to_owned(),
                field: component.clone(),
            });
        }
    }
    let target_type =
        objects
            .get(to.as_str())
            .ok_or_else(|| KenTransportError::UnknownTargetType {
                coordinate: coordinate.clone(),
                target: to.clone(),
            })?;
    let target_fields: BTreeSet<&str> = target_type
        .fields
        .iter()
        .map(|field| field.name.as_str())
        .collect();
    for component in &target {
        if !target_fields.contains(component.as_str()) {
            return Err(KenTransportError::UnknownFieldReference {
                coordinate,
                relation: to,
                field: component.clone(),
            });
        }
    }

    Ok(LinkTransport {
        name,
        from: type_name.to_owned(),
        key,
        to,
        target,
        cardinality,
        alignment,
        roles,
    })
}

pub(crate) fn ir_producer_validator() -> jsonschema::Validator {
    let mut schema: Value =
        serde_json::from_str(include_str!("../../../../schemas/ir.schema.json"))
            .expect("IR schema parses");
    let definitions = schema
        .get_mut("definitions")
        .and_then(Value::as_object_mut)
        .expect("IR schema has definitions");
    for definition in definitions.values_mut().filter_map(Value::as_object_mut) {
        if definition.contains_key("properties") {
            definition.insert("additionalProperties".to_owned(), Value::Bool(false));
        }
    }
    jsonschema::validator_for(&schema).expect("IR producer schema compiles")
}

pub(crate) fn envelope_validator() -> jsonschema::Validator {
    let shape: Value = serde_json::from_str(include_str!("../../../../schemas/ir.schema.json"))
        .expect("IR schema parses");
    let schema: Value = serde_json::from_str(include_str!(
        "../../../../schemas/wesley-semantic-ir-v1.schema.json"
    ))
    .expect("semantic IR schema parses");
    let registry = jsonschema::Registry::new()
        .add("https://wesley.dev/schemas/ir.schema.json", shape)
        .expect("shape schema URI registers")
        .prepare()
        .expect("registry compiles");
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("envelope schema compiles")
}
