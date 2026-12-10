# Hello Wesley target

Use this example to inspect the files an external target exchanges with Wesley. From the repository root, run `wesley --human target verify test/fixtures/external-targets/hello-wesley-target/target-descriptor.json` to validate the [descriptor](target-descriptor.json). This command reads the metadata without running the program named in it.

The descriptor's `capabilities.requiresNetwork` and `capabilities.requiresAmbientFilesystem` flags are optional and default to `false`, in both the [descriptor schema](../../../../schemas/wesley-target-descriptor-v1.schema.json) and `target verify`. Wesley grants neither capability: the schema rejects either flag set to `true`, and `target verify` reports `target.capability.network_denied` or `target.capability.ambient_filesystem_denied` and exits with status 2.

The [request](request.json) contains the intermediate representation of the [source schema](schema.graphql) and its root operations. To prepare that representation from another schema, follow the [raw IR extraction instructions](../../../../crates/wesley-bin/README.md#raw-ir-for-external-targets).

The [response](response.json) includes a diagnostic and an artifact manifest. Compare them with the [standalone diagnostic](diagnostic.json) and [manifest](artifact-manifest.json). The manifest identifies the [output file](artifacts/generated/hello/model.txt) by its relative path and SHA-256 digest. The [fixture conformance tests](../../../../crates/wesley-core/tests/generated_json_artifacts.rs) check the recorded example.
