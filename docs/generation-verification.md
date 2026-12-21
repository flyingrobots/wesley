---
title: Native generation verification
summary: Check a native fixture offline or regenerate it twice to detect coordinated changes to an output and its recorded digest.
type: reference
created: 2026-12-21T02:25:00-08:00
updated: 2026-12-21T03:32:00-08:00
---

# Native generation verification

Use `cargo xtask generation-verify` on Unix to check a bounded native generation fixture without writing to the inspected checkout. A file and its recorded digest can agree even after a coordinated edit. Choose `reproduce` to test whether the pinned compiler actually emits those bytes. This contributor experiment implements [WG05](rfc/0002-generation-integrity.md#5-wg05-verification) for the [native input vector](generation-inputs.md). It grants no ownership and changes no installed command or release check.

## Inputs

Run the verifier outside the subject. Give it a separate trusted source root, recipe, compiler pins and dependency lockfile. Both modes take the same first seven arguments after the mode name.

```text
cargo xtask generation-verify consistency CHECKOUT SOURCE RECIPE SHA256 VERSION REVISION LOCKFILE
cargo xtask generation-verify reproduce CHECKOUT SOURCE RECIPE SHA256 VERSION REVISION LOCKFILE WESLEY SCRATCH
```

_Listing 1. Only the second mode needs a compiler and an existing private scratch directory._

Use this layout for `CHECKOUT`. Keep the source and generated subtrees dedicated to this recipe.

| Entry         | Required content                                                                                                                                         |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `source/`     | Exact bytes of every reachable document under its logical name.                                                                                          |
| `generated/`  | Every requested output, including metadata when requested. Only their parent directories may accompany them.                                             |
| `vector.json` | Canonical [v1](../schemas/xtask-generation-vector-v1.schema.json) or [TOML v2](toml-bundles.md#track-both-products) vector, up to 256 KiB with final LF. |
| Other entries | Included in snapshots, even if ignored, untracked or empty. They supply no trusted inputs.                                                               |

_Table 1. Dedicated roots make an extra file or empty directory observable as drift._

Use the [native recipe and limits](generation-inputs.md#arguments-and-recipe) with the [ownership restrictions on output names](generation-inputs.md#prepare-the-output-directory). Supply the approved compiler SHA-256 in 64 lowercase hex digits, its exact semantic version, its build revision in 40 lowercase hex digits and its lockfile of up to 8 MiB. Use an independently reviewed, immutable build and inputs. Authenticate the build and its dependency sources separately. Matching a lockfile hash cannot establish which dependencies were compiled.

Supply a physical checkout path without links or parent traversal. The verifier reads regular files relative to open directories. Each scanned tree admits at most 4,096 descendants, 64 levels, 1,024 UTF-8 bytes per relative path, 32 MiB per file and 128 MiB of content in total. It rejects links, special files, device crossings and ASCII case collisions. It retains bounded file bytes for comparison. Keep all inputs fixed throughout verification. The scans compare names, contents, modes, identities and change times before and after verification and between regenerations. They provide neither a lock nor a record of transient writes.

## Results

A completed comparison prints one [JSON report](../schemas/xtask-generation-verification-v1.schema.json). Require the requested tier and a complete report before interpreting the exit status.

| Mode          | Observation                                                                                                                                                                                                                                                                            |
| ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `consistency` | Checks the schema, canonical encoding, source closure, normalized and raw identities, recipe, build pins, targets, path membership and file digests. It invokes no generator. The L1 and registry digests remain recorded claims.                                                      |
| `reproduce`   | Also runs native lowering and emission in two separate empty directories under `SCRATCH`. It compares canonical vectors and output bytes with each other and with the checkout. It compares L1 and native metadata across runs even when metadata is omitted from the requested files. |

_Table 2. The second mode uses the trusted source and recipe for both runs. The candidate vector cannot choose what to execute._

A `clean` result exits 0. A completed `drift` or `nondeterministic` comparison exits 1. The latter takes precedence if the runs disagree. The sorted `differences` list identifies checkout paths that differ. Both modes check output files and their parent directories against the trusted recipe independently of the candidate vector. An extra file still appears in the list when its digest matches an extra record. Each entry in `runs` records the vector digest and requested output digests for one regeneration.

A missing compiler, observed version mismatch, invalid vector, unstable observation or child failure stops verification without a complete report. Treat that as incomplete even when the exit code is also 1. Usage errors exit 2. A malformed semantic version in `VERSION` exits 2 with an invalid pin diagnostic and empty standard output.

The child processes start with an empty environment and create receipts and ignore files in their private working directories. Supply network isolation and resource limits externally. An empty environment cannot enforce either. Use a read-only mount for the checkout when available.

## Try a clean fixture

This runnable Bash example uses Git, `jq`, `shasum` and cached Cargo dependencies from the Wesley repository root. It measures a local compiler to illustrate the interface. Replace these local measurements with independent pins for an actual review.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
fixture=$(mktemp -d)
fixture=$(cd "$fixture" && pwd -P)
checkout="$fixture/checkout"
mkdir -p "$fixture"/{trusted,scratch} "$checkout"/{source,generated}
printf 'type Parcel { count: Int! }\n' > "$fixture/trusted/parcel.graphql"
cp "$fixture/trusted/parcel.graphql" "$checkout/source/"
cat > "$fixture/recipe.json" <<'JSON'
{
  "root": "parcel.graphql",
  "documents": [{"path": "parcel.graphql", "imports": []}],
  "target": "rust",
  "out": "parcel.rs",
  "metadataOut": "meta.json"
}
JSON
compiler=$(cargo xtask built-cli)
pin=$(shasum -a 256 "$compiler" | cut -d ' ' -f 1)
version=$(cargo metadata --locked --offline --no-deps --format-version 1 |
  jq -er '.packages[] | select(.name == "wesley-bin") | .version')
revision=$(git rev-parse HEAD)
(cd "$fixture" && "$compiler" emit rust --schema trusted/parcel.graphql \
  --out checkout/generated/parcel.rs --metadata-out checkout/generated/meta.json --human)
cargo xtask generation-inputs "$fixture/trusted" "$fixture/recipe.json" \
  "$compiler" "$pin" "$revision" Cargo.lock "$fixture/scratch" > "$checkout/vector.json"
inputs=("$checkout" "$fixture/trusted" "$fixture/recipe.json" "$pin" "$version" "$revision" Cargo.lock)
cargo xtask generation-verify consistency "${inputs[@]}"
cargo xtask generation-verify reproduce "${inputs[@]}" "$compiler" "$fixture/scratch"
```

_Listing 2. Both commands report `clean`. The second report contains two identical observations for `parcel.rs`, `meta.json` and the vector._

The example leaves the disposable fixture under `$fixture`. Run `cargo test --locked --offline -p xtask --test generation_verification -- --nocapture` for the [coordinated edit, relocation and refusal controls](../xtask/tests/generation_verification.rs).
