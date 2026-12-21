---
title: Bind schemas to targets in ProjectManifest
subtitle: Per-schema target selection and external-target execution handshake
summary: Specifies backward-compatible ProjectManifest additions for per-schema target binding, rejects in-file comment hints for v1, and defines the wesley-target-v1 execution handshake.
type: decision
status: accepted
visibility: public
authors: [James Ross]
created: 2026-12-21T04:30:00Z
updated: 2026-12-21T04:30:00Z
related:
  - ../architecture.md
  - ../../schemas/wesley-target-descriptor-v1.schema.json
  - ../../schemas/wesley-target-request-v1.schema.json
  - ../../schemas/wesley-target-response-v1.schema.json
  - ../../schemas/wesley-target-artifact-manifest-v1.schema.json
  - ../../schemas/wesley-target-diagnostic-v1.schema.json
---

# ADR 0005 — Bind schemas to targets in ProjectManifest

**Status:** Accepted design (`flyingrobots/wesley#1201`). Implementation is tracked in `#1202`, `#1203`, `#1204`, `#1206`, `#1207`, `#1208`, and `#453`.

## Context

`wesley-core` already parses and validates `wesley.project-manifest/v1` (`wesley.config.json`, `wesley.config.yaml`, `wesley.config.yml`, `.wesley/config.json`), and `schemas/` already defines the five external-target process contracts (`wesley-target-{descriptor,request,response,artifact-manifest,diagnostic}-v1.schema.json`). However, two wiring gaps block multi-schema, multi-target projects:

1. `ProjectManifest` declares `schemaPaths` and `targets`, but has no per-schema binding from a schema entry to the target(s) that compile it, and no field linking a manifest target to a `wesley.target-descriptor/v1` file.
2. `wesley target verify` validates descriptors statically, but the end-to-end execution handshake connecting `ProjectManifest`, descriptor validation, `wesley.target-request/v1`, `wesley.target-response/v1`, `wesley.target-artifact-manifest/v1`, and `wesley.target-diagnostic/v1` across `wesley target run` and `wesley build` is not yet specified.

Multi-schema repositories (for example, `schema/db.graphql` bound to `sqlite` and `schema/messages.graphql` bound to `parley-vous`) need one domain-free manifest that declares all bindings without breaking existing `wesley.project-manifest/v1` files or leaking target semantics into GraphQL SDL.

## Decision

### 1. Backward-compatible `ProjectManifest` additions (`wesley.project-manifest/v1`)

Extend `wesley.project-manifest/v1` in place with two optional fields. Neither field changes `apiVersion` or breaks existing manifests.

#### `schemaPaths[].targets`

Add an optional `targets` array of target names to the detailed object form of `schemaPaths` (`DetailedSchemaPathConfig`):

- **Type:** `Option<Vec<String>>` (`targets` in JSON/YAML; omitted when `None`).
- **Omitted (`None`) or compact string form (`"schema/db.graphql"`):** inherits the manifest's `default: true` target (at most one `default: true` target may be declared in `manifest.targets`, preserving the existing invariant). If no target has `default: true`, the schema resolves to an empty target list `[]`.
- **Explicit empty array (`"targets": []`):** explicitly binds the schema to zero targets; it does **not** fall back to `default: true`.
- **Explicit non-empty array (`"targets": ["sqlite"]`):** binds the schema to the named targets in declared order.

#### `targets[].descriptor`

Add an optional `descriptor` path to `ManifestTargetConfig`:

