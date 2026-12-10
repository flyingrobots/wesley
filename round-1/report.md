## Current findings

No finding requires a repair. Nothing is above LOW.

- **F-1** (LOW, FOLLOW_UP): The `[!IMPORTANT]` alert in `crates/wesley-bin/README.md` may render on crates.io as a plain blockquote with the literal marker. The text stays readable. Tracked in flyingrobots/wesley#1112.
- **F-2** (LOW, WITHDRAWN): No decision record backed the planned move of the `wesley-cli` name. Withdrawn: the maintainer decided it, and flyingrobots/wesley-cli#19 renames the package.
- **F-3** (INFORMATIONAL, ACCEPTED): After the extension publishes, an unpinned `cargo install wesley-cli` installs a different tool. This note is the mitigation.

## Checks

- Holmes (fresh context, source inspection): no claim refuted.
- Decision check: front-office sequential self-check, because no fresh checker was commissioned in triage. Every check holds.
- Not examined: Watson and Moriarty (triage tier). The front office authored the change.
