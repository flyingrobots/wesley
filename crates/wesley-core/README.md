# wesley-core

Use the Wesley compiler kernel to parse GraphQL schema definition language (SDL) into a versioned intermediate representation (IR). The schema functions below operate synchronously on strings in memory. They can hash a schema, list its root operations, or classify changes between two revisions.

To run the example against this source revision, use Rust 1.88 or newer and a [Wesley checkout](https://github.com/flyingrobots/wesley) named `wesley`. From its parent directory, run `cargo new wesley-example` and `cd wesley-example`. Add the lean compiler dependency.

```bash
cargo add --path ../wesley/crates/wesley-core --no-default-features
```

_Listing 1. Use the checked-out compiler without its optional asynchronous resilience support._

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

| Function                                                           | Gives you                                |
| ------------------------------------------------------------------ | ---------------------------------------- |
| `lower_schema_sdl`                                                 | the L1 IR for a schema                   |
| `normalize_schema_sdl`                                             | a canonical SDL rendering                |
| `compute_registry_hash`, `compute_content_hash`                    | SHA-256 hashes of an IR or of text       |
| `list_schema_operations_sdl`                                       | the Query, Mutation, Subscription fields |
| `diff_schema_sdl`                                                  | added, removed, and modified types       |
| `resolve_operation_selections`, `extract_operation_directive_args` | facts about a GraphQL operation          |

_Table 1. Public entry points for working with schema and operation text._

Use `compile_operation_artifact` to compile one selected operation against a schema. It returns an artifact containing the compiled operation, requirements, and registration evidence.

Directives are lowered as data with their source names and arguments. The compiler validates declared directives and GraphQL built-ins. It also accepts undeclared names beginning with `wes_` or `wesley_` for externally defined directives. Other undeclared names produce a lowering error.

## The `resilience` feature

Enabled by default, this feature adds an async `LoweringPort` and `ResilientLoweringPort`, which applies a cooperative timeout through the `ninelives` crate. The timeout observes async cancellation points; it cannot interrupt synchronous parsing already under way.

With `default-features = false` the crate compiles without `tokio`, `tower`, `ninelives`, or `async-trait`.

Wesley is pre-1.0. APIs may change between releases; pin an exact version. Apache-2.0.
