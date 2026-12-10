## Pushed `36822211`: the fix, with the red and green runs of the acceptance command

The acceptance command from flyingrobots/wesley#1120 fails at the unfixed revision and passes at `36822211`. This comment holds both runs so that a reader can check them without rerunning anything.

### What the commit changes

The commit removes every `include_str!` path that leaves the crate directory from the files that are packaged. Table 1 lists each change.

| Path | Change |
| --- | --- |
| `test/fixtures/cli-canon/qw.canon.json`, `qw.canon.sha256` | Moved, byte for byte, to `crates/wesley-cli-canon/tests/fixtures/`. `qw.graphql` stays, because `wesley-bin` reads it. |
| `crates/wesley-cli-canon/tests/canon_vectors.rs`, `tests/canon_validation.rs`, `src/lib.rs` | The `include_str!` paths point at the moved fixtures. |
| `crates/wesley-cli-canon/tests/repository_schema.rs` | New file holding `qw_canon_fixture_validates_against_draft_2020_12_schema`, moved unchanged out of `canon_vectors.rs`. It still reads `schemas/wesley-cli-canon-v1.schema.json` at the repository root. |
| `crates/wesley-cli-canon/Cargo.toml` | `exclude = ["tests/repository_schema.rs"]`, so that file is not in the package. |
| `crates/wesley-cli-canon/README.md`, `CHANGELOG.md` | The new fixture path, where the schema is, and an Unreleased entry under Fixed. |

_Table 1. Changes in `36822211`. No library code changes, and the workspace still runs the same 17 tests and one documentation example._

The schema is not copied into the crate, so there is no second copy to drift.

### How the runs were made

Both runs use the same steps: `cargo package -p wesley-cli-canon --locked` in a clean checkout of the revision, then unpack the `.crate` archive into an empty directory outside any workspace, then `cargo test` there. `Compiling` and download lines are removed from the listings, and the temporary directory is written as `$TMPDIR`.

### Red: revision `f52c9b4d` (the tree of `origin/main` at `713a6cd0`)

The test targets do not compile, because the four included files are not in the archive. That is the failure the issue describes.

<details>
<summary>Red run, exit status 101</summary>

```text
## revision: f52c9b4d38acced0db4ce624928ac7400577d1e2 (dirty files: 0)
## cargo package -p wesley-cli-canon --locked
    Packaged 16 files, 104.3KiB (24.7KiB compressed)
   Verifying wesley-cli-canon v0.4.0-alpha.2 ($TMPDIR/wt-wesley-1120/crates/wesley-cli-canon)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 3.95s
## packaged files
wesley-cli-canon-0.4.0-alpha.2/.cargo_vcs_info.json
wesley-cli-canon-0.4.0-alpha.2/Cargo.lock
wesley-cli-canon-0.4.0-alpha.2/Cargo.toml
wesley-cli-canon-0.4.0-alpha.2/Cargo.toml.orig
wesley-cli-canon-0.4.0-alpha.2/README.md
wesley-cli-canon-0.4.0-alpha.2/src/canon.rs
wesley-cli-canon-0.4.0-alpha.2/src/command_fields.rs
wesley-cli-canon-0.4.0-alpha.2/src/decoder.rs
wesley-cli-canon-0.4.0-alpha.2/src/error.rs
wesley-cli-canon-0.4.0-alpha.2/src/identifiers.rs
wesley-cli-canon-0.4.0-alpha.2/src/jcs.rs
wesley-cli-canon-0.4.0-alpha.2/src/lib.rs
wesley-cli-canon-0.4.0-alpha.2/src/type_graph.rs
wesley-cli-canon-0.4.0-alpha.2/src/validator.rs
wesley-cli-canon-0.4.0-alpha.2/tests/canon_validation.rs
wesley-cli-canon-0.4.0-alpha.2/tests/canon_vectors.rs
## cargo test (in wesley-cli-canon-0.4.0-alpha.2, unpacked outside the workspace)
error: couldn't read `tests/../../../test/fixtures/cli-canon/qw.canon.json`: No such file or directory (os error 2)
  --> tests/canon_vectors.rs:15:29
   |
15 | const QW_CANON_JSON: &str = include_str!("../../../test/fixtures/cli-canon/qw.canon.json");
   |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: couldn't read `tests/../../../test/fixtures/cli-canon/qw.canon.json`: No such file or directory (os error 2)
 --> tests/canon_validation.rs:9:29
  |
9 | const QW_CANON_JSON: &str = include_str!("../../../test/fixtures/cli-canon/qw.canon.json");
  |                             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: couldn't read `tests/../../../test/fixtures/cli-canon/qw.canon.sha256`: No such file or directory (os error 2)
  --> tests/canon_vectors.rs:16:31
   |
16 | const QW_CANON_SHA256: &str = include_str!("../../../test/fixtures/cli-canon/qw.canon.sha256");
   |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: couldn't read `tests/../../../schemas/wesley-cli-canon-v1.schema.json`: No such file or directory (os error 2)
  --> tests/canon_vectors.rs:17:33
   |
17 | const CANON_SCHEMA_JSON: &str = include_str!("../../../schemas/wesley-cli-canon-v1.schema.json");
   |                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: could not compile `wesley-cli-canon` (test "canon_vectors") due to 3 previous errors
warning: build failed, waiting for other jobs to finish...
error: could not compile `wesley-cli-canon` (test "canon_validation") due to 1 previous error
exit=101
```

</details>

_Listing 1. The acceptance command at the unfixed revision. The archive has 16 files and no fixture; `cargo test` stops at four "couldn't read" errors._

