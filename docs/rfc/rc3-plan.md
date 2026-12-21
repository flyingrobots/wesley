---
title: Wesley delivery plan for RC-3
subtitle: Generation integrity, collision diagnostics and TOML contracts
summary: Maps the fourteen proposed Wesley tasks to prerequisites, acceptance criteria and evidence.
type: decision
status: draft
visibility: public
audience: Wesley maintainers and downstream tool authors
authors: [OpenAI Codex]
created: 2026-12-20T15:37:00-08:00
updated: 2026-12-20T16:35:00-08:00
related: [../README.md, 0002-generation-integrity.md, 0003-domain-symbol-collisions.md, 0004-toml-contracts.md]
---

# Wesley delivery plan for RC-3

**Proposed acceptance criteria · 2026-12-20.**

Use the [RC-3 initiative](https://github.com/flyingrobots/wesley/issues/1195) for current tasks, blockers and scheduling. This table maps the stable IDs in the proposals to the evidence required at closure. Each workstream has its own adoption decision.

## 1. Delivery order

The proposed prerequisites explain which evidence each task needs. A dash means it needs no prior task. Consult the [generation](https://github.com/flyingrobots/wesley/issues/1189), [diagnostics](https://github.com/flyingrobots/wesley/issues/1190) and [TOML](https://github.com/flyingrobots/wesley/issues/1191) milestones for the live graph.

| ID   | Task                      | Depends on | Done when                                                                                                                                    |
| ---- | ------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| WG01 | Freeze generation inputs  | —          | Input vectors reproduce identical bytes in relocated trees and detect a change to emitter options alone, including when output bytes agree.  |
| WG02 | Classify ownership        | WG01       | Comparison fixtures cover every equality and absence class, reject an unowned destination and refuse a path escape before access.            |
| WG03 | Stage generation          | WG02       | A snapshot differential shows two clean outputs updated together and every prior byte preserved when the final destination has a local edit. |
| WG04 | Recover publication       | WG03       | A seeded fault log records restart at each replacement boundary, a fault during recovery and a stop on an intervening edit.                  |
| WG05 | Verify independently      | WG02       | A regeneration transcript reproduces the full inventory twice, detects joint output and manifest changes and shows the checkout unchanged.   |
| WG06 | Constrain overrides       | WG04, WG05 | An override receipt identifies one reviewed replacement and shows refusal of changed bytes or an unowned file.                               |
| WS01 | Build the Rust corpus     | —          | A reviewed corpus distinguishes a same-name wrapper from a true copy and labels a renamed duplicate missed by name matching.                 |
| WS02 | Expose coverage           | WS01       | A coverage report accounts for parsed and verified generated paths and shows incomplete coverage on parser failure.                          |
| WS03 | Check exceptions          | WS02       | An exception report shows suppression of an unchanged reviewed wrapper and rejects a changed declaration or invented reviewer.               |
| WS04 | Assess adoption           | WS03       | A decision memo includes a reproduced held-out report, error counts and evidence that a collision leaves ordinary generation unaffected.     |
| WT01 | Define TOML lowering      | —          | Lowering fixtures map treeDigest and an explicit Apache-2.0 enum and reject colliding overrides and recursion before publication.            |
| WT02 | Emit the TOML bundle      | WT01, WG05 | Reviewed schema and template goldens reproduce a valid starter twice and the schema rejects an unknown nested key.                           |
| WT03 | Compare TOML decoders     | WT02       | An independent differential matrix agrees on leap day and empty arrays and rejects February 31, native dates and out-of-range integers.      |
| WT04 | Pilot the vendor manifest | WT03       | A consumer report validates a complete synthetic entry and shows that a well-formed unapproved entry remains ineligible.                     |

_Table 1.1. Fourteen proposed tasks retain the original RC-3 dependencies and minimum acceptance evidence._

Attach each record to its task with the subject revision, implementation and input identities, command or procedure, environment, expected and observed results, exit status, effects, durable artifact location, reviewer and disposition. Include the counterexample and recovery procedure where applicable. A missing observation keeps the task open.

## 2. Workstream exits

Review each container only after its tasks and additional exit conditions are verified.

| Proposal                                          | Deliverable                                           | Adoption boundary                                                                                                                                                |
| ------------------------------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [WG · RFC 0002](0002-generation-integrity.md)     | Versioned manifest, verifier and recovery fixtures    | Bootstrap in a disposable tree, review collisions, keep a restorable prior set and demonstrate a consumer using published files alone.                           |
| [WS · RFC 0003](0003-domain-symbol-collisions.md) | Advisory report and measured Rust corpus              | Start WS02 with unknown ownership if needed. Require a verified exclusion witness before closing it. Separate adoption review precedes expansion or enforcement. |
| [WT · RFC 0004](0004-toml-contracts.md)           | Value profile, schema, starter and conformance corpus | Compare a frozen vendor corpus with the preceding validator. Keep that validator until parity and roll back emitter and bundle together on disagreement.         |

_Table 2.1. WG supplies generation evidence. WS and WT remain independent experiments outside the Taskalisk release prerequisites._

Taskalisk’s TA01 depends on WG05. Establish WG05 with independent fixtures, then apply it to the exact candidate and TD02 recipe before exporting evidence. Account for the bytes actually compiled or shipped, including generated parser copies and any formatting step. A scheduling edge grants no installation, execution or release authority.

### Colophon

OpenAI Codex drafted this plan on 2026-12-20 from RC-3 and Wesley at `daefc38d061dc3e4852f945c265edf44e221a26b`. Human review and implementation evidence are pending.
