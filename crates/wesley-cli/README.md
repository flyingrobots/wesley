# wesley-cli

Installs `wesley`, the command-line front end of [Wesley](https://github.com/flyingrobots/wesley#readme), a
compiler for GraphQL schemas.

```bash
cargo install --locked wesley-cli --version 0.4.0-alpha.1
wesley doctor --human
```

```bash
wesley schema hash --schema shop.graphql
wesley schema diff --old shop.graphql --new shop-v2.graphql --exit-code
wesley emit rust --schema shop.graphql --out shop.rs
wesley emit typescript --schema shop.graphql --out shop.ts
```

`wesley --help` lists every command. The
[getting-started guide](https://github.com/flyingrobots/wesley/blob/main/docs/getting-started.md) walks through
them, and the [CLI reference](https://github.com/flyingrobots/wesley/blob/main/docs/cli.md) is the help output in
full.

## Command output and receipts

Version 0.4.0-alpha.1 changes the default output of every command, including
help and version. Wesley writes Parley-vous v0.3 JSON Lines. Use
`--human` or `--humanize` for an interactive account. The older `--json`
option selects a command payload where supported. In the default mode that
payload is still inside a result record.

Run `wesley --schema` to discover commands, side effects and versioned message
schemas. Run `wesley schema lower --help` to discover that individual route.
`--schema FILE` on compiler commands still selects the SDL file.

The first stdout record identifies the run and its reserved receipt. Results
follow on stdout. Diagnostics go to stderr. The terminal stdout record names
the receipt and exit status. Each copy of an event shares its run, time and
sequence number. Gaps on stdout are expected because diagnostics and
receipt-only events also take sequence numbers.

A command error exits 2. An unavailable receipt or invalid non-UTF-8 argument
at startup exits 3, with one diagnostic and no bootstrap. Wesley checks command
options after bootstrap, so invalid command usage produces a failed receipt.
A stream or receipt write failure exits 4. The diff command's requested
breaking-change indication exits 1. Hard crashes and signal termination may
leave a partial stream and receipt.

The receipt records the arguments, working directory, command, effects,
input digests and terminal status. Wesley reserves a new file under
`.parley-vous/receipts/` in the initial working directory and creates an
ignore file there. If the location is unusable or an existing ignore rule
could expose receipts, it uses the per-worktree state directory under
`$XDG_STATE_HOME/parley-vous` or `~/.local/state/parley-vous`. Receipts
remain until you delete them. Receipts may contain schema contents,
local paths and diagnostics. The receipt provides a run record and does
not establish replay equivalence. Wesley omits the optional invocation digest.

### Raw IR for external targets

The IR format is independent of the stdout envelope. A generator that
previously redirected `schema lower --json` into an IR file must extract the
result before passing the file to its target. From the Wesley checkout, install the reader dependencies with
`pnpm install --frozen-lockfile`. This
example runs the compiler, checks its exit status, validates the bootstrap, result and terminal records against the schemas the CLI advertises, verifies that all records belong to the same complete successful run, and writes
the result value only after those checks succeed.

```sh
tmp=$(mktemp ./ir.json.XXXXXX) &&
  node scripts/wesley-result.mjs wesley wesley.schema_lower.result \
    schema lower --schema schema.graphql > "$tmp" &&
  mv "$tmp" ir.json
```

An external Rust target can then parse `ir.json` with `wesley-ir`. For
example, `wesley-parley-vous json-schema --ir ir.json --out out/schemas`
takes the extracted document. Its existing pinned compiler can keep its
original invocation. Change the invocation when updating that pin.

The common message schemas are distributed with the CLI, from the
[Parley-vous specification at 31b6b63](https://github.com/flyingrobots/parley-vous/blob/31b6b6366a3c0ff612816aab02cbf1c19ca3da7e/spec/parley-vous-v0.3.md).

## Reading a diagnostic

A located parse error such as `probe.graphql:7:5: expected a type` appears in the structured diagnostic’s `problem` on stderr. Human mode prints that message directly. For a schema
read from Git, the prefix is the revision and the repository-relative path.
For example, `git show HEAD:schemas/shop.graphql` opens the blob identified by
`HEAD:schemas/shop.graphql:7:5:`, even from a nested working directory.

With `operation selections`, an undefined declared root or nested field return
type names the schema file. An unknown selected field, fragment or malformed
operation names the operation file. The separate `operation directive-args`
command can report coordinates without adding a filename.

The crate is called `wesley-cli` because `wesley` was already taken on
crates.io. The binary it installs is `wesley`.

Wesley is pre-1.0. Commands and output may change between releases. Apache-2.0.
