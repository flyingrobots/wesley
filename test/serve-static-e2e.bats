#!/usr/bin/env bats

load 'vendor/bats-plugins/bats-support/load'
load 'vendor/bats-plugins/bats-assert/load'

setup() {
  local attempt line
  local listening='^\[serve-static\] listening on http://127\.0\.0\.1:([1-9][0-9]{0,4}) \(root='
  SERVER_LOG="$BATS_TEST_TMPDIR/server.log"
  mkdir "$BATS_TEST_TMPDIR/site"
  printf '%s\n' 'console.log("ok")' > "$BATS_TEST_TMPDIR/site/app.js"
  node "$BATS_TEST_DIRNAME/../scripts/serve-static.mjs" \
    --dir="$BATS_TEST_TMPDIR/site" --port=0 > "$SERVER_LOG" 2>&1 &
  SRV_PID=$!

  for ((attempt = 0; attempt < 50; attempt++)); do
    kill -0 "$SRV_PID" 2>/dev/null || break
    if IFS= read -r line < "$SERVER_LOG" && [[ $line =~ $listening ]]; then
      PORT=${BASH_REMATCH[1]}
      return 0
    fi
    sleep 0.1
  done

  printf '%s\n' 'Static server did not report its bound port' >&2
  cat "$SERVER_LOG" >&2
  return 1
}

teardown() {
  if [[ -n ${SRV_PID:-} ]]; then
    if kill "$SRV_PID" 2>/dev/null; then
      wait "$SRV_PID" || [[ $? -eq 143 ]]
    else
      wait "$SRV_PID"
    fi
  fi
}

@test "serve-static returns application/javascript for .js" {
  run node --input-type=module -e '
    import { get } from "node:http";

    get(process.argv[1], { agent: false, signal: AbortSignal.timeout(5000) }, (response) => {
      console.log(response.statusCode);
      console.log(response.headers["content-type"]);
      response.pipe(process.stdout);
    });
  ' "http://127.0.0.1:$PORT/app.js"
  assert_success
  assert_line --index 0 '200'
  assert_line --index 1 'application/javascript; charset=utf-8'
  assert_line --index 2 'console.log("ok")'
}

@test "serve-static prevents traversal via encoded path" {
  run env PORT="$PORT" PATHQ='/%2e%2e/README.md' node "$BATS_TEST_DIRNAME/bin/raw-http-status.mjs"
  assert_success
  assert_output '403'
}

@test "serve-static prevents traversal via ../ sequences" {
  run env PORT="$PORT" PATHQ='/../../README.md' node "$BATS_TEST_DIRNAME/bin/raw-http-status.mjs"
  assert_success
  assert_output '403'
}

@test "serve-static prevents mixed encoded/plain traversal" {
  run env PORT="$PORT" PATHQ='/%2e%2e/../README.md' node "$BATS_TEST_DIRNAME/bin/raw-http-status.mjs"
  assert_success
  assert_output '403'
}
