---
title: Generation staging
summary: Exercise the proposed native generation writer in a fresh private fixture and observe when it refuses a change.
type: reference
created: 2026-12-21T02:25:00-08:00
updated: 2026-12-21T04:56:00-08:00
---

# Generation staging

Use `cargo xtask generation-stage` on Unix to exercise [WG03](rfc/0002-generation-integrity.md#3-wg03-publication). The command creates a disposable tree, changes a field type in its schema and applies the resulting plan only inside that tree. The installed CLI, production manifests and release checks are unchanged.

## Run the fixture

Use a fresh private scratch directory outside your checkout. Keep the compiler, build lockfile and scratch parent immutable during the run. This runnable example uses a local build, Git, cached Cargo dependencies and `shasum`. The recorded revision and measured compiler digest identify the experiment. They cannot authenticate a build or approve it for use elsewhere.

```bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
scratch=$(mktemp -d)
scratch=$(cd "$scratch" && pwd -P)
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
| `--trace`         | Pause at those boundaries and at each recorded write, flush, rename and removal. Use this instead of `--step`.               |

_Table 1. Combine the options after the five positional arguments. Use a new scratch directory for each run._

Standard output carries the [WG02 plan](generation-inputs.md#read-the-comparison). Exit 0 means the set was installed in the fixture or no change was necessary. Pending dry-run changes and invalid observations return 2. A blocking plan, lock contention or a failed write returns 1. Check standard error and the exit status. A plan can be printed before a later failure.

## Observe the boundaries

With `--step`, edit `fixture/output/model.sha.json` at `seeded`, then press Enter. The first row can still say `replace`. The last row says `conflict`, which prevents both replacements. This is the point to snapshot the seeded tree for a read-only preview as well.

An eligible change pauses at `planned` before admission. An exclusive, nonblocking advisory lock on `state/writer.lock` serializes cooperating local writers. The writer verifies the compiler digest, lockfile, source, recipe, prior vector, tree membership and destination identities under that lock. The [directory bounds](generation-inputs.md#prepare-the-output-directory) apply to the whole fixture. Unexpected output directories, even empty ones, and unknown entries under `state` stop admission.

At `prepared`, all backups, staged siblings and their directories have been flushed. The writer rechecks the tree and external inputs before replacing any destination. Subsequent pauses identify each replacement by its relative path, with `state/vector.json` last. A reader outside this protocol could see an intermediate set.

After each `--step` pause the writer checks file identities, permissions and bytes across the tree. Replacing a staged file, published destination, backup or journal with an identical copy stops the run. During cleanup the writer checks the remaining entries after removing each backup.

## Inspect an interruption

The [journal schema](../schemas/xtask-generation-journal-v1.schema.json) fixes three entries in publication order. `state/journal.json` uses the [canonical JSON encoding](generation-inputs.md#compare-vectors) and records old and new SHA-256 values. A creation has a null prior digest and no backup. A preserved file has neither a backup nor a staged sibling. All other material has fixed names. The writer flushes the journal before creating those names, syncs each replacement directory, verifies the resulting set and removes the journal last.

Keep the entire original scratch directory, including its hidden files. A new staging run refuses an existing fixture. The [WG04 recovery protocol](rfc/0002-generation-integrity.md#4-wg04-recovery) uses the same local advisory lock. Only cooperating processes on a Unix filesystem with same-directory rename and working file and directory sync participate.

## Restart or read a fixture

Use the original compiler, digest, revision, build lockfile and physical scratch path. If staging used `--new-metadata`, include that option on every recovery attempt. To exercise an interruption, run Listing 2 in the same Bash shell as Listing 1. It creates another scratch directory, advances the writer three times and stops it with EOF at `output/model.rs`. Check both the exit status and the reported boundary before recovery.

```bash
set -euo pipefail
scratch=$(mktemp -d)
scratch=$(cd "$scratch" && pwd -P)
status=0
printf '\n\n\n' | cargo xtask generation-stage "$compiler" "$pin" "$revision" Cargo.lock "$scratch" --step 2>"$scratch/writer.stderr" || status=$?
if [[ $status != 1 ]] || ! grep -qx 'output/model.rs' "$scratch/writer.stderr" || ! grep -q 'fixture step interrupted' "$scratch/writer.stderr"; then
  cat "$scratch/writer.stderr" >&2
  exit 1
fi
cargo xtask generation-recover "$compiler" "$pin" "$revision" Cargo.lock "$scratch"
cargo xtask generation-read "$scratch"
```

_Listing 2. Recovery and the reader print the complete prior vector for this interruption. Recovery also restores the prior output bytes._

To observe the restart, append `--step` to the recovery command. When reversing publication it pauses at `rollback` and then at each restored destination or removed creation. Append `--step` to the reader command to pause at `reading` while it holds a shared lock. The writer and recovery command also accept `--trace` in place of `--step`. Trace adds pauses inside an operation, including between a file write and its sync. These are observation points for process interruption. An operation can still be awaiting verification at a trace pause.

Recovery takes the exclusive lock, regenerates the original and proposed images outside the fixture and checks the entire observed tree against the expected operation prefix. Each journal path comes from the fixed fixture policy. A missing required backup, conflicting edit, unexplained identity change, partial record or unrecognized layout stops recovery for inspection. Preserve that directory. A v1 journal alone lacks the evidence to resume automatically.

Before commitment, recovery restores replacements through synced siblings copied from verified backups, removes a published creation only when it matches the recorded object and restores the prior vector last. It leaves the proposed source and recipe in place. A further interruption can be restarted with the same command. Retrying an identical checkpoint or intent checks its bytes again and reuses its space in the bounded log.

After verifying the new set the writer records cleanup intent, then renames the verified `state/vector.json.old` backup to `state/.generation-cleanup`. **That rename commits the new set.** A process killed before the rename can roll back even when its cleanup intent has been synced. A process killed after the rename, including before the next directory sync, leaves an independently identifiable backup. Recovery checks the projected inode, mode, digest and single link, syncs the directory and finishes cleanup. The writer removes the renamed backup at the vector backup’s usual turn, just before the journal. An unexplained loss of the record or a replacement of the backup stops recovery.

With `--trace`, `record-file-synced` separates the first log sync from its parent sync. After `state/vector.json`, the writer reports `record-written`, `cleanup-intent-synced`, `renamed` and `directory-synced`. At the next pause, `cleanup-verified`, the writer has verified the rename. In the default fixture the last line is still the intent at row 22. The following `record-written` adds the checkpoint at row 23 and `record-synced` confirms its file sync. The row numbers differ when the old metadata file was absent.

Recovery reports `restart-log-synced`, `restart-output-synced`, `restart-state-synced` and `restart-parent-synced` separately. At `recovery-parent-synced`, recovery has already checked the snapshot and synced its parent. A writer that ignores the advisory lock can change bytes during this final pause, leaving the returned snapshot stale. Require every writer to participate in the locking protocol.

The reader takes a shared lock without creating files, refuses unfinished state, checks output digests against the vector and repeats the tree observation before returning it. This check does not regenerate outputs. A valid old vector can describe an earlier input. Both commands report success with exit 0 and a canonical vector on standard output. Invalid state or usage returns 2. Lock contention and I/O failures can return 1. Use the exit status even when output is present.

## Check recovery evidence

The [recovery record schema](../schemas/xtask-generation-recovery-v1.schema.json) describes one line of `SCRATCH/.generation-recovery`. This append-only file has a 32 KiB limit. Each line is a canonical JSON array with version 1, a transition and a lowercase SHA-256 checksum. The transition contains a pair of counters, the preceding tree digest and either the projected next digest or null for a completed observation. The first counter is null for forward publication or the frozen prefix being reversed. The second counts completed operations on that route.

The checksum chain starts with the digest of the canonical array containing `WG04`, the v1 journal digest and the recovery file’s device, inode and mode. Each subsequent digest covers the canonical pair of previous checksum and transition, including the final LF. The tree digest binds file hashes and ordered entry identities, modes, lengths and change times. An intent allows the changing parent’s length and change time, a renamed object’s change time and the identity of a file yet to be created to vary. The subsequent checkpoint records exact observations. Checksums establish consistency within the original private directory. They do not authenticate who created it.

An earlier complete prefix of the log can still be genuine. If the cleanup intent disappears before the rename and the tree still matches that earlier checkpoint, recovery can restore the prior set. After the rename, losing the intent leaves a witness that the earlier checkpoint cannot explain, so recovery refuses. The protocol cannot detect every coordinated change to the tree and its evidence.

The writer retires recovery records only after verification, directory sync and removal of the fixture journal. The workspace cleaner refuses recognized managed roots before removing other outputs. Keep scratch outside any tree subject to recursive cleanup. The cleaner cannot exclude a new unrelated writer racing its initial inspection.

The cleaner checks the recovery record at its working directory and the names `writer.lock`, `journal.json`, `manifest.json`, `vector.json` and `.generation-cleanup` directly under `state`, `fixture/state`, `.wesley` and `test/fixtures/examples/.wesley`. It does not discover arbitrary nested fixtures. Use this refusal check only with disposable scratch from Listing 2, starting at the checkout root.

```bash
set -euo pipefail
cleaner="$PWD/scripts/clean.mjs"
test -f "$scratch/fixture/state/writer.lock"
clean_status=0
(cd "$scratch" && node "$cleaner") || clean_status=$?
test "$clean_status" = 1
```

_Listing 3. The cleaner identifies managed generation state, exits 1 and leaves the recovered fixture in place._

Run `cargo test --locked --offline -p xtask --test generation_stage --test generation_recovery` for the [staging](../xtask/tests/generation_stage.rs) and [restart](../xtask/tests/generation_recovery.rs) checks. Seeds 0 through 3 stop the process after preparation or after the corresponding number of replacements. These controls exercise process death on a local filesystem. Power loss, torn device writes and uncooperative filesystem races remain unverified.

The recovery tests use the checkout’s pinned Cargo toolchain. They verify the effective build and target directories, reuse the existing build cache and acquire the compiler in a private output directory. Each active site pins a private name for that executable. This isolates acquisition from another test process relinking its own output. Keep the checkout, cache and running test tools stable during the tests. Uncoordinated rebuilds or cleanup of those paths can still disrupt a run.
