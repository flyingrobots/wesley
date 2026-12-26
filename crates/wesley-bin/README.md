# wesley-bin

> [!IMPORTANT]
> The `wesley-bin` crate is the Wesley compiler and installs the `wesley` executable. Releases up to `0.4.0-alpha.2` published it as `wesley-cli`. With its first crates.io release, [Wesley CLI](https://github.com/flyingrobots/wesley-cli) will take over the `wesley-cli` name. That is a separate Wesley extension that compiles command-line parsers: TypeScript today, with other languages planned.

The `wesley-bin` package (`0.4.0`) installs `wesley`, the command-line compiler for GraphQL schema definition language (SDL). Use Rust 1.88 or newer to install from source or crates.io.

```bash
cargo install --locked wesley-bin --version 0.4.0
wesley doctor --human
```

_Listing 1. Install the pinned prerelease and print its diagnostic report in human-readable form._

If you already have an older `wesley-cli` install, run `cargo uninstall wesley-cli` first (or pass `--force` to `cargo install`) so Cargo can replace the existing `wesley` binary.

In a writable working directory, create a schema, then hash it and generate models with the built-in emitters.

```bash
printf '%s\n' 'type Product { id: ID! } type Query { product: Product }' > shop.graphql
wesley schema hash --schema shop.graphql --human
wesley emit rust --schema shop.graphql --out shop.rs
wesley emit typescript --schema shop.graphql --out shop.ts
```

_Listing 2. The hash identifies the schema IR, and the two built-in emitters write Rust and TypeScript files._

Use a separate file for `--metadata-out`. Symbolic links and other path aliases can refer to the same destination as `--out`. Wesley preserves an existing artifact when it detects a collision before installing the generated output. If the alias resolves after the artifact is installed, Wesley keeps the generated output and skips the metadata write. Wesley refuses the write if it cannot verify that two names for a multiply linked file refer to distinct entries. If the operating system cannot supply the entry names, use the exact names in directories Wesley can list.

To compare schema revisions, save the revised SDL as `shop-v2.graphql` and run `wesley schema diff --old shop.graphql --new shop-v2.graphql --exit-code`. External targets have separate executables and descriptors.

`wesley --help` lists every command. The [getting-started guide](https://github.com/flyingrobots/wesley/blob/main/docs/getting-started.md) walks through the core workflow. The [CLI reference](https://github.com/flyingrobots/wesley/blob/main/docs/cli.md) collects the human help listings.

## Command output and receipts

Wesley 0.4.0 emits machine-readable output by default, including for help and version. Wesley writes Parley-vous v0.3 JSON Lines. Use `--human` or `--humanize` for an interactive account. The older `--json` option selects a command payload where supported. In the default mode that payload is still inside a result record.

Run `wesley --schema` to discover commands, side effects and versioned message schemas. Run `wesley schema lower --help` to discover that individual route. `--schema FILE` on compiler commands still selects the SDL file.

The first stdout record identifies the run and its reserved receipt. Results follow on stdout. Diagnostics go to stderr. The terminal stdout record names the receipt and exit status. Each copy of an event shares its run, time and sequence number. Gaps on stdout are expected because diagnostics and receipt-only events also take sequence numbers.

A command error exits 2. An unavailable receipt or invalid non-UTF-8 argument at startup exits 3, with one diagnostic and no bootstrap. Wesley checks command options after bootstrap, so invalid command usage produces a failed receipt. A stream or receipt write failure exits 4. The diff command's requested breaking-change indication exits 1. Hard crashes and signal termination may leave a partial stream and receipt.

The receipt records the arguments, working directory, command, effects, input digests and terminal status. Wesley reserves a new file under `.parley-vous/receipts/` in the initial working directory and creates or checks `.parley-vous/.gitignore`. If the location is unusable or an existing ignore rule could expose receipts, it uses the per-worktree state directory under `$XDG_STATE_HOME/parley-vous` or `~/.local/state/parley-vous`. Receipts remain until you delete them. Receipts may contain schema contents, local paths and diagnostics. The receipt provides a run record and does not establish replay equivalence. Wesley omits the optional invocation digest.

### Raw IR for external targets

The IR format is independent of the stdout envelope. A generator that previously redirected `schema lower --json` into an IR file must extract the result before passing the file to its target. From the Wesley checkout, install the reader dependencies with `pnpm install --frozen-lockfile`. Use the schema from Listing 2 and run the following POSIX shell commands from the checkout with `shop.graphql` in the current directory. The example runs the compiler, checks its exit status, validates the bootstrap, result and terminal records against the schemas the CLI advertises, verifies that all records belong to the same complete successful run, and writes the result value only after those checks succeed.

```sh
tmp=$(mktemp ./ir.json.XXXXXX) &&
  node scripts/wesley-result.mjs wesley wesley.schema_lower.result \
    schema lower --schema shop.graphql > "$tmp" &&
  mv "$tmp" ir.json
```

_Listing 3. Publish the raw IR file only after the checkout’s stream reader validates the complete compiler run._

An external Rust target can then parse `ir.json` with `wesley-ir`. The [example external target](https://github.com/flyingrobots/wesley/tree/main/test/fixtures/external-targets/hello-wesley-target) includes a descriptor and a separate executable.

The common message schemas are distributed with the CLI, from the [Parley-vous specification at 31b6b63](https://github.com/flyingrobots/parley-vous/blob/31b6b6366a3c0ff612816aab02cbf1c19ca3da7e/spec/parley-vous-v0.3.md).

## Reading a diagnostic

A located parse error such as `probe.graphql:7:5: expected a type` appears in the structured diagnostic’s `problem` on stderr. Human mode prints that message directly. For a schema read from Git, the prefix is the revision and the repository-relative path. For example, `git show HEAD:schemas/shop.graphql` opens the blob identified by `HEAD:schemas/shop.graphql:7:5:`, even from a nested working directory.

With `operation selections`, an undefined declared root or nested field return type names the schema file. An unknown selected field, fragment or malformed operation names the operation file. The separate `operation directive-args` command can report coordinates without adding a filename.

Wesley is pre-1.0. Commands and output may change between releases. Apache-2.0.
