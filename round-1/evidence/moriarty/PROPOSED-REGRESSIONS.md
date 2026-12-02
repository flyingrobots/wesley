# Proposed maintained tests

These are test designs. The branch preview contains the executed shell witness,
its fixtures and outputs. The maintained Rust tests below are proposed for a
repair and would be calibrated on defective and repaired builds.

| Repair | Observable assertion | Inputs and controls |
| --- | --- | --- |
| R-1 | If the operation command stays within the documented contract, assert exit 1 and the operation path followed by line and column on stderr. | The malformed operation exhibit for `directive-args`. Retain a valid-operation success case. |
| R-2 | Assert that the historical object prefix on stderr resolves via `git show` and carries the malformed blob’s coordinates. | A disposable Git fixture and a malformed historical schema. Exercise a repository-root argument, a nested working directory and an absolute current path. Put invalid SDL on the new side separately and require its own file label. |
| R-3 | Assert that the distinct schema and operation paths identify the failing side. | Undefined schema query root with a valid operation, valid schema with malformed operation, and a valid pair. |
| R-5 | Demonstrate each required assertion fails on the intended defective tree or controlled equivalent. | Archive the observed baseline failures by assertion. For coordinate-only controls already green at base, record any separate calibration as such. |

Existing tests in the PR are referenced by their repository paths and are
already part of the source at the recorded head.
