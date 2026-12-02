<!-- markdownlint-disable MD041 -->

## Linked issue

Fixes #871

## Kind of change

- [x] Bug fix: adds a test that was observed red on the unfixed code

## Problem

An SDL parse error named neither the file, the line, nor the column. Apollo’s byte index was already converted into `WesleyError::ParseError { line: Some(..), column: Some(..) }`, but `Display` was `Parse error: {message}`, and the CLI printed that string.

Reproduction from the issue (`probe.graphql` missing a colon on line 7):

```text
$ wesley emit typescript --schema probe.graphql --out probe.ts
Parse error: expected a type
```

## Invariant affected

Invalid `--schema` input must tell the author where to look: path, line, and column.

## Approach

1. `WesleyError::ParseError` `Display` is `{line}:{column}: {message}` when both are present (still `Parse error: {message}` without a location).
2. The CLI wraps core errors from every command that reads a schema path so stderr is `path:line:column: message`.
3. `schema diff` lowers each side with its own path so a bad `--old`/`--new` names the right file.

## Alternatives rejected

Threading a filesystem path into `lower_schema_sdl` would couple the pure SDL API to I/O. Formatting location only in the CLI would leave library callers without it in `Display`.

## Failure modes

- Parse errors without line/column keep the old `Parse error:` prefix.
- Non-parse core errors at a schema path print `path: {error}`.

## Tests added

- Core unit tests: Display with and without location; Apollo location for the missing-colon fixture equals `7:5` and appears in `Display`.
- CLI test: normalize-sdl, schema lower/hash/operations/diff, all emit commands, and operation selections report `probe.graphql:7:5:` on the issue reproduction (observed red before the Display/CLI fix).

## Format and API compatibility

- Textual `Display` of located `ParseError` values changes (no `Parse error:` prefix; includes `line:column:`).
- `WesleyDiagnostic` / serialized `WesleyError` fields are unchanged; `line` and `column` were already present for JSON consumers.

## Determinism implications

None. Location is derived from the SDL byte index as before.

## Security implications

None.

## Checklist

- [x] One purpose, and small enough to review rigorously
- [ ] `cargo xtask preflight` passes (focused `cargo test` / `clippy -D warnings` run on the touched crates)
- [x] `cargo xtask legacy-preflight` passes, if `packages/` or the lockfile changed (N/A)
- [x] No file over a limit in `docs/rust-standard.md` grew, and no ledger count rose
- [x] The page that describes changed behavior is updated, and `CHANGELOG.md` has an entry
- [x] No widened permissions or secrets in workflows
- [x] Follow-on work is filed as issues

Merged with a merge commit. No rebase, no squash.

Fork PR: https://github.com/Beehtrix/wesley/pull/1
