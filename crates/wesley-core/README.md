# wesley-core

Use the Wesley compiler kernel to parse GraphQL schema definition language (SDL) into a versioned intermediate representation (IR). The schema functions below operate synchronously on strings in memory. They can hash a schema, list its root operations, or classify changes between two revisions.

Use Rust 1.88 or newer. Create an example project and add the released compiler without its optional asynchronous resilience support.

```bash
cargo new wesley-example
cd wesley-example
cargo add wesley-core@=0.4.0-alpha.2 --no-default-features
```

_Listing 1. Create the example project and pin its compiler dependency._

Replace `src/main.rs` with this example and run `cargo run`.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sdl = "type Product { id: ID! name: String! } type Query { product(id: ID!): Product }";

    let ir = wesley_core::lower_schema_sdl(sdl)?;
    let hash = wesley_core::compute_registry_hash(&ir)?;
    let operations = wesley_core::list_schema_operations_sdl(sdl)?;
    println!("{} types, {} operations, hash {hash}", ir.types.len(), operations.len());

    let narrower = "type Product { id: ID! } type Query { product(id: ID!): Product }";
    let delta = wesley_core::diff_schema_sdl(sdl, narrower)?;
    println!("{} types modified", delta.modified_types.len());
    Ok(())
}
```

_Listing 2. Lower a schema, identify it, count its root operations, and detect a removed field._

The example prints two types, one operation, a schema hash, and one modified type.

## Entry points

Start with the SDL-based functions when your input is GraphQL text. Pass the resulting intermediate representation (IR) to a generator or compute its identity for comparison.

| Function                                                           | Gives you                              |
| ------------------------------------------------------------------ | -------------------------------------- |
| `lower_schema_sdl`                                                 | the L1 IR for a schema                 |
| `normalize_schema_sdl`                                             | a canonical SDL rendering              |
| `compute_registry_hash`, `compute_content_hash`                    | SHA-256 hashes of an IR or of text     |
| `list_schema_operations_sdl`                                       | the fields of the root operation types |
| `diff_schema_sdl`                                                  | added, removed, and modified types     |
| `resolve_operation_selections`, `extract_operation_directive_args` | facts about a GraphQL operation        |

_Table 1. Public entry points for working with schema and operation text._

A `schema` definition, together with any `extend schema` bindings, names the root operation types. An operation kind it leaves out has no root, even when a type named `Query`, `Mutation` or `Subscription` exists. Without a `schema` definition, the roots are the object types named `Query`, `Mutation` and `Subscription` that the document defines or extends, and `extend schema` bindings can add the kinds those types leave out. Lowering (`lower_schema_sdl`, `list_schema_operations_sdl`, `normalize_schema_sdl`, and the other schema entry points) refuses a document with more than one `schema` definition, or a `schema` definition that lists no root operation type (such as brace-less `schema @directive`), with a lowering error in the `schema` area; to attach directives to an implicit-root schema, write `extend schema @directive`. A binding for a kind that already has a root replaces it: it replaces an implicit default wherever that type appears, and among several bindings for one kind the last in document order wins. graphql-js does not accept this: it rejects a second binding of a kind, and without a `schema` definition it keeps the type of the default name. This is a known gap: flyingrobots/wesley#1115 tracks rejecting the implicit case.

`normalize_schema_sdl` keeps those roots, along with the schema's description and its schema-level directives. It compares roots by meaning, not by spelling. When the roots are exactly the implicit defaults and the schema has no description it writes no binding, so a schema that binds `query: Query` explicitly and one that leaves it implicit normalize to the same text and the same content hash. Any other set of roots, or a description, becomes one `schema` definition listing every root the schema has, as Listings 3 and 4 show; a kind missing from the list has no root. Schema-level directives go on that definition; on a schema with implicit roots and no description they are written as one `extend schema @...` line, which binds nothing. `normalize_schema_sdl` also refuses a schema-level directive that repeats an argument name, repeats a field name inside an object argument, or nests lists and objects more than 64 levels deep in one argument.

```graphql
schema { query: Storefront }
extend schema { mutation: Checkout }
type Storefront { product(id: ID!): String }
type Checkout { pay(order: ID!): Boolean! }
type Mutation { legacy: Boolean }
```

_Listing 3. A schema with custom roots. `Checkout` is the mutation root; the type named `Mutation` is an ordinary type._

```graphql
schema {
  query: Storefront
  mutation: Checkout
}

type Checkout {
  pay(order: ID!): Boolean!
}

type Mutation {
  legacy: Boolean
}

type Storefront {
  product(id: ID!): String
}
```

_Listing 4. What `normalize_schema_sdl` returns for Listing 3. Both bindings are in one `schema` definition, so reading this text back gives the same roots._

The L1 IR records the effective roots in `operationRoots` (IR `1.2.0`), so two schemas that differ only in their roots have different registry hashes.

Use `compile_operation_artifact` to compile one selected operation against a schema. It returns an artifact containing the compiled operation, requirements, and registration evidence.

Directives are lowered as data with their source names and arguments. The compiler validates declared directives and GraphQL built-ins. It also accepts undeclared names beginning with `wes_` or `wesley_` for externally defined directives. Other undeclared names produce a lowering error.

## The `resilience` feature

Enabled by default, this feature adds an async `LoweringPort` and `ResilientLoweringPort`, which applies a cooperative timeout through the `ninelives` crate. The timeout observes async cancellation points; it cannot interrupt synchronous parsing already under way.

With `default-features = false` the crate compiles without `tokio`, `tower`, `ninelives`, or `async-trait`.

Wesley is pre-1.0. APIs may change between releases; pin an exact version. Apache-2.0.
