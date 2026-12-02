# wesley-ir

Serializable types for Wesley's GraphQL intermediate representation. Targets
can depend on this crate without installing the compiler. The IR's wire version
is independent of the Cargo package version.

Deserialize the IR as `WesleyIR`, then call `ensure_supported_version` before
using the document. The [JSON Schema] is the wire contract for other languages.

[JSON Schema]: https://github.com/flyingrobots/wesley/blob/main/schemas/ir.schema.json
