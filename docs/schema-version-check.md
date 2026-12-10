# Checking declared versions in schema diffs

`wesley schema diff --check-version --version-directive <name>` reads each versioned root object type's directive, `@<name>(version: "MAJOR.MINOR.PATCH")`, and compares the version change with the SemVer bump the diff requires. `--directive <name>` is accepted as an alias of `--version-directive`.

- The version argument is `version` and must be a string. A directive with one string argument on an object type is read as its version. Versions must be strict `MAJOR.MINOR.PATCH`: no pre-release, no leading zeros.
- Every other argument of the directive stays in the comparison. Changing one of them, for example a wire name, counts as a change to the type's contract. A directive on a type that is not an object (an input, enum, interface or scalar) is compared in full, including a single argument.
- Adopting a version is not itself a change. An object type with no version that gains `@contract(version: ...)`, with nothing else changed, passes. A structural change made in the same edit fails, because there is no previous version to measure it against; split the two edits.
- Under `--check-version`, the printed diff leaves out the version argument, so a version bump by itself never prints as a breaking change.
- A kind change, such as an object becoming an interface or an input, and the deletion of a versioned root type require `major`. A deleted root type cannot declare a new version, so its check always fails.
- A change that only edits descriptions requires `patch` under both profiles.
- Exit status: the check exits 1 when a root type fails, even without `--exit-code`. With `--exit-code`, the diff also exits 1 for a breaking change.
- A directive with no readable version, or a version that is not strict SemVer, is reported as an error, and no verdict is given.
