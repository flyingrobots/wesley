---
title: Keep Rust collision findings advisory
subtitle: WS04 adoption assessment
summary: Two of four held-out findings identified duplicate models, and the scanner missed a renamed copy.
type: decision
status: draft
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-21T10:24:00+00:00
updated: 2026-12-21T10:25:00+00:00
related: [README.md, coverage-report.md, ../0003-domain-symbol-collisions.md]
---

# Keep Rust collision findings advisory

**Recommendation for [WS04](https://github.com/flyingrobots/wesley/issues/1184)** — Retain the opt-in example for manual review. Reject enforcement. The scanner found two copies, flagged an alias and a wrapper, and missed a third copy called `Grove`. Its reports repeated byte for byte, and the collisions left ordinary Rust generation unchanged. A clean scan cannot establish unique ownership. [ADR 0003](../../adr/ADR-0003-domain-symbol-collisions.md) remains proposed.

## What the held-out scan found

An independent acceptance author froze the synthetic [Orchard sample](orchard.json) before tuning. On 2026-12-21 I classified the schema and source files with filenames visible. At 10:18:41 UTC I froze those judgments before opening the author's labels or running the scanner. The [example](../../../xtask/examples/domain_collisions/main.rs) and Wesley CLI were fixed at `6229eb610466af07b3cb67adb09cdb8275c21954`. Treat this sample as disclosed for future experiments.

A visible collision predicts an independent copy. We scored seven preselected Rust files, each with at most one eligible declaration. Precision divides true positives by findings. Recall divides true positives by labeled copies. A zero denominator makes the metric undefined.

| File under `src/` | Agreed label and evidence                        | Observed result             |
| ----------------- | ------------------------------------------------ | --------------------------- |
| `copy.rs`         | Copy of `Orchard` with its own required name     | True positive               |
| `enum.rs`         | Copy of `Pick` with both choices                 | True positive               |
| `alias.rs`        | `Named` borrows a string and has no model fields | False positive              |
| `wrapper.rs`      | `Filter<T>` wraps any value and lacks a prefix   | False positive              |
| `rename.rs`       | `Grove` owns the same name field as `Orchard`    | False negative              |
| `case.rs`         | Empty `ORCHARD` with different casing            | True negative               |
| `decoy.rs`        | Comment and string only                          | True negative at file level |

_Table 1. All seven predictions agreed with the expected spelling behavior. Two of the four hits represented copies._

Precision was **2/4** and recall **2/3**. Counting only the six declarations removes the text-only true negative and leaves both ratios unchanged. Neither reviewer disputed a scored classification. I had low confidence in the renamed copy because one shared field is weak evidence of intent. The frozen author label confirms the synthetic role. These deliberately chosen files cannot estimate error rates in other repositories.

## Limits of the inventory

The scanner reported `syntax_complete: false` and exited 0. The inventory below starts from the twelve source files in the sample. The schema and ignore rule are inputs to the study.

| Language         | Source files | Parsed | Failed | Excluded | Outside inventory | Scored |
| ---------------- | -----------: | -----: | -----: | -------: | ----------------: | -----: |
| Rust             |           11 |      9 |      1 |        1 |                 0 |      7 |
| Unknown (`.qzx`) |            1 |      0 |      0 |        0 |                 1 |      0 |

_Table 2. Two Rust files lacked a parse. Scope limits kept two more parsed files outside the score._

The parser reported `nested_scope` in `nested.rs` and `unexpanded_macro` in `macro.rs`. I labeled the nested string alias unrelated while the author left its role unmeasured. Preserve that one assessment difference outside the score. The macro and the malformed `failed.rs` remain unresolved. The latter yielded `cannot parse string into token stream` with no fallback. The explicit ignore skipped `absent.rs`.

The scanner selects lowercase `.rs`. Its zero unsupported count omits `note.qzx` entirely. That file has unknown semantics. Its precision and recall are undefined. TypeScript, JavaScript and Python have no samples or measurements here. No case with an unresolved label entered either ratio.

## Reproduce the held-out result

Run this checked Bash example at the workspace root with the pinned Rust toolchain, cached dependencies, jq, shasum and cmp. For a later checkout, use the measured revision in an isolated workspace and copy only [orchard.json](orchard.json) there at the same relative path. Use a writable temporary directory outside the checkout. The caller supplies the input digest as the revision and translates the ignore file into an exact path.

```bash
set -euo pipefail
export LC_ALL=C
work=$(mktemp -d "${TMPDIR:?set a temporary directory}/ws04.XXXXXXXX")
sample=docs/rfc/collision-corpus/orchard.json
revision=$(shasum -a 256 "$sample" | cut -d ' ' -f 1)
cargo build --locked --offline -p xtask --example domain_collisions
cargo build --locked --offline --bin wesley
bin=$(cd "${CARGO_TARGET_DIR:-target}/debug" && pwd)
scanner="$bin/examples/domain_collisions"
for run in one two; do
  dir="$work/$run"
  mkdir -p "$dir/subject/src" "$dir/plain" "$dir/unscanned"
  jq -j '.sdl' "$sample" >"$dir/subject/domain.graphql"
  jq -j '.ignore' "$sample" >"$dir/subject/.gitignore"
  for name in alias copy enum wrapper rename case decoy nested macro failed absent note; do
    file="$name.rs"
    if [[ $name == note ]]; then file=note.qzx; fi
    jq -ej --arg file "$file" '.src[$file]' "$sample" >"$dir/subject/src/$file"
  done
  cp "$dir/subject/domain.graphql" "$dir/plain/"
  cp -R "$dir/subject/." "$dir/unscanned/"
  for mode in plain unscanned subject; do
    if [[ $mode == subject ]]; then
      "$scanner" "$dir/subject" domain.graphql "$revision" --ignore src/absent.rs >"$dir/report.json"
    fi
    (
      cd "$dir/$mode"
      "$bin/wesley" --human emit rust --schema domain.graphql --out generated.rs --metadata-out metadata.json
    )
  done
  for output in generated.rs metadata.json; do
    cmp "$dir/plain/$output" "$dir/unscanned/$output"
    cmp "$dir/plain/$output" "$dir/subject/$output"
  done
done
cmp "$work/one/report.json" "$work/two/report.json"
(cd "$work/one" && shasum -a 256 report.json subject/generated.rs subject/metadata.json)
printf 'Retained in %s\n' "$work"
```

_Listing 1. Each restoration runs ordinary generation on the schema alone, with collision files present and after a scan. All six emissions, both scans and every byte comparison exited 0._

The report covers the static files before emission. Both fresh directories reproduced the same SHA-256 values.

| Artifact             | SHA-256                                                            |
| -------------------- | ------------------------------------------------------------------ |
| Input `orchard.json` | `096612760debffb4e07c91283bc780b21de4d9a3ce178bbce5fb248795a31b26` |
| `report.json`        | `e84369c69b01a09ff97fbcaa14342acaa2599dd4dd0a6e5c8a45c020a51bd222` |
| `generated.rs`       | `263a8e0c5155396243ffc5c5126845bdec9db9f5c95c5629a9f7f1f9fbab4416` |
| `metadata.json`      | `9d3aa41f204a4ea5d07bf21dcc0eba7dd775ee855ae3395c56104a8d78393dc3` |

_Table 3. Compare the complete files, including the metadata sidecar._

For calibration, in a fresh copy change only `prefix: String!` to `prefix: Boolean!` and repeat the same emission. Wesley exited 0. Both comparisons against the original returned 1 in each run. The first differences were byte 149 in Rust and byte 20 in the metadata. The control covers this emitter and schema. It grants no verification or release authority.

## How the held-out controls behaved

The [ownership witness](../../../xtask/examples/domain_collisions/witness.rs) and [compiled approval](../../../xtask/examples/domain_collisions/ws03-review.toml) each recognize one development fixture. Neither can certify the Orchard sample. The following probes used fresh copies, the same revision and ignore argument, and the invocation from Listing 1. Each scan exited 0 and repeated byte for byte.

| Probe                                               | Expected boundary                | Observation                                                                                                                                                                                                                                       |
| --------------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scan after emission                                 | Keep unverified output visible   | `generated.rs` added six declarations and four exact matches. With canonical bindings counted as noncopies, 12 declarations gave 2 true positives, 6 false positives, 3 true negatives and 1 miss. Precision fell to 2/8 and recall remained 2/3. |
| Add `--ws01` after emission                         | Check for verified exclusion     | Ownership stayed unknown with `input_changed`. No exclusion with absent `SHA256SUMS`, with `shasum -a 256 domain.graphql generated.rs >SHA256SUMS` or after appending one blank line. The fixture schema check precedes manifest validation.      |
| Add `--ws03` before emission with the request below | Keep unapproved findings visible | Status `invalid`. All four remained visible, so Table 1 applies before and after the request.                                                                                                                                                     |

_Table 4. Generated output remained in scope. An invalid reference suppressed nothing._

To reproduce the last row, write the following to `.wesley-allowlist.toml` in a restored subject before scanning.

```toml
[[allow]]
path = "src/wrapper.rs"
symbol = "Filter"
reason = "Unrelated generic wrapper"
approval_ref = "review-fiction-22"
```

_Listing 2. The candidate supplies a request. It cannot grant review authority._

Copying the wrapper to `src/second.rs`, replacing the original with `pub struct Filter<T>(pub Option<T>);` and then moving the original outside the snapshot yielded five, five and four visible findings respectively. All three responses stayed `invalid`. Approval, expiry after an edit and unused approval handling on this independent sample remain unestablished.

## Compare the development sample separately

I restored [WS01](README.md#3-restore-the-original-files) twice, verified both checksum sets and the review freeze, and repeated the [WS03 request](coverage-report.md#check-the-reviewed-exception) at revision `405883dd547d590aa1d47f06719a97831f7cc664`. Each row joins the [review labels](review/comparison.tsv) by path, digest and symbol. Each scanner invocation exited 0 and produced an identical report on the second restoration.

| Flags           | Rust files parsed | Declarations | True positives | False positives | True negatives | Misses | Precision | Recall |
| --------------- | ----------------: | -----------: | -------------: | --------------: | -------------: | -----: | --------: | -----: |
| None            |             11/12 |           10 |              2 |               6 |              1 |      1 |       2/8 |    2/3 |
| `--ws03`        |             11/12 |           10 |              2 |               5 |              2 |      1 |       2/7 |    2/3 |
| `--ws01`        |             10/12 |            8 |              2 |               4 |              1 |      1 |       2/6 |    2/3 |
| `--ws01 --ws03` |             10/12 |            8 |              2 |               3 |              2 |      1 |       2/5 |    2/3 |

_Table 5. WS01 excluded one verified file with two bindings. WS03 suppressed only the reviewed wrapper. Neither recovered the renamed copy `Blueprint`._

Moving the WS01 checksum file aside or appending a blank line restored all eight findings with unchanged generated bytes under `--ws01`. The scanner reported `manifest_missing` and `manifest_changed` respectively. Every configuration retained the failed parse in `broken.rs`. The nested copy, unresolved expansion, incomplete declaration and two text cases remain outside the score. The earlier author and reviewer agreed on all 15 classifications, including two unresolved cases.

Keep future evaluation independent by reserving another unseen repository. Before considering broader adoption, review omitted language coverage, demonstrate ownership and trusted exceptions outside WS01, and reassess false alarms and renamed copies against [RFC 0003 §4](../0003-domain-symbol-collisions.md#4-ws04-adoption).

### Colophon

OpenAI Codex performed this independent review of the acceptance labels and recorded the observations on 2026-12-21. The reviewer was separate from the scanner authors. Human review remains pending. The runs used Darwin 25.6.0 arm64, Rust and Cargo 1.100.1, syn 3.0.10, Wesley 0.4.0-alpha.2 and jq 1.8.2.
