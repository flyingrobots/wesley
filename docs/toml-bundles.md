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

Malformed SDL and profile refusals produce `compiler.invalid`. Missing command arguments produce `command.usage`. Both exit 2. For an invalid starter, `toml-check` reports the filename, parser explanation and available byte range. Schema compilation errors identify the schema file and the failing location when available. Both failures exit 2. A parsed starter that violates the schema exits 1.

The library entry point [`wesley_bin::emit_toml`](../crates/wesley-bin/src/toml_profile.rs) renders the same strings in memory. The [profile parser](architecture.md#semantic-profiles) accepts at most 256 KiB of SDL. The CLI reader and library reject inputs over 1 MiB before parsing. Each output is limited to 4 MiB and uses UTF-8 with LF and a single final newline.

The schema uses Draft 2020-12, sorted properties and required keys, closed tables and local references to shared definitions. The starter includes optional fields and one item per array. It orders values and ordinary arrays by wire name, followed by child tables and then arrays of tables, completing each subtree before its next sibling. Descriptions appear in comments. Each use of a declared scalar or enum includes its description after any field description, including uses in lists. Enum examples use the first wire string in lexical order. All examples are placeholders.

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

## Compare the original text in two decoders

Use TOML 1.0 without a byte order mark. The development suite uses the locked Rust TOML 1.1 parser with a spelling check and Python 3.11–3.14 with `tomllib`. The workspace tests try `python3`, `python3.13`, `python3.14`, `python3.12`, `python3.11` and `python`, in that order. The installed Wesley executable has no Python dependency.

[Python 3.15 introduced TOML 1.1 parsing](https://docs.python.org/3.15/library/tomllib.html). Use an earlier interpreter here to retain an independent TOML 1.0 grammar. A versioned executable can coexist with a different default. If no eligible interpreter imports `tomllib`, the matrix fails before claiming any comparison.

Run this example from the repository root with cached Cargo dependencies and Python 3.13. Use synthetic inputs because a successful result prints all decoded values. For another profile root, pass the two commands the same unmodified `TYPE.toml.schema.json` from `wesley emit toml` and the same original TOML file.

```bash
set -euo pipefail
bundle=xtask/tests/toml_bundle
schema="$bundle/VendorManifest.toml.schema.json"
input="$bundle/VendorManifest.template.toml"
cargo xtask toml-decode "$schema" "$input"
python3.13 -IB xtask/tests/toml_decode/decode.py "$schema" "$input"
cargo test --locked -p xtask --test toml_decode -- --show-output
```

_Listing 3. Both readers accept the reviewed starter. The final command prints a matrix row for each reader and original input, plus the result of regenerating the probe schema._

Match each [observation](../schemas/xtask-toml-decode-v1.schema.json) to the raw bytes using `schemaSha256` and `inputSha256`. Compare `result` across readers. Object order has no significance. Keep array order, string contents, integer values and booleans distinct. A structural or semantic error includes an escaped JSON Pointer in `path` and the observed token `kind`. The optional `span` is a zero-based, half-open UTF-8 byte range. A parser can point to an insertion position using equal endpoints. Python exposes positions only for syntax errors. Error locations can differ between parsers.

| Exit | Phase      | Interpretation                                                                                    |
| ---- | ---------- | ------------------------------------------------------------------------------------------------- |
| 0    | accepted   | `value` contains the normalized tree.                                                             |
| 1    | syntax     | The parser or profile spelling check refused the text.                                            |
| 1    | structural | Check the token kind, integer range, enum, required or unexpected key, or array-of-tables syntax. |
| 1    | semantic   | Check the calendar, lowercase digest or path components.                                          |

_Table 1. Compare phases for single-fault documents. Treat unsupported schemas, missing reports and operational failures as incomplete comparisons._

Only use reviewed Wesley v1 schemas up to 4 MiB and original TOML up to 256 KiB. This experiment implements the emitted subset with local references, closed objects and exact scalar constraints. It assumes the schema is authentic. Check the generated schema digest separately. Use `[[name]]` for nonempty arrays of objects and `[]` for an empty list. Both readers reject native dates and times, floats and integers outside signed 32-bit range. The string constraints emitted for `IsoDate`, `Sha256` and `RelativePosixPath` select their semantic rules regardless of field name. Even when a schema pattern could reject the same text, the readers classify an invalid custom scalar string as semantic. Filesystem containment belongs to the consumer.

The [test suite](../xtask/tests/toml_decode.rs) compares the [probe schema](../xtask/tests/toml_decode/Probe.toml.schema.json) with fresh compiler output from its [SDL](../xtask/tests/toml_decode/probe.graphql). In the [corpus](../xtask/tests/toml_decode/cases.json), accepted rows pair text with a typed tree. Syntax rows contain only text. Structural rows give text, pointer, kind and reason. Semantic rows omit the invariant string kind. The matrix preserves both outcomes alongside each expected comparison category. Two matching readers can share a misunderstanding, so review the specified expectations before changing them.

The runner checks all six group names before dispatch. An unknown or missing group stops the comparison. Alongside the 71 stored texts, the suite generates 12 decimal controls. They include one digit, 4,300 digits and 4,301 digits. The matrix prints all 166 observations, including the exact generated inputs.

CPython limits conversions of long decimal strings to integers. If this interrupts parsing, the Python reader makes one bounded retry for refusal only. In an integer value position, it substitutes an out-of-range integer for each decimal over the limit, keeping the sign and padding to the original width. The retry preserves offsets and checks the whole document for syntax errors and duplicate keys. It cannot produce an accepted value. The original bytes supply both digests.

A report with `integerLimitRetry: true` records that CPython hit this limit on the original text. In this case `parserPhase` records the retry outcome. Without this field, it records the parser outcome on the original text. Operational errors without a report remain outside the comparison.

The `extensions` rows capture grammar differences. The Rust parser accepts a leading byte order mark, `\x` and `\e` escapes in basic strings, and multiline or trailing-comma inline tables. The spelling check then refuses them as syntax. Python rejects them during parsing. Literal strings, escaped backslashes and comments retain their meanings.

The two `native` rows pair text with the Rust pointer. For `label=12:34` and `when=0000-01-01`, Rust parses a datetime token and rejects its type. Python fails in the parser. Both must refuse these texts. Only these rows have the common category `native-time-refused`. A changed raw phase still fails the test. This finite comparison establishes no general equivalence between TOML versions.

The workspace runs the comparison in CI. The editor and `toml-check` continue to provide structural checks only. Neither decoder changes release decisions.

## Track both products

On Unix, [generation verification](generation-verification.md) accepts a dedicated [version 2 vector](../schemas/xtask-generation-vector-v2.schema.json) for the `toml` target. The [recipe](../xtask/tests/toml_bundle/recipe.json) names the SDL entry document in `root` and the exact type in `typeRoot`. Use an ASCII GraphQL identifier up to 238 bytes for the type. Set `out` to `TYPE.toml.schema.json` and `templateOut` to `TYPE.template.toml`, replacing `TYPE` with the selected name. Omit `codecImport` and `metadataOut`. The verifier compares metadata privately and records both product digests, the `wesley.toml/v1` profile and the build and source identities. Version 1 remains the only format for ownership and staged publication.

This runnable example requires Bash, Git, `shasum`, `jq` and cached Cargo dependencies. Start from a clean checkout. The example measures the local build. For an independent check, supply separately trusted build pins and sources.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
scratch=$(mktemp -d)
scratch=$(cd "$scratch" && pwd -P)
example=xtask/tests/toml_bundle
checkout="$scratch/checkout"
mkdir -p "$checkout/source" "$scratch/trusted" "$scratch/replay"
cp "$example/vendor.graphql" "$checkout/source/"
cp "$example/vendor.graphql" "$scratch/trusted/"
compiler=$(cargo xtask built-cli)
pin=$(shasum -a 256 "$compiler" | cut -d ' ' -f 1)
revision=$(git rev-parse HEAD)
"$compiler" emit toml --schema "$example/vendor.graphql" --root VendorManifest \
  --out "$checkout/generated" --human > "$scratch/metadata.json"
version=$(jq -er .generatorVersion "$scratch/metadata.json")
cargo xtask generation-inputs "$scratch/trusted" "$example/recipe.json" \
  "$compiler" "$pin" "$revision" Cargo.lock "$scratch/replay" > "$checkout/vector.json"
cargo xtask generation-verify reproduce "$checkout" "$scratch/trusted" \
  "$example/recipe.json" "$pin" "$version" "$revision" Cargo.lock "$compiler" "$scratch/replay"
```

_Listing 4. A clean report has two identical entries in `runs`, each containing the vector digest and both file digests._

Compare the files with the [reviewed schema](../xtask/tests/toml_bundle/VendorManifest.toml.schema.json) and [reviewed starter](../xtask/tests/toml_bundle/VendorManifest.template.toml) before changing either golden. The Unix workspace test also replaces each file together with its digest and requires reproduction to report drift.
