# Moriarty — observed trials

The supplied six-case replay runs the built CLI with actual schema and operation files. An unresolved return type and its list-wrapped form both name the schema. An unknown field, missing fragment and invalid subselection on an ID scalar name the operation. A valid input pair yields Query.id.

The recorded first regression run failed because the resolver returned Operation for the undefined return type. All three operation-origin controls passed there. In a separate fixture stress check, the integration suite passed with commit signing required and a nonworking signer configured in the surrounding environment. The command exercised the comparison code as well as fixture setup.

The archive includes the six-case script and transcript. These observations cover the recorded macOS trial. They do not establish all GraphQL type-validity rules or Windows runtime behavior.
