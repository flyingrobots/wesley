import sys
name, path = sys.argv[1], sys.argv[2]
src = open(path).read()
M = {
 "implicit-roots-ignore-type-extensions": (
  "            cst::Definition::ObjectTypeExtension(node) => node.name(),\n            _ => continue,",
  "            cst::Definition::ObjectTypeExtension(_) => continue,\n            _ => continue,"),
 "implicit-roots-always-default-names": (
  "let default_root = |name: &str| object_type_names.contains(name).then(|| name.to_string());",
  "let default_root = |name: &str| { let _ = object_type_names.contains(name); Some(name.to_string()) };"),
 "schema-extension-counts-as-schema-definition": (
  ".any(|def| matches!(def, cst::Definition::SchemaDefinition(_)));",
  ".any(|def| matches!(def, cst::Definition::SchemaDefinition(_) | cst::Definition::SchemaExtension(_)));"),
 "shorthand-query-falls-back-to-type-query": (
  "            None => OperationType::Query,\n",
  "            None => return Ok(self.query.as_deref().unwrap_or(\"Query\")),\n"),
 "implicit-roots-accept-any-type-kind": (
  "            cst::Definition::ObjectTypeExtension(node) => node.name(),\n            _ => continue,",
  "            cst::Definition::ObjectTypeExtension(node) => node.name(),\n            cst::Definition::InterfaceTypeDefinition(node) => node.name(),\n            cst::Definition::InputObjectTypeDefinition(node) => node.name(),\n            cst::Definition::EnumTypeDefinition(node) => node.name(),\n            cst::Definition::UnionTypeDefinition(node) => node.name(),\n            _ => continue,"),
 "root-binding-first-wins": (
  "            root_types.mutation = Some(named_type);",
  "            root_types.mutation.get_or_insert(named_type);"),
 "extension-subscription-binding-dropped": (
  "        } else if operation_type.subscription_token().is_some() {\n            root_types.subscription = Some(named_type);\n        }",
  "        } else if operation_type.subscription_token().is_some() && root_types.subscription.is_none() && root_types.query.is_none() {\n            root_types.subscription = Some(named_type);\n        }"),
}
old, new = M[name]
assert src.count(old) == 1, (name, src.count(old))
open(path, "w").write(src.replace(old, new))