- **Type:** `Option<String>` (`descriptor` in JSON/YAML; omitted when `None`).
- **Resolution base:** resolved relative to the **directory containing the manifest file** (not CWD).
- **Pure validation in `wesley-core` (no filesystem I/O):** when present, `descriptor` must be a non-empty, relative, path-safe string: no leading `/` or drive prefix, no `..` traversal components, no `\`, `:`, or NUL (`\0`) characters, and at least one normal path component.
- **Filesystem and schema validation in `wesley-bin`:** `wesley config validate`, `wesley target run`, and `wesley build` load the resolved file, run `validate_external_target_descriptor`, and verify `descriptor.name == target.name`.
- **Path-safety invariant preserved:** `descriptor.command.program` inside the descriptor file remains strictly **descriptor-relative** (resolved against the descriptor file's parent directory, never the manifest directory or CWD). `validate_external_target_descriptor` continues to reject bare program names (`target.command.program_bare`) and traversal/absolute paths (`target.command.program_unsafe`).

#### Validation rules for `schemaPaths[].targets`, `exclusiveGroup`, and `conflictsWith`

1. Every name in `schemaPaths[].targets` must be non-blank, unique within that schema's `targets` list, and match a declared `manifest.targets[].name`. Unknown or duplicate target references fail manifest validation.
2. `default: true` remains restricted to at most one target in `manifest.targets`.
3. `exclusiveGroup` and `conflictsWith` are enforced **per resolved schema target set** whenever any `schemaPaths` entry specifies `targets` (allowing, for example, `schema/a.graphql -> ["rust"]` and `schema/b.graphql -> ["typescript"]` even when both targets share an `exclusiveGroup`). When no `schemaPaths` entry specifies `targets`, the existing manifest-wide `exclusiveGroup` and `conflictsWith` check remains in force for full backward compatibility.

#### Concrete examples

**JSON (`wesley.config.json`):**

```json
{
  "apiVersion": "wesley.project-manifest/v1",
  "schemaPaths": [
    {
      "id": "db",
      "path": "schema/db.graphql",
      "targets": ["sqlite"]
    },
    {
      "id": "messages",
      "path": "schema/messages.graphql",
      "targets": ["parley-vous"]
    },
    "schema/shared.graphql"
  ],
  "targets": [
    {
      "name": "sqlite",
      "descriptor": "targets/sqlite/target.json",
      "outputDir": "generated/sqlite",
      "default": true
    },
    {
      "name": "parley-vous",
      "descriptor": "targets/parley-vous/target.json",
      "outputDir": "generated/messages"
    }
  ]
}
```

In this manifest:

- `db` resolves to `["sqlite"]` (explicit).
- `messages` resolves to `["parley-vous"]` (explicit).
- `shared` (compact string form, `targets` omitted) falls back to `["sqlite"]` (`default: true`).

**YAML (`wesley.config.yaml`):**

```yaml
apiVersion: wesley.project-manifest/v1
schemaPaths:
  - id: db
    path: schema/db.graphql
    targets:
      - sqlite
  - id: messages
    path: schema/messages.graphql
    targets:
      - parley-vous
  - schema/shared.graphql
targets:
  - name: sqlite
    descriptor: targets/sqlite/target.json
    outputDir: generated/sqlite
    default: true
  - name: parley-vous
    descriptor: targets/parley-vous/target.json
    outputDir: generated/messages
```

---

### 2. In-file target hints: REJECTED for v1

**Decision:** Reject both undeclared `@wesley(...)` directives and CLI-layer comment hints (such as `# wesley:target sqlite`) in v1. `ProjectManifest` is the single declarative authority for schema-to-target bindings.

**Rationale:**

1. **Why undeclared `@wesley(...)` directives are rejected:** Under [docs/architecture.md](../architecture.md), `wesley-core` rejects any undeclared directive outside GraphQL built-ins and the reserved `wes_`/`wesley_` namespace, and attaches no domain, runtime, or build semantics to directives. Writing target routing into SDL would couple domain schemas to build topology, alter lowered IR and `schema_id` (`compute_registry_hash`) whenever target wiring changes, and conflict with compiling one schema across multiple targets.
2. **Why CLI-layer comment hints are rejected:**
   - **Single source of truth:** Upward manifest discovery (`wesley.config.json`, `wesley.config.yaml`, `wesley.config.yml`, `.wesley/config.json`) already supports zero-flag workflows (`wesley build`, `wesley config inspect`, `wesley schema hash`).
   - **No split-brain precedence:** Comment hints introduce a second configuration channel that diverges from `ProjectManifest`, complicates `wesley config inspect` / `changed-schemas` / `build --check`, and relies on GraphQL comments that formatters or `wesley normalize-sdl` do not preserve as semantic data.
   - **Explicit single-file escape hatch:** Zero-config single-file runs are handled directly via CLI flags: `wesley target run <descriptor> --schema <path>`.
3. **Reversibility:** Keeping v1 free of comment hints avoids premature compatibility lock-in; a future ADR can add them if concrete workflows show that `ProjectManifest` + CLI flags are insufficient.

---

### 3. End-to-end execution handshake (`wesley-target-*-v1`)

This handshake governs `wesley target run` (`#1202`/`#1206`), `wesley build` (`#1204`), and `wesley build --check` (`#1208`), and aligns with the external target SDK and conformance kit (`#453`).

#### Separation of verification and execution

- **Descriptor verification (`wesley target verify <descriptor>`):** static validation of `wesley.target-descriptor/v1` only. Never spawns a child process.
- **Target execution (`wesley target run` / `wesley build`):** always runs full descriptor validation before spawning any child process.

#### Five-stage execution lifecycle

