## Repairs verified

- **F-2 and R-2 · Historical locator repaired.** The renewed CLI prints the exact Git object expression it opened. The same fixture at `938f89fd` produced unusable labels from a nested directory and an absolute path. At `b36a94a`, `git show` resolved the printed locator in both cases and retrieved the expected malformed blob. [Replay transcript](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-2/evidence/case/replay.log)
- **F-3 and R-3 · Reported schema attribution repaired.** The reported undefined explicit query root now names the schema file. With a valid schema, a malformed operation still names the operation file, and a valid pair returns its selection. The formerly duplicated schema lowering in F-7 is gone from this path.
- **F-4 and R-4 · Formatting repaired.** All nine focused tests passed. The formatter and full native preflight passed on the reviewed head in the clean local environment. [Checks and replay directions](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-2/evidence/case/CHECKS.md)

## Repairs still required

### F-9 · The Apollo adapter grows beyond its standing limit

> “The correction is sound,” _said Holmes,_ “but this folio was overfull before those leaves were added.”

Wesley’s size ratchet forbids growth in an already oversized file. The Apollo adapter grows from 3,175 to 3,217 nonblank, non-line-comment lines against both the base and previous head. The PR checklist still says no oversized file grew.

**R-9.** Move enough selection-resolution code into an appropriately sized module for the adapter to finish at or below its recorded baseline. Preserve the public entry points and rerun preflight. [Changed resolver](https://github.com/flyingrobots/wesley/blob/b36a94a10563f2877f9f6d78717ddb788d19b7fa/crates/wesley-core/src/adapters/apollo.rs#L1189) · [Wesley’s size ratchet](https://github.com/flyingrobots/wesley/blob/b36a94a10563f2877f9f6d78717ddb788d19b7fa/docs/rust-standard.md#L549)

### F-10 · The historical-label test inherits Git signing policy

> “The trial depends upon the clerk’s private seal,” _said Moriarty._ “Another clerk cannot repeat it as written.”

With Git commit signing required and no working signer, the new regression test exits at fixture setup, before it reaches Wesley. It passes under the clean Git configuration used for preflight.

**R-10.** Include this in the maintainer-owned fixture cleanup. Isolate the temporary Git repository from inherited signing, location and setup configuration. Give the fixture an exclusively owned directory that cleans up after failed assertions. Verify the same test under the controlled signing policy as well as the ordinary configuration. [Fixture commit](https://github.com/flyingrobots/wesley/blob/b36a94a10563f2877f9f6d78717ddb788d19b7fa/crates/wesley-cli/tests/schema_parse_location.rs#L210) · [Signing control](https://github.com/flyingrobots/wesley/blob/baker-street/pr-900/round-2/evidence/case/CHECKS.md)

### F-11 · The public resolver’s error contract is incomplete

> _Watson opened the reference volume and found no account of the new entries._

The new exported fallible helper lacks the required `# Errors` section. The existing resolver keeps its signature, but for an undefined explicitly declared root, its underlying error changes from area `operation` to `schema`, with a different message. The PR’s compatibility section only describes the earlier parse display change.

**R-11.** In the maintainer-owned documentation and PR summary, record the new API’s error contract and this observable change. Keep the release wording and CLI directions specific about historical labels and the input cases actually checked. The previous test-summary and fixture-cleanup items remain with the maintainer.

The review verified the reported cases on macOS. It did not establish behavior for all invalid schema forms or measure the cost of schema lowering. This renewed case requires R-9, R-10 and R-11. The earlier maintainer-owned release wording, CLI guide, PR test summary, and fixture cleanup remain part of the merge requirements.
