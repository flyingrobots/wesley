import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import process from 'node:process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

test('the smoke names the early DevTools failure when the browser cannot start', () => {
  const script = fileURLToPath(
    new URL('../../scripts/playground-accessibility-smoke.mjs', import.meta.url)
  );
  // Node rejects Chrome's flags and closes the pipe before any response.
  const result = spawnSync(process.execPath, [script], {
    encoding: 'utf8',
    env: { ...process.env, CHROME_BIN: process.execPath },
    timeout: 20_000
  });

  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /(?:Chrome exited|DevTools .+ (?:closed|failed))/);
  assert.match(result.stderr, /before answering Target\.createTarget after \d+ ms/);
});
