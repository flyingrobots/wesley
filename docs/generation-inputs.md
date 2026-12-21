---
title: Native generation input vectors
summary: Reproduce a native emission in private scratch and compare its inputs and outputs with a prior vector and a dedicated output directory.
type: reference
created: 2026-12-20T18:00:00-08:00
updated: 2026-12-21T03:32:00-08:00
---

# Native generation input vectors

Use `cargo xtask generation-inputs` to compare two native generation runs, including changes that leave the emitted bytes equal. This contributor experiment implements the input comparison in [WG01](rfc/0002-generation-integrity.md#1-wg01-generation-inputs). It prints one vector to standard output. It grants no ownership, writes no manifest and changes no installed command.

## Reproduce a vector

Run the example below from the repository root with cached Cargo dependencies, Git and `shasum`. The example measures a local build and records the current commit as its declared revision. For an independent comparison, supply a previously reviewed executable, digest, revision and lockfile for both runs. Use an immutable build and source tree and keep the scratch directory private and outside the source root.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
scratch=$(mktemp -d)
compiler=$(cargo xtask built-cli)
pin=$(shasum -a 256 "$compiler" | cut -d ' ' -f 1)
revision=$(git rev-parse HEAD)
cat > "$scratch/recipe.json" <<'JSON'
{
  "root": "le-binary-codec.graphql",
  "documents": [{"path": "le-binary-codec.graphql", "imports": []}],
  "target": "le-binary-rust",
  "out": "parcel.rs",
  "metadataOut": "parcel.json"
}
JSON
cargo xtask generation-inputs test/fixtures/typescript-emitter "$scratch/recipe.json" \
  "$compiler" "$pin" "$revision" Cargo.lock "$scratch"
```

_Listing 1. The example retains the recipe in a fresh directory. Wesley writes its temporary outputs and receipts in a private child that the command removes before printing the vector._

Repeat from a relocated copy of the same fixture using the same build inputs. The vectors should match byte for byte. Add `"codecImport": "crate::wire"` to the recipe. The Rust product and resolved option change while the metadata digest stays fixed. Changing only `metadataOut` changes the recorded destination even when both file digests stay fixed.

## Arguments and recipe

The seven positional arguments are the source root, recipe file, native Wesley executable, expected executable SHA-256, declared 40-digit Git revision, build lockfile and scratch directory. Use lowercase hex. The probe hashes the executable before and after use and records the SHA-256 of the supplied lockfile. Neither operation authenticates the supplied revision or establishes which dependency sources were built. The caller must prevent concurrent replacement. The probe runs trusted local tools, with an empty child environment.

Use a UTF-8 JSON object up to 65,536 bytes. Omit optional keys to select their defaults. Unknown fields, duplicate keys and explicit nulls fail. The table defines the version 1 recipe. For the separate `toml` target, use the [version 2 recipe](toml-bundles.md#track-both-products).

| Field         | Meaning                                                                                                                                                                             |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `root`        | Logical name of the entry document under the supplied source root.                                                                                                                  |
| `documents`   | At most 64 objects with `path` and an ordered `imports` array of root-relative names. Declare exactly the reachable graph.                                                          |
| `target`      | `rust`, `typescript`, `le-binary-rust` or `le-binary-typescript`.                                                                                                                   |
| `out`         | Logical destination of the product.                                                                                                                                                 |
| `metadataOut` | Optional logical metadata destination. The probe always measures native metadata in scratch. Only requested outputs enter the inventory.                                            |
| `codecImport` | Optional only on codec targets. Defaults to `crate::codec` for Rust and `../../codec.js` for TypeScript. Wesley prints this reference into the codec. It does not open that module. |

_Table 1. The recipe cannot name an executable, add environment variables or select physical output locations._

Use relative slash paths of at most 1,024 UTF-8 bytes without empty components, dot segments, colons, backslashes, controls or trailing dots or spaces in a component. After lowercasing, document paths must be unique and no document may be a directory for another. The same rule applies to the two destinations. Use nonempty portable import strings up to 1,024 bytes without controls, quotes, backticks, backslashes, a leading slash or dash, or `:/`.

The declared graph supplies composition order. SDL comments do not declare imports. Resolve dependencies depth first in import order and include each document once before its importer. A missing document, cycle, duplicate edge, link in a document path, undeclared edge or unreachable declaration stops the run. Read at most 1 MiB of UTF-8 SDL in total without a byte order mark. Normalize CRLF and CR to LF and join documents with one additional LF. Check the logical read set against the graph. Require both native receipts to report the merged document as the sole input with its exact digest. Receipts describe instrumented reads and cannot detect arbitrary operating system access.

## Compare vectors

A successful run exits 0 and prints a UTF-8 JSON object with one final LF, compact separators and recursively sorted keys in unsigned UTF-8 order. Keep Unicode literal and escape quotes, backslashes and ASCII control characters with JSON short escapes where available and lowercase Unicode escapes otherwise. Compare the whole vector, including these four members.

| Member          | Identity                                                                                                                                                                                                                                                                                                                                             |
| --------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `vectorVersion` | Integer 1 identifies the four original targets. The [ownership experiment](#compare-ownership) accepts this format as its prior inventory. Publication remains proposed.                                                                                                                                                                             |
| `sdlDigest`     | SHA-256 of the sorted array of logical path and LF-normalized text pairs in the same encoding, including its final LF. Keep comments and all other whitespace.                                                                                                                                                                                       |
| `inputs`        | Root, exact document hashes, ordered imports, merged SDL digest, build and emitter identities, native mode, target, options, profile, L1 version and exact human JSON digest, and registry hash. The executable digest covers compiled-in scalar mappings and templates as a unit. There are no transformations or CLI Canon inputs in this profile. |
| `files`         | Each requested path maps to its target and SHA-256 of the final native bytes. All SHA-256 values in the vector use 64 lowercase hexadecimal digits.                                                                                                                                                                                                  |

_Table 2. Input drift remains visible when native metadata and generated bytes happen to agree._

The lockfile limit is 8 MiB. The product, L1 and each receipt have a 32 MiB read limit and native metadata has a 64 KiB limit. These bounds apply to what the probe reads. They impose no resource quota on the trusted compiler. Discard stdout on any nonzero exit. Recipe and input refusals use exit 2. Execution and I/O failures can return 1. Run `cargo test --locked --offline -p xtask --test generation_inputs` for the [native differential and rejection controls](../xtask/tests/generation_inputs.rs).

## Compare ownership

On Unix, use `cargo xtask generation-ownership` to review [WG02](rfc/0002-generation-integrity.md#2-wg02-ownership) before deciding how to handle local edits. It regenerates in scratch and compares the union of a prior vector, all files in a dedicated output directory and the requested outputs. It has no write mode. This contributor experiment leaves the installed CLI, production manifest and release checks unchanged.

Run this example in the same shell after [reproducing a vector](#reproduce-a-vector). It uses the same seven arguments with a separate staging directory, then adds an empty output directory. A physical path avoids following a temporary-directory link.

```bash
set -euo pipefail
example=$(mktemp -d)
example=$(cd "$example" && pwd -P)
mkdir "$example/output" "$example/stage"
cargo xtask generation-ownership test/fixtures/typescript-emitter "$scratch/recipe.json" \
  "$compiler" "$pin" "$revision" Cargo.lock "$example/stage" "$example/output"
```

_Listing 2. With no prior vector, this exits 0 and reports `create` for `parcel.json` and `parcel.rs`. Both directories remain empty._

For an existing generation, append two positional arguments after the output directory, the prior [WG01 vector](../schemas/xtask-generation-vector-v1.schema.json) file and its independently recorded lowercase SHA-256. Pin the complete canonical bytes, including the LF. The reader checks the digest, encoding, 256 KiB limit, input graph, compiler identities, resolved options, targets and exact output inventory. A digest calculated from an unreviewed candidate gives no assurance about ownership. Omit both arguments on first use. Every existing file then starts unowned.

The reader checks document paths before inspecting the output directory. A prior vector that declares both `input.graphql` and `input.graphql/child` fails with `document path collision` and exit status 2, even if the output bytes match. Siblings such as `input.graphql` and `input.graphql-extra` are valid.

### Read the comparison

The [JSON report](../schemas/xtask-generation-ownership-v1.schema.json) records `priorSha256` and `proposedSha256` over the complete vectors. An absent prior has a null digest and an empty `inputChanges` list. Otherwise `inputChanges` names the changed top-level input groups, including `sdlDigest` when applicable. Drift can accompany matching files. Each row in `paths` contains the logical path, `recorded` and `regenerated` records, `diskSha256` and a reason. Null means absent. Rows sort by path. A changed target on the same path appears in `targetChanges` and blocks the plan independently of byte equality.

| Reason                                    | Review action                                                                                                                      |
| ----------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| `preserve`, `replace`, `create`, `retire` | Keep identical content, replace unchanged stale bytes, create a new file or retire a record whose file is already gone.            |
| `local-edit`, `conflict`, `review`        | Resolve local edits, three different digests or a stale record even though disk matches regeneration.                              |
| `adopt`, `unowned`, `restore`             | Review matching unowned bytes before adoption, protect different unowned bytes or authorize restoration of a missing tracked file. |
| `prune`, `edited-retired`, `unexpected`   | Review obsolete files before deletion, protect edits to retired files or investigate unexpected files anywhere in the tree.        |

_Table 3. Only the first row allows an unblocked comparison. No disposition authorizes a write._

Exit 0 means `blocked` is false. Exit 1 with a complete report means review is required. Usage errors and invalid observations exit 2. Execution or I/O failure can also exit 1. Discard any incomplete output. Keep the inputs, compiler and tree immutable throughout the comparison. Two descriptor-based scans compare file bytes and filesystem identities around regeneration. A difference stops the report. The scans provide no lock or atomic snapshot.

### Prepare the output directory

Supply an existing dedicated directory separate from source, scratch, recipe, executable, lockfile and prior vector. Use an absolute or relative path without links or parent traversal. The probe opens each descendant relative to its parent without following links. It refuses special files, hard links, device crossings below the root, case collisions and file-directory conflicts. Other platforms refuse the probe because this implementation requires Unix descriptor-relative operations.

Within that directory use the logical path rules above, limited to 64 levels and ASCII letters, digits, dot, underscore and hyphen in each component. Reserve `.git`, `.wesley`, `.parley` and `.parley-vous` at every level. The probe accepts up to 4,096 descendant entries, 32 MiB per file and 128 MiB in total. Directories participate in containment and collision checks. Only regular files enter the digest comparison. Run `cargo test --locked --offline -p xtask --test generation_ownership` on Unix for the [comparison fixtures](../xtask/tests/generation_ownership.rs).
