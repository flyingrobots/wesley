#!/usr/bin/env bats

# Public release gate: only successful pushes to main at the checked-out
# commit, from both required workflows, qualify. No network or credentials.
setup_file() {
  export RELEASE_XTASK
  RELEASE_XTASK="$(cargo build --locked -p xtask --message-format=json | jq -er 'select(.target.name == "xtask" and .executable) | .executable' | head -1)"
  test -x "$RELEASE_XTASK"
}

setup() {
  export GIT_CONFIG_NOSYSTEM=1
  export GIT_CONFIG_GLOBAL=/dev/null
  unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_CONFIG_COUNT GIT_CONFIG_PARAMETERS
  cd "$BATS_TEST_TMPDIR"
  git init -q --template=
  git -c user.name=Witness -c user.email=witness@example.invalid commit -qm witness --allow-empty
  export EXPECTED_HEAD
  EXPECTED_HEAD="$(git rev-parse HEAD)"
  mkdir bin
  cat >bin/gh <<'GH'
#!/usr/bin/env bash
set -eu
[[ $# == 2 && $1 == api ]] || exit 2
case "$2" in
  "repos/{owner}/{repo}/actions/workflows/rust-native.yml/runs?branch=main&event=push&head_sha=$EXPECTED_HEAD&per_page=1")
    cat product.json ;;
  "repos/{owner}/{repo}/actions/workflows/preflight.yml/runs?branch=main&event=push&head_sha=$EXPECTED_HEAD&per_page=1")
    cat hygiene.json ;;
  *) echo "unexpected evidence query: $2" >&2; exit 2 ;;
esac
GH
  chmod +x bin/gh
  export PATH="$PWD/bin:$PATH"
  echo '{"workflow_runs":[{"status":"completed","conclusion":"success"}]}' >product.json
  cp product.json hygiene.json
}

@test "the autotag wait accepts both exact main push results" {
  run "$RELEASE_XTASK" wait-release-ci
  [ "$status" -eq 0 ]
}

@test "missing hygiene evidence blocks the immediate release gate" {
  echo '{"workflow_runs":[]}' >hygiene.json
  run "$RELEASE_XTASK" check-release-ci
  [ "$status" -eq 1 ]
  [[ "$output" == *"preflight.yml awaiting a successful main push at $EXPECTED_HEAD"* ]]
}

@test "a queued product run blocks the immediate release gate" {
  echo '{"workflow_runs":[{"status":"queued","conclusion":null}]}' >product.json
  run "$RELEASE_XTASK" check-release-ci
  [ "$status" -eq 1 ]
  [[ "$output" == *"rust-native.yml awaiting a successful main push"* ]]
}

@test "a failed product run stops the autotag wait" {
  echo '{"workflow_runs":[{"status":"completed","conclusion":"failure"}]}' >product.json
  run "$RELEASE_XTASK" wait-release-ci
  [ "$status" -eq 1 ]
  [[ "$output" == *rust-native.yml*failure* ]]
}

@test "skipped hygiene does not satisfy the release gate" {
  echo '{"workflow_runs":[{"status":"completed","conclusion":"skipped"}]}' >hygiene.json
  run "$RELEASE_XTASK" check-release-ci
  [ "$status" -eq 1 ]
  [[ "$output" == *preflight.yml*skipped* ]]
}
