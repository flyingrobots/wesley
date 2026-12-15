//! Integration tests for per-root-type transitive-closure hashing.

use wesley_core::{compute_registry_hash, compute_type_hashes, lower_schema_sdl};

#[test]
fn single_type_closure_hash_matches_whole_schema_registry_hash_without_operation_roots() {
    // Relational oracle: a type's closure IR is the whole-schema IR of a one-type
    // schema less its operation roots, written at the version that needs no roots.
    // Since IR 1.2.0 the whole-schema hash binds the roots, so the two differ.
    let sdl = "type User { id: ID! name: String! }";
    let ir = lower_schema_sdl(sdl).expect("schema should lower");
    let schema_hash = compute_registry_hash(&ir).expect("schema hash should compute");
    let type_hashes = compute_type_hashes(&ir).expect("type hashes should compute");
    let mut rootless = ir;
    rootless.version = "1.0.0".to_owned();
    rootless.operation_roots = None;
    let rootless_hash = compute_registry_hash(&rootless).expect("rootless hash should compute");

    assert_eq!(type_hashes.len(), 1);
    assert_eq!(type_hashes.get("User"), Some(&rootless_hash));
    assert_ne!(type_hashes.get("User"), Some(&schema_hash));
}

#[test]
fn interface_and_union_reachability_propagates_to_referencing_types() {
    let base_sdl = r#"
        interface Node {
            id: ID!
        }

        type Book implements Node {
            id: ID!
            title: String!
        }

        type Author implements Node {
            id: ID!
            name: String!
        }

        union SearchResult = Book | Author

        type SearchResponse {
            results: [SearchResult!]!
        }

        type HealthCheck {
            ok: Boolean!
        }
    "#;
    let base_ir = lower_schema_sdl(base_sdl).expect("base schema should lower");
    let base_hashes = compute_type_hashes(&base_ir).expect("base type hashes should compute");

    let edited_interface_sdl = r#"
        interface Node {
            id: ID!
            version: Int!
        }

        type Book implements Node {
            id: ID!
            version: Int!
            title: String!
        }

        type Author implements Node {
            id: ID!
            name: String!
        }

        union SearchResult = Book | Author

        type SearchResponse {
            results: [SearchResult!]!
        }

        type HealthCheck {
            ok: Boolean!
        }
    "#;
    let edited_ir = lower_schema_sdl(edited_interface_sdl).expect("edited schema should lower");
    let edited_hashes = compute_type_hashes(&edited_ir).expect("edited type hashes should compute");

    assert_ne!(base_hashes.get("Book"), edited_hashes.get("Book"));
    assert_ne!(base_hashes.get("Author"), edited_hashes.get("Author"));
    assert_ne!(
        base_hashes.get("SearchResponse"),
        edited_hashes.get("SearchResponse")
    );
    assert_eq!(
        base_hashes.get("HealthCheck"),
        edited_hashes.get("HealthCheck")
    );
}

#[test]
fn field_argument_input_type_changes_propagate_to_owning_object() {
    let base_sdl = r#"
        input FilterInput {
            limit: Int
        }

        type Query {
            items(filter: FilterInput): [String!]!
        }

        type Status {
            ready: Boolean!
        }
    "#;
    let base_ir = lower_schema_sdl(base_sdl).expect("base schema should lower");
    let base_hashes = compute_type_hashes(&base_ir).expect("base type hashes should compute");

    let edited_sdl = r#"
        input FilterInput {
            limit: Int
            offset: Int
        }

        type Query {
            items(filter: FilterInput): [String!]!
        }

        type Status {
            ready: Boolean!
        }
    "#;
    let edited_ir = lower_schema_sdl(edited_sdl).expect("edited schema should lower");
    let edited_hashes = compute_type_hashes(&edited_ir).expect("edited type hashes should compute");

    assert_ne!(base_hashes.get("Query"), edited_hashes.get("Query"));
    assert_eq!(base_hashes.get("Status"), edited_hashes.get("Status"));
}

#[test]
fn directive_definition_and_enum_value_directive_changes_affect_only_using_types() {
    let base_sdl = r#"
        input TagMeta {
            label: String!
        }

        directive @tag(meta: TagMeta!) on ENUM_VALUE

        enum Role {
            ADMIN @tag(meta: { label: "priv" })
            USER
        }

        type Account {
            role: Role!
        }

        type Ping {
            seq: Int!
        }
    "#;
    let base_ir = lower_schema_sdl(base_sdl).expect("base schema should lower");
    let base_hashes = compute_type_hashes(&base_ir).expect("base type hashes should compute");

    let edited_usage_sdl = r#"
        input TagMeta {
            label: String!
        }

        directive @tag(meta: TagMeta!) on ENUM_VALUE

        enum Role {
            ADMIN @tag(meta: { label: "elevated" })
            USER
        }

        type Account {
            role: Role!
        }

        type Ping {
            seq: Int!
        }
    "#;
    let edited_usage_ir = lower_schema_sdl(edited_usage_sdl).expect("edited usage should lower");
    let edited_usage_hashes =
        compute_type_hashes(&edited_usage_ir).expect("edited usage hashes should compute");

    assert_ne!(
        base_hashes.get("Account"),
        edited_usage_hashes.get("Account")
    );
    assert_eq!(base_hashes.get("Ping"), edited_usage_hashes.get("Ping"));

    // Mutate the directive definition and its argument's input type without changing Role's usage.
    let edited_def_sdl = r#"
        input TagMeta {
            label: String!
            scope: String
        }

        directive @tag(meta: TagMeta!, priority: Int) on ENUM_VALUE

        enum Role {
            ADMIN @tag(meta: { label: "priv" })
            USER
        }

        type Account {
            role: Role!
        }

        type Ping {
            seq: Int!
        }
    "#;
    let edited_def_ir = lower_schema_sdl(edited_def_sdl).expect("edited definition should lower");
    let edited_def_hashes =
        compute_type_hashes(&edited_def_ir).expect("edited definition hashes should compute");

    assert_ne!(base_hashes.get("Account"), edited_def_hashes.get("Account"));
    assert_eq!(base_hashes.get("Ping"), edited_def_hashes.get("Ping"));
}

#[test]
fn adding_directive_to_unrelated_enum_value_does_not_change_other_type_hashes() {
    let base_sdl = r#"
        enum Role {
            ADMIN
            USER
        }

        type Account {
            role: Role!
        }

        type Ping {
            seq: Int!
        }
    "#;
    let base_ir = lower_schema_sdl(base_sdl).expect("base schema should lower");
    let base_hashes = compute_type_hashes(&base_ir).expect("base type hashes should compute");

    let edited_sdl = r#"
        enum Role {
            ADMIN @deprecated(reason: "use SUPERUSER")
            USER
        }

        type Account {
            role: Role!
        }

        type Ping {
            seq: Int!
        }
    "#;
    let edited_ir = lower_schema_sdl(edited_sdl).expect("edited schema should lower");
    let edited_hashes = compute_type_hashes(&edited_ir).expect("edited type hashes should compute");

    assert_ne!(base_hashes.get("Account"), edited_hashes.get("Account"));
    assert_eq!(base_hashes.get("Ping"), edited_hashes.get("Ping"));
}
