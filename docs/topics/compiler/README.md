# Read the compiler's intermediate representation

Use the [first schema](../../../README.md#compile-your-first-schema) to produce an L1 IR document. L1 is Wesley's first lowered representation of a schema. Its version is recorded in the document independently of the CLI release.

The default CLI output wraps the IR document in a versioned JSON Lines run. [Extract the raw IR](../../../crates/wesley-bin/README.md#raw-ir-for-external-targets) before passing it to a target.

For a consumer written in any language, the [IR JSON Schema](../../../schemas/ir.schema.json) defines the shape of that document. Rust consumers can deserialize it using the [wesley-ir crate](../../../crates/wesley-ir/README.md) and call `ensure_supported_version` before using it. Consumers reading input from earlier versions should consult the schema before assuming an optional field is present.

The compiler emits wire version `1.2.0`. Its required `operationRoots` object names the root type of each operation kind; a kind without a root is absent. When an enum member carries directives, look up the applications in the document’s top-level map at `enumValueDirectives[enumName][memberName]`. An unannotated member has no entry. Read the array in order to preserve repeated applications. Documents of versions `1.0.0` and `1.1.0` carry no `operationRoots`.

The operation listing is a separate product of reading the SDL. A generator that needs the argument and return types of root operations can obtain them through the operation analysis API in [wesley-core](../../../crates/wesley-core/README.md). The [architecture guide](../../architecture.md) traces both paths through the compiler.

The [contract ledger](test-plan.md) names the tests that verify the wire format and operation listing. The [tutorial](../../getting-started.md) shows both outputs for the same input.
