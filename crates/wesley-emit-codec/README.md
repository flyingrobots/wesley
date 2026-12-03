# wesley-emit-codec

Use this crate to plan the wire layout for Wesley’s little-endian binary codecs. The plan describes scalar values, named types, optional values, lists, and operation variables. A backend uses it to render source in its own language.

To run the example against this source revision, use Rust 1.88 or newer and a [Wesley checkout](https://github.com/flyingrobots/wesley) named `wesley`. From its parent directory, run `cargo new wesley-example` and `cd wesley-example`. Add the compiler and planner, then save Listing 2 as `src/main.rs`.

```bash
cargo add --path ../wesley/crates/wesley-core --no-default-features
cargo add --path ../wesley/crates/wesley-emit-codec
```

_Listing 1. Use the local compiler to provide the IR and root operations expected by the planner._

The example plans one data type and one root operation. Run it with `cargo run`.

```rust
fn main() -> Result<(), wesley_core::WesleyError> {
    let sdl = "type Product { id: ID! } type Query { product(id: ID!): Product }";
    let ir = wesley_core::lower_schema_sdl(sdl)?;
    let operations = wesley_core::list_schema_operations_sdl(sdl)?;
    let plan = wesley_emit_codec::plan(&ir, &operations);
    assert_eq!(plan.len(), 2);
    Ok(())
}
```

_Listing 2. The Product fields and the product query’s arguments get separate codec definitions._

The returned `Vec<CodecDef>` retains GraphQL source names and field order. Both the built-in Rust and TypeScript binary emitters consume it, then apply their own naming and rendering rules. The shared plan fixes the layout decisions they receive. The repository’s [testing standard](https://github.com/flyingrobots/wesley/blob/main/docs/testing-standard.md) records cross-language round-trip coverage as open.

Wesley is pre-1.0. Pin an exact version for release dependencies. Apache-2.0.
