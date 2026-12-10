# Checking declared versions in schema diffs

`wesley schema diff --check-version --version-directive <name>` reads each versioned root object type's directive, `@<name>(version: "MAJOR.MINOR.PATCH")`, and compares the version change with the SemVer bump the diff requires. `--directive <name>` is accepted as an alias of `--version-directive`.

- The version argument is `version` and must be a string. A directive with one string argument is read as its version. Versions must be strict `MAJOR.MINOR.PATCH`: no pre-release, no leading zeros.
- Every other argument of the directive stays in the comparison. Changing one of them, for example a wire name, counts as a change to the type's contract.
- Under `--check-version`, the printed diff leaves out the version argument, so a version bump by itself never prints as a breaking change.
- A kind change, such as an object becoming an interface or an input, and the deletion of a versioned root type require `major`. A deleted root type cannot declare a new version, so its check always fails.
- A change that only edits descriptions requires `patch` under both profiles.
- Exit status: the check exits 1 when a root type fails, even without `--exit-code`. With `--exit-code`, the diff also exits 1 for a breaking change.
- A directive with no readable version, or a version that is not strict SemVer, is reported as an error, and no verdict is given.

## emit

Run `wesley --human emit rust --help` to display this help in your terminal.

```text
Wesley emit commands

Emits model declarations and root operation bindings when the schema declares
Query, Mutation, or Subscription fields.

Usage:
  wesley emit rust --schema <path> --out <path> [--metadata-out <path>]
  wesley emit typescript --schema <path> --out <path> [--metadata-out <path>]
  wesley emit le-binary-typescript --schema <path> --out <path> [--metadata-out <path>] [--codec-import <path>]
  wesley emit le-binary-rust --schema <path> --out <path> [--metadata-out <path>] [--codec-import <path>]

Options:
  -s, --schema <path>    GraphQL SDL file, or - for stdin; pass only once
  --out <path>           Output file
  --metadata-out <path>  Deterministic metadata JSON sidecar
  --codec-import <path>  Module specifier for Writer/Reader/CodecError (le-binary-* only)
```

_Listing 7. Usage and options for `emit`._

## operation

Run `wesley --human operation selections --help` to display this help in your terminal.

```text
Wesley operation commands

Usage:
  wesley operation selections --operation <path> [--schema <path>] [--json]
  wesley operation directive-args --operation <path> --directive <name> [--json]

Options:
  -o, --operation <path>  GraphQL operation file
  -s, --schema <path>     Optional GraphQL schema SDL file, or - for stdin; pass at most once
  -d, --directive <name>  Directive name, without or with @
  --json                  Emit JSON output
```

_Listing 8. Usage and options for `operation`._

## Exit status

Commands exit 0 on success. A nonzero status signals failure or a command-specific outcome. For example, `wesley schema diff --exit-code` exits 1 when it detects a breaking change.

To refresh this page from a local build, run `node scripts/generate-cli-reference.mjs --wesley "$(cargo xtask built-cli)"` at the repository root.