The documentation example fails the same way when run alone with `cargo test --doc` in that unpacked archive.

<details>
<summary>Red run of the documentation example</summary>

```text
   Doc-tests wesley_cli_canon

running 1 test
test src/lib.rs - (line 8) ... FAILED

failures:

---- src/lib.rs - (line 8) stdout ----
error: couldn't read `src/../../../test/fixtures/cli-canon/qw.canon.json`: No such file or directory (os error 2)
  --> src/lib.rs:12:12
   |
12 | let json = include_str!("../../../test/fixtures/cli-canon/qw.canon.json");
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: aborting due to 1 previous error

Couldn't compile the test.

failures:
    src/lib.rs - (line 8)

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

all doctests ran in 0.04s; merged doctests compilation took 0.02s
error: doctest failed, to rerun pass `--doc`
```

</details>

_Listing 2. The documentation example at the unfixed revision. It cannot read the fixture either._

### Green: revision `36822211`

The archive now holds the two fixtures, and 16 integration tests and the documentation example pass from it.

<details>
<summary>Green run, exit status 0</summary>

```text
## revision: 368222116b7b24a063089b1fa5df9f7753a4cd73 (dirty files: 0)
## cargo package -p wesley-cli-canon --locked
warning: ignoring test `repository_schema` as `tests/repository_schema.rs` is not included in the published package
    Packaged 18 files, 108.5KiB (25.1KiB compressed)
   Verifying wesley-cli-canon v0.4.0-alpha.2 ($TMPDIR/wt-wesley-1120/crates/wesley-cli-canon)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.78s
## packaged files
wesley-cli-canon-0.4.0-alpha.2/.cargo_vcs_info.json
wesley-cli-canon-0.4.0-alpha.2/Cargo.lock
wesley-cli-canon-0.4.0-alpha.2/Cargo.toml
wesley-cli-canon-0.4.0-alpha.2/Cargo.toml.orig
wesley-cli-canon-0.4.0-alpha.2/README.md
wesley-cli-canon-0.4.0-alpha.2/src/canon.rs
wesley-cli-canon-0.4.0-alpha.2/src/command_fields.rs
wesley-cli-canon-0.4.0-alpha.2/src/decoder.rs
wesley-cli-canon-0.4.0-alpha.2/src/error.rs
wesley-cli-canon-0.4.0-alpha.2/src/identifiers.rs
wesley-cli-canon-0.4.0-alpha.2/src/jcs.rs
wesley-cli-canon-0.4.0-alpha.2/src/lib.rs
wesley-cli-canon-0.4.0-alpha.2/src/type_graph.rs
wesley-cli-canon-0.4.0-alpha.2/src/validator.rs
wesley-cli-canon-0.4.0-alpha.2/tests/canon_validation.rs
wesley-cli-canon-0.4.0-alpha.2/tests/canon_vectors.rs
wesley-cli-canon-0.4.0-alpha.2/tests/fixtures/qw.canon.json
wesley-cli-canon-0.4.0-alpha.2/tests/fixtures/qw.canon.sha256
## cargo test (in wesley-cli-canon-0.4.0-alpha.2, unpacked outside the workspace)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 8.42s
     Running unittests src/lib.rs (target/debug/build/wesley-cli-canon/a88423b1aeb6889d/out/wesley_cli_canon-a88423b1aeb6889d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/canon_validation.rs (target/debug/build/wesley-cli-canon/96032141dc58ee83/out/canon_validation-96032141dc58ee83)

running 12 tests
test duplicate_json_keys_are_rejected_before_map_conversion ... ok
test nonfinite_and_unsupported_numbers_are_rejected ... ok
test nul_characters_in_strings_are_rejected ... ok
test unknown_fields_are_rejected_fail_closed ... ok
test command_prefix_collision_and_reserved_flags_are_rejected ... ok
test recursive_object_graph_and_unreferenced_results_are_rejected ... ok
test explicit_null_on_optional_fields_is_rejected ... ok
test unresolved_result_and_type_references_are_rejected ... ok
test unsupported_format_and_profile_are_rejected ... ok
test seeded_arbitrary_json_like_strings_fail_closed_without_panic ... ok
test unknown_fields_in_type_ref_variants_are_rejected ... ok
test seeded_mutated_qw_json_never_panics ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/canon_vectors.rs (target/debug/build/wesley-cli-canon/182022e453a19327/out/canon_vectors-182022e453a19327)

running 4 tests
test jcs_sorts_object_keys_by_utf16_code_units_not_utf8_bytes ... ok
test jcs_preserves_unicode_prose_without_normalization ... ok
test qw_canon_fixture_decodes_canonicalizes_and_matches_golden_sha256 ... ok
test source_order_invariance_preserves_canonical_bytes_and_fingerprint ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests wesley_cli_canon

running 1 test
test src/lib.rs - (line 8) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s

all doctests ran in 0.39s; merged doctests compilation took 0.02s
exit=0
```

</details>

_Listing 3. The acceptance command at `36822211`. The archive has 18 files; 12 + 4 tests and 1 documentation example pass._

### What is not covered

No automated test was added, so there is no separate red commit: the red evidence is the acceptance command run by hand at the unfixed revision, as the issue's test plan names it. Nothing in CI builds tests from a packaged crate, so a later `include_str!` that leaves the crate directory would not be caught. Cargo also prints `warning: ignoring test repository_schema ...` each time it packages this crate; that is the exclusion working, and the release tooling reads only the exit status.

`cargo xtask preflight` passed locally at `36822211` (exit status 0), and the pre-push hook ran it again before the push.