| Stage                             | Contract schema                                                                                                                                                                                                                                                                                                | Owner & fail-closed checks                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1. Descriptor validation          | [wesley-target-descriptor-v1.schema.json](../../schemas/wesley-target-descriptor-v1.schema.json)                                                                                                                                                                                                               | Host validates `apiVersion`, path-safe `name`, `protocol` (`external-process` / `wesley.target-process/v1`), descriptor-relative `command.program` (`target.command.program_bare` / `target.command.program_unsafe`), NUL-free `command.args`, `execution.timeoutMs` (`1..=300000`), required capabilities (`wesley.l1-ir/v1` input, `wesley.target-artifact-manifest/v1` output, `requiresNetwork: false`, `requiresAmbientFilesystem: false`), and workspace-relative `outputs.defaultOutDir`. When invoked from `ProjectManifest`, `descriptor.name` must equal `target.name`.                                                                                                                      |
| 2. Request construction           | [wesley-target-request-v1.schema.json](../../schemas/wesley-target-request-v1.schema.json)                                                                                                                                                                                                                     | Host lowers SDL via `wesley-core` (`lower_schema_sdl`, `compute_registry_hash`, `list_schema_operations_sdl`) and builds the request with `requestId`, `workspaceRoot`, `schema.{id, path, hash}`, `ir.{apiVersion: "wesley.l1-ir/v1", json}`, `operations.{apiVersion: "wesley.schema-operations/v1", items}`, `target.{name, module?, outputDir}`, and `capabilityContext.{network: "denied", ambientFilesystem: "denied", allowedOutputDirs: [outputDir], stagingOutputRoot}`. `outputDir` precedence: CLI `--out-dir` > manifest `targets[].outputDir` > descriptor `outputs.defaultOutDir`.                                                                                                       |
| 3. Process invocation             | `wesley.target-process/v1`                                                                                                                                                                                                                                                                                     | Host resolves `command.program` relative to the **descriptor's parent directory**, spawns with `command.args` and `cwd = workspaceRoot`, writes the `wesley.target-request/v1` JSON document to child `stdin`, closes `stdin`, and enforces `execution.timeoutMs`. Timeout expiry kills the child and emits a structured error diagnostic; non-zero exit fails closed.                                                                                                                                                                                                                                                                                                                                 |
| 4. Response & artifact validation | [wesley-target-response-v1.schema.json](../../schemas/wesley-target-response-v1.schema.json), [wesley-target-artifact-manifest-v1.schema.json](../../schemas/wesley-target-artifact-manifest-v1.schema.json), [wesley-target-diagnostic-v1.schema.json](../../schemas/wesley-target-diagnostic-v1.schema.json) | Host parses child `stdout` strictly (`additionalProperties: false`), checks `apiVersion == "wesley.target-response/v1"` and `response.requestId == request.requestId`, and validates every diagnostic entry. If `status == "error"`, nothing is published and the host exits non-zero. If `status == "ok"`, `artifacts` must be present; host rejects duplicate `artifact.path` entries (even when `kind`/`sha256` differ), rejects any path that is not workspace-relative or escapes `capabilityContext.allowedOutputDirs`, verifies each file exists as a regular file inside `stagingOutputRoot` (rejecting symlinks escaping staging), and verifies its SHA-256 digest matches `artifact.sha256`. |
| 5. Publication / drift check      | Workspace output tree                                                                                                                                                                                                                                                                                          | **`wesley target run`:** publishes validated staged artifacts to `workspaceRoot/<artifact.path>`. **`wesley build`:** resolves all `(schema, target)` pairs in deterministic manifest order, verifies zero cross-target output path collisions across the whole build, and publishes only when every selected target succeeds. **`wesley build --check`:** runs stages 1–4 into staging without mutating the workspace, compares staged bytes against on-disk files, and exits non-zero reporting missing or modified paths on drift.                                                                                                                                                                  |

_Table 1. End-to-end `wesley-target-v1` execution handshake and fail-closed invariants._

#### Alignment with `#453` (External Target SDK & Conformance Kit)

Every fail-closed boundary in Table 1 maps directly to the conformance matrix in `#453`: deterministic output digests, malformed JSON responses, unsupported `apiVersion`/protocol versions, missing or denied capabilities, non-zero exit codes, timeout expiry, and path-safety violations (bare commands, traversal, symlink escape, out-of-scope artifact paths, and duplicate artifact paths). Examples in Wesley remain domain-empty; product-specific targets live in their owning repositories and bind through `targets[].descriptor`.

## Consequences

- **Positive:** Multi-schema projects declare all schema-to-target bindings in one existing `wesley.project-manifest/v1` file; existing manifests remain 100% valid; `wesley-core` remains domain-free and free of filesystem I/O; `validate_external_target_descriptor` path-safety invariants remain intact; downstream tasks (`#1202`, `#1203`, `#1204`, `#1206`, `#1207`, `#1208`, `#453`) share one frozen contract.
- **Costs:** Users running an external target on a single ad-hoc schema without a manifest must pass `--schema` explicitly to `wesley target run` instead of relying on an in-file comment.
- **Follow-on work:**
  - `#1202`: Implement `wesley.target-request/v1`, `wesley.target-response/v1`, `wesley.target-artifact-manifest/v1`, and `wesley.target-diagnostic/v1` codecs and validators.
  - `#1203`: Add `schemaPaths[].targets` and `targets[].descriptor` to `ProjectManifest` in `wesley-core`.
  - `#1206`: Implement `wesley target run` process execution and timeout enforcement.
  - `#1207`: Expose descriptor validation and resolved `(schema, targets, descriptor)` matrices in `wesley config validate` and `wesley config inspect`.
  - `#1204` & `#1208`: Implement `wesley build` orchestration, collision detection, and `--check` drift verification.
