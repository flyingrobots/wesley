import assert from 'node:assert/strict';
import { access, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

import { removeSmokeDirectory } from './playground-smoke-cleanup.mjs';

test('smoke cleanup removes a Chrome profile after a transient nonempty error', async () => {
  const profile = await mkdtemp(join(tmpdir(), 'wesley-cleanup-test-'));
  try {
    await writeFile(join(profile, 'chrome-state'), 'pending');
    let attempts = 0;
    await removeSmokeDirectory(profile, async (directory, options) => {
      attempts += 1;
      if (attempts === 1)
        throw Object.assign(new Error('Chrome is still writing'), { code: 'ENOTEMPTY' });
      await rm(directory, options);
    });
    assert.equal(attempts, 2);
    await assert.rejects(access(profile), { code: 'ENOENT' });
  } finally {
    await rm(profile, { recursive: true, force: true });
  }
});

test('smoke cleanup propagates nontransient filesystem errors', async () => {
  const error = Object.assign(new Error('Not a directory'), { code: 'ENOTDIR' });
  let attempts = 0;
  await assert.rejects(
    removeSmokeDirectory('unused', async () => {
      attempts += 1;
      throw error;
    }),
    error
  );
  assert.equal(attempts, 1);
});
