//! The help text each command prints. `docs/cli.md` is generated from it, and
//! the CLI's tests hold it to what the option parser accepts.

pub(crate) fn print_help() -> &'static str {
    "\
Wesley native CLI

Usage:
  wesley <command> [options]

Commands:
  normalize-sdl            Print the Rust-core normalized SDL view
  doctor                   Run Rust-native health checks
  build                    Compile project schemas across bound targets
  config validate          Validate a Wesley project manifest
  config inspect           Print resolved manifest schema paths and targets
  config changed-schemas   Select schema sets affected by changed files
  target verify            Validate an external target descriptor
  target run               Execute an external target descriptor
  schema lower              Lower GraphQL SDL to Wesley L1 IR JSON
  schema hash               Print the Wesley L1 registry hash for GraphQL SDL
  schema operations         List Query/Mutation/Subscription root operations
  schema diff               Compare GraphQL SDL states as Wesley L1 IR
  emit toml                 Write a closed JSON Schema and a TOML starter
  emit rust                 Emit Rust models and operation bindings from GraphQL SDL
  emit typescript           Emit TypeScript declarations and operation bindings from GraphQL SDL
  emit le-binary-typescript Emit TypeScript LE binary codecs from GraphQL SDL
  emit le-binary-rust       Emit Rust LE binary codecs from GraphQL SDL
  operation selections      Resolve selected operation fields
  operation directive-args  Extract operation directive arguments as JSON
  version                   Print the native CLI version

Options:
  -h, --help     Show help
  -V, --version  Show version
  --schema       Describe all commands and output schemas
  --human        Print prose (alias --humanize)"
}

pub(crate) fn print_doctor_help() -> &'static str {
    "\
Wesley native doctor

Rust-native health checks only. This command does not inspect legacy Node,
pnpm, config modules, or plugin packages.

Usage:
  wesley doctor [--json]
  wesley doctor [--format text|json]

Options:
  --json                 Emit JSON output
  --format text|json     Output format"
}

pub(crate) fn print_build_help() -> &'static str {
    "\
Wesley multi-schema build

Resolves a Wesley project manifest, lowers each selected schema once, executes
bound built-in emitters and external targets, checks for cross-target output
path collisions, and publishes artifacts with prevalidated, per-file atomic
writes (or verifies on-disk artifacts without writing when --check is set).

Usage:
  wesley build [--check] [--config <path>] [--schema <id-or-path>] [--target <name>] [--json]

Options:
  --check                     Verify on-disk artifacts match staged output without writing
  --config <path>             Manifest path; defaults to upward discovery
  -s, --schema <id-or-path>   Filter by schema id or path; may be passed more than once
  --target <name>             Filter by declared target name; may be passed more than once
  --json                      Emit JSON output"
}

pub(crate) fn print_config_help() -> &'static str {
    "\
Wesley project manifest commands

Manifest files are domain-free JSON or YAML documents. The CLI discovers
wesley.config.json, wesley.config.yaml, wesley.config.yml, or
.wesley/config.json by walking upward from the current directory when --config
is omitted. Paths inside a manifest resolve from the manifest's directory.

Usage:
  wesley config validate [--config <path>] [--json]
  wesley config inspect [--config <path>] [--json]
  wesley config changed-schemas [--config <path>] [--changed <path> ...] [--changed-file <path>] [--json]

Options:
  --config <path>        Manifest path; defaults to upward discovery
  --changed <path>       Changed file path; may be passed more than once
  --changed-file <path>  Newline-delimited changed file list
  --json                 Emit JSON output"
}

pub(crate) fn print_target_help() -> &'static str {
    "\
Wesley target commands

External target commands validate descriptors and execute external target
processes without assigning product or runtime meaning to Wesley core.

Usage:
  wesley target verify <descriptor> [--json]
  wesley target run <descriptor> --schema <path> [--out-dir <dir>] [--json]

Options:
  -s, --schema <path>  GraphQL SDL file
  --out-dir <dir>      Workspace-relative output directory (alias --out)
  --json               Emit JSON output"
}

pub(crate) fn print_normalize_sdl_help() -> &'static str {
    "\
Wesley SDL normalizer

Usage:
  wesley normalize-sdl --schema <path> [--hash]

Options:
  -s, --schema <path>  GraphQL SDL file, or - for stdin; pass only once
  --hash               Print the SHA-256 of the normalized SDL"
}

pub(crate) fn print_schema_help() -> &'static str {
    "\
Wesley schema commands

lower, hash, and operations take the schema from --schema. Without it they read
the project manifest, named by --config or found by walking upward from the
current directory, and use its schema path; a manifest that lists more than one
needs --schema.

Usage:
  wesley schema lower --schema <path> [--json]
  wesley schema lower [--config <path>] [--json]
  wesley schema hash --schema <path> [--json]
  wesley schema hash [--config <path>] [--json]
  wesley schema operations --schema <path> [--json]
  wesley schema operations [--config <path>] [--json]
  wesley schema diff --old <path> --new <path> [--format text|json|summary] [--profile graphql|json-wire] [--check-version --version-directive <name>] [--breaking-only] [--exit-code]
  wesley schema diff --schema <path> --against <rev> [--format text|json|summary] [--profile graphql|json-wire] [--check-version --version-directive <name>] [--breaking-only] [--exit-code]

Options:
  -s, --schema <path>  GraphQL SDL file, or - for stdin (lower, hash, operations); pass only once
  --config <path>      Project manifest that names the schema; defaults to upward discovery
  --old <path>         Old/base GraphQL SDL file
  --new <path>         New/target GraphQL SDL file
  --against <rev>      Git revision that provides the old schema state
  --base <rev>         Alias for --against
  --format <format>    diff output format: text, json, or summary
  --profile <profile>  diff compatibility profile: graphql (default) or json-wire
  --check-version      diff: verify per-root-type declared versions against required SemVer bumps
  --version-directive <name>  diff: directive name (with or without @) carrying each root type's version
  --breaking-only      diff: report only breaking changes
  --exit-code          diff: exit 1 when the change is breaking
  --json               Emit JSON output"
}

pub(crate) fn print_emit_help() -> &'static str {
    "\
Wesley emit commands

Emits model declarations and root operation bindings when the schema declares
Query, Mutation, or Subscription fields.

Usage:
  wesley emit toml --schema <path> --root <type> --out <new-directory>
  wesley emit rust --schema <path> --out <path> [--metadata-out <path>]
  wesley emit typescript --schema <path> --out <path> [--metadata-out <path>]
  wesley emit le-binary-typescript --schema <path> --out <path> [--metadata-out <path>] [--codec-import <path>]
  wesley emit le-binary-rust --schema <path> --out <path> [--metadata-out <path>] [--codec-import <path>]

Options:
  -s, --schema <path>    GraphQL SDL file, or - for stdin; pass only once
  --out <path>           Output file, or a new directory for TOML
  --root <type>          Exact object or input object name (TOML only)
  --metadata-out <path>  Deterministic metadata JSON sidecar
  --codec-import <path>  Module specifier for Writer/Reader/CodecError (le-binary-* only)"
}

pub(crate) fn print_operation_help() -> &'static str {
    "\
Wesley operation commands

Usage:
  wesley operation selections --operation <path> [--schema <path>] [--json]
  wesley operation directive-args --operation <path> --directive <name> [--json]

Options:
  -o, --operation <path>  GraphQL operation file
  -s, --schema <path>     Optional GraphQL schema SDL file, or - for stdin; pass at most once
  -d, --directive <name>  Directive name, without or with @
  --json                  Emit JSON output"
}
