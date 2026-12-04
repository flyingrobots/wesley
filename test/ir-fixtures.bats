#!/usr/bin/env bats

load 'vendor/bats-plugins/bats-support/load'
load 'vendor/bats-plugins/bats-assert/load'

# Size: medium. The reviewed small schema is the golden for L1 JSON and hash.
setup_file() {
  REPO_DIR="$(cd "$BATS_TEST_DIRNAME/.." && pwd -P)"
  WESLEY_BIN="$(cd "$REPO_DIR" && cargo xtask built-cli)"
  [[ -x $WESLEY_BIN ]]
  export REPO_DIR WESLEY_BIN
}

setup() {
  GOLDEN_DIR="$REPO_DIR/test/fixtures/ir-parity"
  FIXTURE_DIR="$BATS_TEST_TMPDIR/fixtures with spaces"
  mkdir "$FIXTURE_DIR"
  cp "$GOLDEN_DIR/small-schema.graphql" "$FIXTURE_DIR/"
  cd "$BATS_TEST_TMPDIR" || return
}

run_generator() {
  run env \
    WESLEY_IR_FIXTURE_DIR="$FIXTURE_DIR" \
    WESLEY_CLI_BIN="$WESLEY_BIN" \
    XDG_STATE_HOME="$BATS_TEST_TMPDIR/state" \
    node "$REPO_DIR/scripts/generate-ir-fixtures.mjs"
}

assert_small_fixture() {
  run cmp "$GOLDEN_DIR/small-schema.l1.json" "$FIXTURE_DIR/small-schema.l1.json"
  assert_success
  run cmp "$GOLDEN_DIR/small-schema.l1.hash" "$FIXTURE_DIR/small-schema.l1.hash"
  assert_success
  [[ ! -e "$FIXTURE_DIR/small-schema.ir.json" ]]
  [[ ! -e "$FIXTURE_DIR/small-schema.canonical.json" ]]
}

@test "the real compiler generates the reviewed L1 JSON and hash" {
  run_generator
  assert_success
  assert_small_fixture
}

@test "a mixed batch reports invalid SDL and still generates the valid fixture" {
  printf '%s\n' 'type Broken { id: ID!' > "$FIXTURE_DIR/broken.graphql"

  run_generator
  assert_failure
  assert_output --partial 'Error processing broken.graphql'
  [[ ! -e "$FIXTURE_DIR/broken.l1.json" ]]
  [[ ! -e "$FIXTURE_DIR/broken.l1.hash" ]]
  assert_small_fixture
}
