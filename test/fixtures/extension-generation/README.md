# Extension Generation Fixture

This domain-empty fixture proves the public `wesley-core` semantic-generation contract without embedding a target implementation.

- [schema.graphql](schema.graphql) is lowered into canonical Shape IR and the root-operation catalog.
- [catalog.graphql](catalog.graphql) is a larger domain-empty schema, with several operations, inputs, enums, and scalars, that the contract tests use to exercise canonical ordering and every digest input class.
- [semantic-source.json](semantic-source.json) stands in for an external owner's explicit declaration artifact.
- [generated-profile.json](generated-profile.json) stands in for one externally owned generated output.
- [input.json](input.json), [provenance.json](provenance.json), and [review.json](review.json) are checked canonical projections produced by the public Rust API.

The [extension-generation test](../../../crates/wesley-core/tests/extension_generation.rs) recomputes every digest, compares the checked projections with canonical bytes, and validates them against the published schemas. The profile shape has no meaning inside Wesley; a real extension owns its output schema and semantic verifier.
