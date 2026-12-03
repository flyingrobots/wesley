# Wesley

Wesley compiles GraphQL schema definition language (SDL) into a versioned intermediate representation (IR). Use the IR to inspect the types a schema exposes, compare revisions, or feed a code generator. Wesley is written in Rust. Its pre-1.0 CLI and library interfaces can change between releases.

## Compile your first schema

From a checkout of this repository with Cargo installed, install the CLI with `cargo install --locked --path crates/wesley-cli`. The executable is named `wesley`. Save this small schema as `shop.graphql`.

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
  "version": "1.0.0",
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

## Generate code or build a target

The CLI in this checkout still includes the Rust and TypeScript emitters. For their command syntax, see the [CLI reference](docs/cli.md). The external language targets have their own repositories, [wesley-rust](https://github.com/flyingrobots/wesley-rust) and [wesley-typescript](https://github.com/flyingrobots/wesley-typescript). Their status sections identify which crates are available today and which parts of each emitter are still moving.

For machine consumers, the default output is a versioned JSON Lines run. The examples above select human output so the IR can be read directly. [Extract the IR from a successful run](crates/wesley-cli/README.md#raw-ir-for-external-targets) before handing it to an external generator.

For another target, start with the [compiler contract](docs/topics/compiler/README.md). The [worked generator](https://github.com/flyingrobots/wesley-brainfuck) demonstrates how an external program binds its inputs and output to a provenance manifest.

## Work on Wesley

The [documentation index](docs/README.md) routes to contributor setup, architecture, testing, release procedures and library references. Changes are recorded in the [changelog](CHANGELOG.md). Wesley is licensed under [Apache-2.0](LICENSE) with accompanying [notices](NOTICE).
