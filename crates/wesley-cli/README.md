# wesley-cli

Installs `wesley`, the command-line front end of [Wesley](https://github.com/flyingrobots/wesley#readme), a
compiler for GraphQL schemas.

```bash
cargo install wesley-cli --version 0.3.0-alpha.4
wesley doctor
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

## Reading a diagnostic

A located parse error such as `probe.graphql:7:5: expected a type` is text on
stderr, including when successful output was requested as JSON. For a schema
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
