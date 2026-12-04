#!/usr/bin/env bats

load 'vendor/bats-plugins/bats-support/load'
load 'vendor/bats-plugins/bats-assert/load'

run_node_child() {
  node --input-type=module -e '
    import { spawnSync } from "node:child_process";

    const child = spawnSync(process.execPath, process.argv.slice(1), {
      encoding: "utf8",
      stdio: ["inherit", "pipe", "pipe"],
      timeout: 2000
    });
    process.stdout.write(child.stdout ?? "");
    process.stderr.write(child.stderr ?? "");
    if (child.error) throw child.error;
    process.exitCode = child.status ?? 1;
  ' -- "$@"
}

@test "importing from a similarly named script exits without listening" {
  local importer="$BATS_TEST_TMPDIR/probe-serve-static.mjs"
  cat > "$importer" <<'EOF'
import { pathToFileURL } from 'node:url';

await import(pathToFileURL(process.argv[2]));
console.log('import complete');
EOF

  run run_node_child "$importer" "$BATS_TEST_DIRNAME/../scripts/serve-static.mjs" --port=0
  assert_success
  assert_output 'import complete'
}

@test "evaluating an import with the module path as an argument exits without listening" {
  local server
  server="$(cd "$BATS_TEST_DIRNAME/../scripts" && pwd -P)/serve-static.mjs"

  run run_node_child --input-type=module --eval '
    import { pathToFileURL } from "node:url";

    await import(pathToFileURL(process.argv[1]));
    console.log("import complete");
  ' -- "$server" --port=0
  assert_success
  assert_output 'import complete'
}

@test "importing from stdin exits when a file named dash points to the server" {
  local server
  server="$(cd "$BATS_TEST_DIRNAME/../scripts" && pwd -P)/serve-static.mjs"
  ln -s "$server" "$BATS_TEST_TMPDIR/-"
  cd "$BATS_TEST_TMPDIR"

  run run_node_child --input-type=module - "$server" --port=0 <<'EOF'
import { pathToFileURL } from 'node:url';

await import(pathToFileURL(process.argv[2]));
console.log('import complete');
EOF
  assert_success
  assert_output 'import complete'
}

@test "contentType maps extensions as expected (data-driven)" {
  # Associative array: ext -> expected content type
  declare -A MAP=(
    [js]="application/javascript; charset=utf-8"
    [html]="text/html; charset=utf-8"
    [css]="text/css; charset=utf-8"
    [png]="image/png"
    [jpg]="image/jpeg"
    [jpeg]="image/jpeg"
    [svg]="image/svg+xml"
    [json]="application/json"
    [map]="application/json"
  )

  for ext in "${!MAP[@]}"; do
    expected="${MAP[$ext]}"
    run bash -lc "node -e \"import('${PWD//\//\/}/scripts/serve-static.mjs').then(m=>{console.log(m.contentType('file.${ext}'))})\""
    assert_success
    if [[ "$output" != "$expected" ]]; then
      echo "Mismatch for .$ext: expected '$expected' but got '$output'" >&2
      return 1
    fi
  done
}
