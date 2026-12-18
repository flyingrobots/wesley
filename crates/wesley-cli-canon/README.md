# `wesley-cli-canon`

Wire model, strict JSON decoder, semantic validator, RFC 8785 JCS canonicalizer, and domain-separated SHA-256 fingerprint for `wesley.cli.canon/v1` (RFC 0001 §5).

## Wire keys (`wesley.cli.canon/v1`)

The Draft 2020-12 JSON Schema is [`schemas/wesley-cli-canon-v1.schema.json`](https://github.com/flyingrobots/wesley/blob/main/schemas/wesley-cli-canon-v1.schema.json) in the Wesley repository. It is not part of the packaged crate. Top-level keys:

- `format`: `"wesley.cli.canon/v1"`
- `profile`: `"cli/v1"`
- `tool`: `{ name, version, intent, description? }`
- `commands`: array sorted by dotted `id` (`id`, `path`, `argsType`, `intent`, `description?`, `idempotent`, `network`, `positionals`, `flags`, `exclusiveGroups`, `emits`)
- `results`: array sorted by `id` (`id`, `version`, `rootType`)
- `types`: reachable `ENUM` and `OBJECT` definitions sorted by `name`

## Digest vector (`qw`)

- Input fixture: `tests/fixtures/qw.canon.json`, with its digest in `tests/fixtures/qw.canon.sha256`. Both are in the packaged crate.
- Canonical bytes: 2,433 bytes (RFC 8785 JCS, UTF-8, no BOM, no trailing LF)
- Fingerprint (`SHA256(UTF8("wesley.cli.canon/v1") || 0x00 || canonical_bytes)`):
  `81fcf1aa604d9161234cfe4e9e90e575e4ed69b3c770e7f7234785e75da70c5c`
