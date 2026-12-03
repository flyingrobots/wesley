use super::assert_operation_lowering_error;
use wesley_core::compile_operation_artifact;

#[test]
fn operation_artifact_rejects_invalid_subselection_shapes() {
    let schema = r#"
        type Query {
          profile: Profile!
          version: String!
        }

        type Profile {
          id: ID!
          name: String!
        }
    "#;
    let valid_composite = r#"
        query Profile {
          profile {
            id
          }
        }
    "#;
    let valid_leaf = r#"
        query Version {
          version
        }
    "#;
    let composite_without_selection = r#"
        query Profile {
          profile
        }
    "#;
    let leaf_with_selection = r#"
        query Version {
          version {
            length
          }
        }
    "#;
    let nested_leaf_with_selection = r#"
        query Profile {
          profile {
            id {
              value
            }
          }
        }
    "#;

    compile_operation_artifact(schema, valid_composite, Some("Profile"))
        .expect("composite field with subselection should compile");
    compile_operation_artifact(schema, valid_leaf, Some("Version"))
        .expect("leaf field without subselection should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        composite_without_selection,
        Some("Profile"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        leaf_with_selection,
        Some("Version"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        nested_leaf_with_selection,
        Some("Profile"),
    ));
}

#[test]
fn operation_artifact_rejects_conflicting_response_names() {
    let schema = r#"
        type Query {
          profile: Profile!
        }

        type Profile {
          id: ID!
          name: String!
          friend(id: ID!): Profile!
        }
    "#;
    let valid_duplicate = r#"
        query Profile {
          profile {
            id
            id
          }
        }
    "#;
    let conflicting_aliases = r#"
        query Profile {
          profile {
            value: id
            value: name
          }
        }
    "#;
    let conflicting_arguments = r#"
        query Profile {
          profile {
            friend(id: "a") {
              id
            }
            friend(id: "b") {
              id
            }
          }
        }
    "#;
    let conflicting_fragment = r#"
        query Profile {
          profile {
            value: id
            ...NameValue
          }
        }

        fragment NameValue on Profile {
          value: name
        }
    "#;

    compile_operation_artifact(schema, valid_duplicate, Some("Profile"))
        .expect("identical duplicate response names should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        conflicting_aliases,
        Some("Profile"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        conflicting_arguments,
        Some("Profile"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        conflicting_fragment,
        Some("Profile"),
    ));
}

#[test]
fn operation_artifact_rejects_unsupported_executable_features() {
    let schema = r#"
        interface Node {
          id: ID!
        }

        interface Resource implements Node {
          id: ID!
          path: String!
        }

        type File implements Node & Resource {
          id: ID!
          path: String!
        }

        type Query {
          profile(id: ID!): Profile!
          resource: Resource!
        }

        type Profile {
          id: ID!
          name: String!
        }
    "#;
    let no_interface_inheritance_schema = r#"
        type Query {
          profile(id: ID!): Profile!
        }

        type Profile {
          id: ID!
          name: String!
        }
    "#;
    let variable_default = r#"
        query Profile($id: ID! = "me") {
          profile(id: $id) {
            id
          }
        }
    "#;
    let typename_selection = r#"
        query Profile($id: ID!) {
          profile(id: $id) {
            __typename
            id
          }
        }
    "#;
    let interface_inheritance = r#"
        query Resource {
          resource {
            id
          }
        }
    "#;

    assert_operation_lowering_error(compile_operation_artifact(
        no_interface_inheritance_schema,
        variable_default,
        Some("Profile"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        no_interface_inheritance_schema,
        typename_selection,
        Some("Profile"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        interface_inheritance,
        Some("Resource"),
    ));
}

#[test]
fn operation_artifact_rejects_impossible_fragment_type_conditions() {
    let schema = r#"
        type Query {
          search: SearchResult!
        }

        union SearchResult = File | Issue

        type File {
          path: String!
        }

        type Issue {
          title: String!
        }

        type User {
          name: String!
        }
    "#;
    let valid = r#"
        query Search {
          search {
            ... on File {
              path
            }
          }
        }
    "#;
    let impossible_inline_fragment = r#"
        query Search {
          search {
            ... on User {
              name
            }
          }
        }
    "#;
    let impossible_fragment_spread = r#"
        query Search {
          search {
            ...UserFields
          }
        }

        fragment UserFields on User {
          name
        }
    "#;

    compile_operation_artifact(schema, valid, Some("Search"))
        .expect("compatible fragment type condition should compile");
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        impossible_inline_fragment,
        Some("Search"),
    ));
    assert_operation_lowering_error(compile_operation_artifact(
        schema,
        impossible_fragment_spread,
        Some("Search"),
    ));
}
