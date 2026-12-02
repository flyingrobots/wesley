## Examination

The earlier candidate still made autotag wait for every workflow on the commit. That finding is repaired. At `ca74e890193fc06711be4d35add6667c49462e40`, autotag and the release guard both call `release_ci::require_checks`. Each asks for the product and hygiene workflows on a push to main at the exact commit. A pending or missing result keeps autotag waiting. A completed failure stops it. The guard before publication requires both successes immediately.

### The trials

Four focused Rust tests passed. In two further trials I ran the actual `xtask wait-release-ci` executable with a controlled GitHub CLI response. It returned a failure when hygiene failed. With product successful and hygiene absent at first, it waited, queried both a second time and exited successfully. The recorded query paths included the exact commit, event and branch. Both real GitHub endpoints also returned the expected successful main-push result at the base commit. These trials exercised the gate without creating a tag or publishing a crate.

### Coverage carried forward

All nine repository Bats suites are selected by the Rust product job. The hygiene job runs the package tests and the retired-import check. The native preflight also checks the retired-package ledger. The standalone fixture certificate and report publisher are retired. Release checks still cover all features, release artifacts, packaging and the final publication guard. Rust and JavaScript/TypeScript now have separate CodeQL analyses.

**Decision · READY** for the reviewed change. GitHub’s checks and the coordinated retirement of the old architecture context remain merge conditions. The two retained checks keep their existing names. The Cargo lockfile records the new direct dependency on the already-resolved serde crate. A live release and a deadline-length outage were outside the trials.

Valid for the recorded PR text, head, main base `124c96e546e1ad1a85b237b521593f0a863ed077`, and examined release and CI behavior.
