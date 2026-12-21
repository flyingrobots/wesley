---
title: TOML contract bundles
summary: Emit a closed JSON Schema and a commented TOML starter, then check the saved file against that exact schema.
type: reference
created: 2026-12-21T03:27:00-08:00
---

# TOML contract bundles

Run `wesley emit toml --schema PATH --root TYPE --out NEW_DIRECTORY` to write two experimental [TOML profile](architecture.md#toml-contract-lowering) products. Select an exact object or input object name. The output directory must be new and its parent must exist. Use `-` for standard input.

## Emit and check a starter

This runnable example uses the [vendor fixture](../xtask/tests/toml_bundle/vendor.graphql) from the repository root with cached Cargo dependencies. The schema and starter arguments to `toml-check` form the explicit association.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
scratch=$(mktemp -d)
cargo wesley emit toml --schema xtask/tests/toml_bundle/vendor.graphql \
  --root VendorManifest --out "$scratch/generated"
cargo xtask toml-check "$scratch/generated/VendorManifest.toml.schema.json" \
  "$scratch/generated/VendorManifest.template.toml"
```

_Listing 1. Both commands exit 0 for the unmodified starter. The checker reports a schema path and instance path on structural failure._

The default machine result `wesley.emit_toml.result` carries the generator, version, execution mode and registry hash. With `--human`, the command prints the metadata object as formatted JSON. The registry hash covers the lowered shape. Output names are `TYPE.toml.schema.json` and `TYPE.template.toml`. A failure after directory creation can leave a partial set. Keep the directory private, discard incomplete results and retry in a fresh directory. This command makes no publication or recovery guarantee.

The library entry point [`wesley_bin::emit_toml`](../crates/wesley-bin/src/toml_profile.rs) renders the same strings in memory. Input is limited to 1 MiB, each output to 4 MiB. Both use UTF-8 with LF and a single final newline. The schema uses Draft 2020-12, sorted properties and required keys, closed tables and local references to shared definitions. The starter includes optional fields and one item per array. It orders values and ordinary arrays by wire name, followed by child tables and then arrays of tables, completing each subtree before its next sibling. Descriptions appear in comments. Enum examples use the first wire string in lexical order. All examples are placeholders.

## Check in Neovim

For a saved `NAME.template.toml` in a trusted directory, the [buffer command](../xtask/tests/toml_bundle/associate.lua) selects the sibling `NAME.toml.schema.json`. Set `WESLEY_XTASK` to the absolute path of the trusted built xtask executable. Open the starter in Neovim from the repository root and run these commands.

```vim
:luafile xtask/tests/toml_bundle/associate.lua
:CheckWesleyToml
:lua print(vim.inspect(vim.diagnostic.get(0)))
```

_Listing 2. The command uses the same explicit schema association as the [CI integration test](../xtask/tests/toml_bundle.rs). Diagnostics attach to the first line of the file._

With Neovim 0.12.6 the unmodified starter produced no diagnostics. Adding `extra = 42` directly below `[[packages]]`, saving and checking produced a diagnostic at `/packages/0` for `additionalProperties`. A clean session without the association produced no such diagnostic. This is a saved-file command. It requires no language server.

## Limits of structural validation

Use reviewed local schemas. The checker parses TOML into a JSON value and applies the Rust `jsonschema` validator. Duplicate keys are TOML syntax errors. A consumer must independently check original token kinds, reject native date/time values and integral floats used as integers, and check Gregorian days and years 0001 through 9999. Validate relative paths component by component, including control characters, and check filesystem containment separately. Structural success grants no approval or release authority. [RFC 0004](rfc/0004-toml-contracts.md) separates decoder parity and vendor policy from emission.
