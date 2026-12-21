---
title: Generation staging
summary: Exercise the proposed native generation writer in a fresh private fixture and observe when it refuses a change.
type: reference
created: 2026-12-21T02:25:00-08:00
updated: 2026-12-21T02:46:00-08:00
---

# Generation staging

Use `cargo xtask generation-stage` on Unix to exercise [WG03](rfc/0002-generation-integrity.md#3-wg03-publication). The command creates a disposable tree, changes a field type in its schema and applies the resulting plan only inside that tree. The installed CLI, production manifests and release checks are unchanged.

## Run the fixture

Use a fresh private scratch directory outside your checkout. Keep the compiler, build lockfile and scratch parent immutable during the run. This runnable example uses a local build, Git, cached Cargo dependencies and `shasum`. The recorded revision and measured compiler digest identify the experiment. They cannot authenticate a build or approve it for use elsewhere.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
scratch=$(mktemp -d)
compiler=$(cargo xtask built-cli)
pin=$(shasum -a 256 "$compiler" | cut -d ' ' -f 1)
revision=$(git rev-parse HEAD)
cargo xtask generation-stage "$compiler" "$pin" "$revision" Cargo.lock "$scratch"
```

_Listing 1. Both output rows should say `replace`. Inspect the retained `fixture/output` and `fixture/state/vector.json` under the new scratch directory._

Every invocation exclusively creates `SCRATCH/fixture` and refuses an existing entry. Setup uses a separate native emission for the old files and pins the prior [WG01 vector](generation-inputs.md#compare-vectors) in memory. The proposed recipe always requests `model.rs` and `model.sha.json` from the native Rust binary codec emitter. The compiler runs in temporary directories outside the fixture. The planner retains the measured bytes in memory.

| Optional argument | Effect                                                                                                                       |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `--dry-run`       | Perform the same setup, then print the same ownership plan without taking the writer lock or modifying the seeded tree.      |
| `--new-metadata`  | Omit metadata from both the prior vector and the seeded output. Creating the new file requires its destination to be absent. |
| `--step`          | Pause for one LF on standard input at each boundary printed on standard error. EOF stops the run and retains the fixture.    |

_Table 1. Combine the options after the five positional arguments. Use a new scratch directory for each run._

Standard output carries the [WG02 plan](generation-inputs.md#read-the-comparison). Exit 0 means the set was installed in the fixture or no change was necessary. Pending dry-run changes and invalid observations return 2. A blocking plan, lock contention or a failed write returns 1. Check standard error and the exit status. A plan can be printed before a later failure.

## Observe the boundaries

With `--step`, edit `fixture/output/model.sha.json` at `seeded`, then press Enter. The first row can still say `replace`. The last row says `conflict`, which prevents both replacements. This is the point to snapshot the seeded tree for a read-only preview as well.

An eligible change pauses at `planned` before admission. An exclusive, nonblocking advisory lock on `state/writer.lock` serializes cooperating local writers. The writer verifies the compiler digest, lockfile, source, recipe, prior vector, tree membership and destination identities under that lock. The [directory bounds](generation-inputs.md#prepare-the-output-directory) apply to the whole fixture. Unexpected output directories, even empty ones, and unknown entries under `state` stop admission.

At `prepared`, all backups, staged siblings and their directories have been flushed. The writer rechecks the tree and external inputs before replacing any destination. Subsequent pauses identify each replacement by its relative path, with `state/vector.json` last. A reader outside this protocol could see an intermediate set.

After each pause the writer checks file identities, permissions and bytes across the tree. Replacing a staged file, published destination, backup or journal with an identical copy stops the run. During cleanup the writer checks the remaining entries after removing each backup.

## Inspect an interruption

The [journal schema](../schemas/xtask-generation-journal-v1.schema.json) fixes three entries in publication order. `state/journal.json` uses the [canonical JSON encoding](generation-inputs.md#compare-vectors) and records old and new SHA-256 values. A creation has a null prior digest and no backup. A preserved file has neither a backup nor a staged sibling. All other material has fixed names. The writer flushes the journal before creating those names, syncs each replacement directory, verifies the resulting set and removes the journal last.

Retain any interrupted fixture for inspection, including partial staging and any unfamiliar material. A new run refuses that root. Automatic recovery, cooperating readers and power-loss testing remain [WG04 work](rfc/0002-generation-integrity.md#4-wg04-recovery). This experiment requires local Unix locking, same-directory rename and working file and directory sync. A failed operation stops the run. The lock cannot exclude an uncooperative process racing a filesystem operation.

Run `cargo test --locked --offline -p xtask --test generation_stage` for the [snapshot and process interruption controls](../xtask/tests/generation_stage.rs). Seeds 0 through 3 stop the process after staging or after the corresponding number of replacements.
