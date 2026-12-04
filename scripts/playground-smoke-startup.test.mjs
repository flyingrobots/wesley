import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { EventEmitter, once } from 'node:events';
import process from 'node:process';
import { PassThrough } from 'node:stream';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import { browserCommands, createChromeTarget } from './playground-smoke-devtools.mjs';

test('the smoke names the early DevTools failure when the browser cannot start', () => {
  const script = fileURLToPath(new URL('./playground-accessibility-smoke.mjs', import.meta.url));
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

test('a DevTools input EOF is reported while Chrome and its output stay open', async () => {
  const chrome = spawn(
    process.execPath,
    [
      '--input-type=module',
      '-e',
      `import { createReadStream } from 'node:fs';
       const input = createReadStream(null, { fd: 3 });
       input.once('data', () => input.destroy());
       setInterval(() => {}, 10_000);`
    ],
    { stdio: ['ignore', 'ignore', 'inherit', 'pipe', 'pipe'] }
  );
  const stopped = once(chrome, 'close');
  try {
    await once(chrome, 'spawn');
    const command = browserCommands(chrome, () => {});
    await assert.rejects(
      command('Target.createTarget', { url: 'about:blank' }, undefined, 5_000),
      /DevTools input pipe closed before answering Target\.createTarget after \d+ ms \(process running\)/
    );
  } finally {
    chrome.stdio[3].destroy();
    chrome.stdio[4].destroy();
    chrome.kill();
    await stopped;
  }
});

test('the first DevTools target can reply after sixteen seconds', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const input = new PassThrough();
  const output = new PassThrough();
  const chrome = new EventEmitter();
  chrome.exitCode = null;
  chrome.signalCode = null;
  chrome.stdio = [null, null, null, input, output];

  const request = once(input, 'data');
  const pending = createChromeTarget(browserCommands(chrome, () => {}));
  const witness = assert.doesNotReject(
    pending,
    'the startup budget needs to cover sixteen seconds'
  );
  const [message] = await request;
  const { id, method } = JSON.parse(message.toString().slice(0, -1));
  assert.equal(method, 'Target.createTarget');

  t.mock.timers.tick(16_000);
  output.write(JSON.stringify({ id, result: { targetId: 'slow-start' } }) + '\0');
  await witness;
  assert.deepEqual(await pending, { targetId: 'slow-start' });
});
