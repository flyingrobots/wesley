# Security

## Reporting a vulnerability

Email <security@flyingrobots.dev>. Please do not open a public issue for a vulnerability.

Include what you found, how to reproduce it, the version or commit, and what an attacker could do with it. You will get an acknowledgement, and a fix or a decision will be coordinated with you before anything is made public.

## Supported versions

Wesley is pre-1.0. Security fixes are made on `main` and released as the next version. Older versions are not patched.

## What Wesley does with its input

The Rust library crates do no I/O. They take SDL, operations, and manifests as strings and return the IR, reports, or generated source as values. They do not open files, use the network, or start processes.

The `wesley` CLI is the part that touches the system. It reads the paths you give it and writes generated source to the path you give it. With `schema diff --against <rev>` it also runs `git rev-parse` and `git show` in the schema's repository to read the old schema. It does not use the network.

The CLI writes a JSON Lines receipt in both default and human mode. It first tries `.parley-vous/receipts/` under the initial working directory. A receipt can contain arguments, local paths, diagnostics and schema data from command results. Inspect it before sharing excerpts. The [CLI guide](crates/wesley-bin/README.md#command-output-and-receipts) describes fallback storage and retention.

Both treat all input as data: nothing executes the schema or runs the code that is generated. Treat generated code as you would any code you did not write: review it before you ship it.

## How the repository is checked

- Pull requests and pushes to `main` run `cargo deny` on the locked workspace and `cargo audit` on the root lockfile. The checks cover known vulnerabilities, yanked packages, licenses and package sources. [CI](docs/ci.md) gives the commands.
- `cargo xtask release-guard` also runs `cargo audit` before tagging or publishing.
- Dependency Review fails a pull request that adds a dependency with a known vulnerability of high severity or worse.
- CodeQL checks pull requests, main pushes and scheduled runs. OpenSSF Scorecard runs weekly and on request.
- Workflow actions are pinned to commit SHAs.
