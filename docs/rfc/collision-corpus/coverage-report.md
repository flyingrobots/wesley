---
title: Rust collision coverage report
subtitle: Reproduce the WS02 advisory experiment
summary: Run the opt-in scanner and interpret missing syntax coverage and verified exclusions on the frozen WS01 corpus.
type: reference
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T18:24:00-08:00
updated: 2026-12-20T18:24:00-08:00
related: [README.md, ../0003-domain-symbol-collisions.md]
---

# Rust collision coverage report

The [WS02 example](../../../xtask/examples/domain_collisions/main.rs) found eight exact names among ten eligible declarations in the [WS01 sample](README.md). Checking the frozen bindings removed two matches. Both scans left the broken file visible. A name match is a lead for review. This experiment runs separately from generation and has no enforcement mode.

## Reproduce the scan

[Restore the sample](README.md#3-restore-the-original-files), then run the following in the same shell from the Wesley workspace root. The restoration sets `scratch` to a directory containing `SHA256SUMS` and `corpus/`. The example requires the workspace Rust toolchain and locked dependencies. This command sequence illustrates the invocation. The measurements below used the built binary directly.

```bash
set -euo pipefail
cargo build --locked --offline -p xtask --example domain_collisions
scanner="${CARGO_TARGET_DIR:-target}/debug/examples/domain_collisions"
revision=405883dd547d590aa1d47f06719a97831f7cc664
"$scanner" "${scratch:?restore WS01 first}" corpus/domain.graphql "$revision"
"$scanner" "$scratch" corpus/domain.graphql "$revision" --ws01
```

_Listing 1. The first scan keeps generated declarations in scope. The second requests the single reviewed fixture recipe._

The scanner accepts `ROOT SCHEMA REVISION` followed by optional `--ws01` and repeated `--ignore PATH`. Supply a quiescent snapshot with UTF-8 paths and a root-relative schema. The revision identifies the supplied input and comes from the caller. The scanner records the exact schema and inspected file digests, including any local changes. It does not query Git or verify the revision. Freeze ignore rules as exact slash-separated paths to files or entire directories. The scanner does not infer patterns from Git configuration. It records skipped directories, including Git metadata, separately from the file denominator. It never follows a discovered symbolic link.

## Read the result

Read one JSON line using the [example schema](../../../xtask/examples/domain_collisions/report.schema.json). Both `--help` and `--schema` print that schema. A completed report exits 0 even on a collision or recorded syntax failure. A request or inventory error writes a diagnostic to stderr and exits 2. A failed output write returns 4. Treat a missing result or a nonzero status as incomplete execution.

| Policy      | Candidates | Parsed | Excluded | Failed | Eligible declarations | Exact matches |
| ----------- | ---------- | ------ | -------- | ------ | --------------------- | ------------- |
| Default     | 12         | 11     | 0        | 1      | 10                    | 8             |
| Frozen WS01 | 12         | 10     | 1        | 1      | 8                     | 6             |

_Table 1. Both reports returned `syntax_complete: false`. The unclosed delimiter in `broken.rs` prevented a whole-file parse._

Read `files` in UTF-8 path order. Each file states parser identity, coverage, ownership and reason. An unread or skipped file can have a null digest. Counts cover Rust files with a lowercase `.rs` suffix. Skipped files include excluded and unsupported candidates. A syntax failure retains a diagnostic and contributes no declarations. There is no textual fallback. The example limits individual inputs to 1 MiB, traversal to 64 directory levels and 100,000 entries, and the report to 100,000 declarations. An oversized Rust file contributes a failed read. Inventory or schema failures stop the scan.

For parsed files, `syn` supplies top-level structs, enums and aliases in source order. The scanner compares identifier spelling case-sensitively after removing the Rust raw identifier prefix. A collision records local and canonical half-open UTF-8 byte ranges. The canonical span refers to `source.path`, using the [Apollo observer](../../../crates/wesley-core/src/adapters/domain_symbols.rs) over Wesley-validated objects, input objects, interfaces and enums. The IR and registry hash carry no new fields. A completed parse establishes syntax coverage only within this scope. Inspect `limits` for skipped scopes, unevaluated attributes and unexpanded items. No macro expansion, type checking, semantic comparison or exception processing takes place.

## Verify the exclusion

The [WS01 witness](../../../xtask/examples/domain_collisions/witness.rs) applies only to `corpus/generated.rs`. It pins the complete WS01 checksum file, the original `corpus/domain.graphql` bytes, emitter version and expected binding digest outside the scanned snapshot. Two independent in-memory lowerings and emissions must produce identical pinned bytes. The scanner then compares the actual destination to that result. Changing the output and its checksum together leaves ownership unknown. Missing evidence also keeps the file in scope. This one-output witness does not verify a consumer manifest or implement [WG05](../0002-generation-integrity.md#5-wg05-verification).

### Colophon

OpenAI Codex ran the example on 2026-12-20 with syn 3.0.10 and wesley-emit-rust 0.4.0-alpha.2. Two fresh restorations of the sample at `405883dd547d590aa1d47f06719a97831f7cc664` produced byte-identical reports per policy. The [12 integration cases](../../../xtask/tests/domain_collisions.rs) passed, as did focused Clippy and the source-coordinate doctest. The development corpus cannot establish held-out accuracy. Human review is pending.
