## Repairs verified

The public commands now carry the release-gate trials. I ran all five new Bats cases on `18e1a8823c92fdebd800ce7198db30e89f324fba`. Both exact successful runs permit autotag to proceed. Missing hygiene, pending product, failed product and skipped hygiene each produced the expected refusal at the appropriate command. The controlled GitHub CLI accepts only the two workflow queries for a main push at the actual fixture commit.

The former Boolean now has a named pending policy. Autotag calls the waiting entry point, the guard before publication calls the immediate check, and the manual release instructions wait before creating a tag. These changes address both review threads. The earlier round recorded recovery from a missing run at the second poll.

**Decision · READY.** The proposed change combines cleanly with main at `3bfc48a0`. The PR comparison began at `124c96e5`. The two retained validation jobs keep their names. Retire the obsolete ruleset context only after observing their successful hosted results. No tag or release was created as part of these trials.
