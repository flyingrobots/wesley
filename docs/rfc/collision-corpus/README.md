---
title: Rust domain collision corpus
subtitle: WS01 development sample and blind review
summary: Shows which exact-name matches identify duplicate models in twelve synthetic Rust files and how to reproduce the manual classification.
type: reference
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T16:03:00-08:00
updated: 2026-12-21T10:25:00+00:00
related: [../0003-domain-symbol-collisions.md]
---

# Rust domain collision corpus

Only two of eight exact-name matches identified duplicate models in this sample. The rule flagged a wrapper that delegates storage to the canonical model and missed an independent copy called `Blueprint`. These examples illustrate why [RFC 0003](../0003-domain-symbol-collisions.md) proposes advisory diagnostics.

Inspect the [classification](#1-classification), [blind review](#2-blind-review) or [restoration procedure](#3-restore-the-original-files). This is a manual development exercise for [WS01](https://github.com/flyingrobots/wesley/issues/1181). The sample cannot establish real-world accuracy or justify an enforcement gate.

## 1. Classification

The [protocol](protocol.txt) compares top-level Rust structs, enums and type aliases with the [schema](fixtures/domain.graphql) names `Plan` and `Stage`. An exact case-sensitive match predicts a duplicate. The [author labels](labels.tsv) separately record whether a declaration owns another representation of the same concept.

| Outcome        | Cases    | Interpretation                                                                                                                                                 |
| -------------- | -------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| True positive  | S05, S14 | [Plan](fixtures/copy.rs.txt) and [Stage](fixtures/variant.rs.txt) own separate definitions of the corresponding models.                                        |
| False positive | S01, S15 | An [alias](fixtures/alias.rs.txt) and a [generic wrapper](fixtures/wrapper.rs.txt) reuse the existing definitions.                                             |
| False positive | S09, S10 | The [canonical bindings](fixtures/generated.rs.txt) match their own schema names. Both stayed in scope because verified ownership exclusions were unavailable. |
| False positive | S12, S13 | A [subscription plan](fixtures/subscription.rs.txt) and a [theater stage](fixtures/theater.rs.txt) are unrelated concepts.                                     |
| True negative  | S08      | [PlanView](fixtures/display.rs.txt) holds display state.                                                                                                       |
| False negative | S11      | [Blueprint](fixtures/renamed.rs.txt) independently represents a plan under a different name.                                                                   |

_Table 1.1. Ten eligible declarations yielded two true positives, six false positives, one true negative and one missed copy._

Precision was 2/8 and recall was 2/3. The [matrix](matrix.tsv) separates the original ten files from the two unrelated matches added deliberately. The [assessment](assessment.tsv) records zero-based, half-open UTF-8 byte ranges for the named tokens. A dash in the canonical span column means no assigned name match.

The [coverage record](coverage.tsv) accounts for twelve files. Rustfmt parsed eleven. The [truncated struct](fixtures/broken.rs.txt) failed with an [unclosed delimiter](broken.err). Five labeled cases stay outside the score. S02 is a nested copy, S03 is an unexpanded macro argument, S04 is the incomplete file, and S06 and S07 are comment and string text. No file was ignored or excluded. Parsing established neither type correctness nor macro expansion.

## 2. Blind review

A separate Codex reviewer classified the same files manually using the [review scope](review/scope.txt). The reviewer froze the [blind judgments](review/blind.tsv) at 23:56:53 UTC on 2026-12-20 and opened the author labels at 23:56:59 UTC. The reviewer saw the filenames, protocol and source, including which examples were designated canonical. The reviewer did not run a parser.

The [comparison](review/comparison.tsv) joins both sets of judgments by case and file digest. All fifteen cases agreed on exact spelling and duplication, including unresolved judgments. Keep the original labels with these qualifications.

| Cases    | Difference                                                                                                 | Resolution                                                                                                                                      |
| -------- | ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| S03, S04 | The reviewer used `unknown` for the target of the invocation and the incomplete file. The author used `-`. | Leave the target unassigned. Both classifications keep name and ownership unknown.                                                              |
| S06, S07 | The author recorded the example tokens. The reviewer recorded no declaration name.                         | Both are nondeclarations. The reviewer also noted the containing constant E3 and the module B3 in the nested example. Neither kind is eligible. |
| S11      | The reviewer judged the copy plausible with medium confidence.                                             | The author deliberately copied the model. A matching title field alone cannot establish that intent in other code.                              |

_Table 2.1. Differences in annotation and confidence leave the eligible cases and scores unchanged._

This comparison covers the development sample only. The [coverage report](coverage-report.md) demonstrates one verified generated-file exclusion. The [WS04 assessment](adoption.md) reports a separate held-out study and the effects on ordinary generation.

## 3. Restore the original files

The Rust examples use `.rs.txt` so intentionally malformed data stays outside Rust source checks. The [original manifest](SHA256SUMS) refers to the restored names under `corpus/`. Its SHA-256 is `37b7162c3ae41806a856663a9cdb7ab3bb959ad1df001ab94799ea5aac794390`.

Run this checked Bash example from the directory containing this page. Set `TMPDIR` to an existing writable directory outside the checkout. The example creates and retains a private temporary directory. It copies the bytes without formatting them.

```bash
set -euo pipefail
unset CDPATH GLOBIGNORE
umask 077
scratch=$(mktemp -d "${TMPDIR:?set TMPDIR to a writable scratch directory}/ws01.XXXXXXXX")
mkdir "$scratch/corpus"
cp SHA256SUMS frozen-at labels.tsv protocol.txt "$scratch/"
cp review/inputs.sha256 "$scratch/"
cp fixtures/domain.graphql "$scratch/corpus/"
for fixture in fixtures/*.rs.txt; do
  name=${fixture##*/}
  cp "$fixture" "$scratch/corpus/${name%.txt}"
done
(cd "$scratch" && shasum -a 256 -c SHA256SUMS && shasum -a 256 -c inputs.sha256)
(cd review && shasum -a 256 -c freeze.sha256)
printf 'Restored files in %s\n' "$scratch"
```

_Listing 3.1. Restoration verified all 16 original entries, all 14 reviewer inputs and all four entries in the reviewer's freeze manifest._

For a manual replay, start in the printed directory. Run `wesley schema lower --schema corpus/domain.graphql --json --human` and inspect the two type names. Run `rustfmt --edition 2024 --emit stdout corpus/alias.rs` separately for each restored Rust file, substituting its path. Expect exit 1 for `broken.rs` and 0 for the other eleven. Record top-level declarations only after a successful whole-file parse and compare them with the labels. Keep the failed file and nested cases visible in coverage.

### Colophon

OpenAI Codex prepared the fixtures and report on 2026-12-20. A separate Codex (GPT-6) session supplied the blind classification. Human review is pending. The sample was measured at Wesley `34a51f1c1043da448996befa805d45ccb8a3d8d9` on Darwin 25.6.0 arm64 with rustfmt 1.11.0 and Wesley 0.4.0-alpha.2 built at `daefc38d061dc3e4852f945c265edf44e221a26b`. The intervening change touched documentation only. The parser diagnostic omits the machine path and a trailing blank line. The restoration example passed Bash syntax, ShellCheck and checksum verification.
