# wesley-ir

Use `wesley-ir` to read the JSON intermediate representation (IR) produced by the Wesley compiler. It supplies the serializable schema types and the wire-version check. External targets can depend on this crate alone.

To run the example against this source revision, use Rust 1.85 or newer and a [Wesley checkout](https://github.com/flyingrobots/wesley) named `wesley`. From its parent directory, run `cargo new wesley-example` and `cd wesley-example`. Add the reader and JSON parser, then put Listing 2 in `src/main.rs`.

```bash
cargo add --path ../wesley/crates/wesley-ir
cargo add serde_json@1
```

_Listing 1. These dependencies let a Rust target read an IR document without installing the compiler._

`WesleyIR` deserializes the document. Call `ensure_supported_version` before interpreting its fields.

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let schema: wesley_ir::WesleyIR =
        serde_json::from_str(r#"{"version":"1.0.0","types":[]}"#)?;
    schema.ensure_supported_version().map_err(|error| error.to_string())?;
    assert!(schema.types.is_empty());
    Ok(())
}
```

_Listing 2. Read an empty schema and check its version before using its list of types._

Run `cargo run`. The reader accepts wire versions `1.0.0`, `1.1.0` and `1.2.0`. Version `1.1.0` records directive applications on enum members in `enumValueDirectives`. Version `1.2.0` requires `operationRoots`, the root type of each operation kind; the reader refuses a `1.2.0` document without it and an older document with it, and reads an older document with no roots. Cargo package versions follow a separate release sequence. The [JSON Schema](https://github.com/flyingrobots/wesley/blob/main/schemas/ir.schema.json) describes the wire contract for targets in other languages.

## Read profiled semantics

A compiler application can wrap its existing shape IR and one consumer-owned model in `SemanticIrV1<M>`. The envelope checks its own wire version and the embedded shape version as it decodes. A Rust target deserializes it with the semantic model type it implements, then calls `model_for` with the corresponding versioned profile identity. [Semantic IR JSON Schema](https://github.com/flyingrobots/wesley/blob/main/schemas/wesley-semantic-ir-v1.schema.json)
