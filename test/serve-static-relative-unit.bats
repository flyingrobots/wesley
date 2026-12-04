#!/usr/bin/env bats

load 'vendor/bats-plugins/bats-support/load'
load 'vendor/bats-plugins/bats-assert/load'

@test "isWithinRoot() true for inside, false for outside" {
  run node --input-type=module -e '
    import { resolve } from "node:path";
    import { pathToFileURL } from "node:url";

    const [root, script] = process.argv.slice(1);
    const { isPathWithinRoot } = await import(pathToFileURL(script));
    console.log(isPathWithinRoot(root, resolve(root, "a/b.js")));
    console.log(isPathWithinRoot(root, resolve(root, "../outside.txt")));
  ' "$BATS_TEST_TMPDIR" "$BATS_TEST_DIRNAME/../scripts/serve-static.mjs"
  assert_success
  assert_output $'true\nfalse'
}
