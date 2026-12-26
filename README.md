# Wesley

Wesley compiles GraphQL schema definition language (SDL) into a versioned intermediate representation (IR). Use the IR to inspect the types a schema exposes, compare revisions, or feed a code generator. Wesley is written in Rust. Its pre-1.0 CLI and library interfaces can change between releases.

## Compile your first schema

From a checkout of this repository with Cargo installed, install the CLI with `cargo install --locked --path crates/wesley-bin`. The executable is named `wesley`. Save this small schema as `shop.graphql`.

<!-- file: shop.graphql -->

```graphql
type Product {
  id: ID!
}

type Query {
  product: Product
}
```

_Listing 1. A shop exposes a product with a required identifier through a nullable query field._

Wesley writes a stream of JSON Lines by default, with separate records for the start of the run, its result, and its end. To inspect just the IR, use `--json` to select its JSON representation and `--human` to print it without the surrounding records.

```bash
wesley schema lower --schema shop.graphql --json --human
```

_Listing 2. The compiler reads the schema from the named file and writes its representation to standard output._

The following excerpt shows how the compiler represents the exclamation mark on `ID!`.

<!-- stdout: json-subset -->

```json
{
  "version": "1.2.0",
  "types": [
    {
      "name": "Product",
      "kind": "OBJECT",
      "fields": [{ "name": "id", "type": { "base": "ID", "nullable": false } }]
    }
  ]
}
```

_Listing 3. The IR records the field's base type and nullability separately._

The [getting-started tutorial](docs/getting-started.md) takes a larger schema through hashing, operation discovery, code generation and a breaking-change check.

## Released crates

> [!IMPORTANT]
> The `wesley-bin` crate is the Wesley compiler and installs the `wesley` executable. Releases up to `0.4.0-alpha.2` published it as `wesley-cli`. With its first crates.io release, [Wesley CLI](https://github.com/flyingrobots/wesley-cli) will take over the `wesley-cli` name. That is a separate Wesley extension that compiles command-line parsers: TypeScript today, with other languages planned.

The [0.4.0 release](https://github.com/flyingrobots/wesley/releases/tag/v0.4.0) publishes all seven crates below on crates.io (the CLI crate was published as `wesley-cli` through `0.4.0-alpha.2` and is now published as `wesley-bin`). To install the released CLI, run `cargo install --locked wesley-bin --version 0.4.0`. If you already have an older `wesley-cli` install, run `cargo uninstall wesley-cli` first (or pass `--force` to `cargo install`) so Cargo can replace the existing `wesley` binary.

| Crate                                                                             | What it provides                                                         |
| --------------------------------------------------------------------------------- | ------------------------------------------------------------------------ |
| [`wesley-ir`](https://crates.io/crates/wesley-ir/0.4.0)                           | Versioned IR types and a check for supported wire versions.              |
| [`wesley-cli-canon`](https://crates.io/crates/wesley-cli-canon/0.4.0)             | Canonical wire model, strict JSON decoder, and RFC 8785 JCS fingerprint. |
| [`wesley-core`](https://crates.io/crates/wesley-core/0.4.0)                       | GraphQL lowering, schema comparison and extension-generation APIs.       |
| [`wesley-emit-codec`](https://crates.io/crates/wesley-emit-codec/0.4.0)           | Shared planning for little-endian binary codecs.                         |
| [`wesley-emit-rust`](https://crates.io/crates/wesley-emit-rust/0.4.0)             | Rust models, operation bindings and binary codec generation.             |
| [`wesley-emit-typescript`](https://crates.io/crates/wesley-emit-typescript/0.4.0) | TypeScript declarations, operation bindings and binary codec generation. |
| [`wesley-bin`](https://crates.io/crates/wesley-bin/0.4.0)                         | The `wesley` executable for compiling schemas and generating code.       |

_Table 1. Choose the CLI for shell workflows, the IR crate for reading the compiler's output, or a library for a specific compiler or emitter capability._

The [CLI reference](docs/cli.md) shows how to run the built-in Rust and TypeScript emitters. The [external Rust target](https://github.com/flyingrobots/wesley-rust) and [external TypeScript target](https://github.com/flyingrobots/wesley-typescript) have their own release status.

## Related: Wesley-UI (WUI)

[Wesley-UI](https://github.com/flyingrobots/wesley-ui) is the proposed portable UI compile edge on top of Wesley: GraphQL/UI SDL is compiled into versioned Scene IR so Bijou, Geordi, Compound, and Lumen can Bloom the same semantic scenes under explicit settings. Design drafts (RFC, ADRs, glossary) live in that repository; Wesley itself remains the semantic contract compiler and does not paint UI.

## Extend Wesley

An external generator reads Wesley IR and decides what to produce. A Rust generator can deserialize the document with `wesley-ir` and check its wire version before using its types. If you invoke the CLI programmatically, [extract the IR from a successful JSON Lines run](crates/wesley-bin/README.md#raw-ir-for-external-targets). The [compiler contract](docs/topics/compiler/README.md) describes the IR a generator receives.

The [wesley-brainfuck example](https://github.com/flyingrobots/wesley-brainfuck) uses the public `wesley-core` API to lower a bundled GraphQL schema, generate a Brainfuck program from the IR and run it. It also checks a provenance manifest that records the generation input and output. The example locks its own Wesley Git dependency.

```sh
git clone https://github.com/flyingrobots/wesley-brainfuck.git
cd wesley-brainfuck
cargo run --locked --quiet
```

_Listing 4. Run the standalone generator with its bundled schema and locked dependencies._

Look for `OPERATIONS=QUERY.PONDER` in the program's output and `verified materials: 1 source / 1 output` in its verification report. The example's [source](https://github.com/flyingrobots/wesley-brainfuck/blob/9b664f82e9468807606a98d79bd834d7707be793/src/main.rs) shows where to plug in a different generator.

## Work on Wesley

The [documentation index](docs/README.md) routes to contributor setup, architecture, testing, release procedures and library references. Changes are recorded in the [changelog](CHANGELOG.md). Wesley is licensed under [Apache-2.0](LICENSE) with accompanying [notices](NOTICE).
