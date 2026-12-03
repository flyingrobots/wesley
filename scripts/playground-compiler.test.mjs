import assert from 'node:assert/strict';
import test from 'node:test';

import { bindWesleyCompiler } from '../site/playground.js';

test('the browser compiler frees its input if compilation traps', () => {
  const releases = [];
  const trap = new Error('compiler trap');
  const compile = bindWesleyCompiler({
    memory: { buffer: new ArrayBuffer(64) },
    wesley_alloc: () => 8,
    wesley_compile: () => {
      throw trap;
    },
    wesley_free: (address, length) => releases.push([address, length])
  });

  assert.throws(() => compile('x'), trap);
  assert.deepEqual(releases, [[8, 1]]);
});

test('the browser compiler frees its output if the result cannot be read', () => {
  const releases = [];
  const buffer = new ArrayBuffer(64);
  const unavailable = new Error('compiler memory unavailable');
  let completed = false;
  const compile = bindWesleyCompiler({
    memory: {
      get buffer() {
        if (completed) throw unavailable;
        return buffer;
      }
    },
    wesley_alloc: () => 8,
    wesley_compile: () => {
      completed = true;
      return (32n << 32n) | 2n;
    },
    wesley_free: (address, length) => releases.push([address, length])
  });

  assert.throws(() => compile('x'), unavailable);
  assert.deepEqual(releases, [
    [8, 1],
    [32, 2]
  ]);
});

test('the browser compiler stops if its input allocation is refused', () => {
  const compile = bindWesleyCompiler({
    memory: { buffer: new ArrayBuffer(64) },
    wesley_alloc: () => 0,
    wesley_compile: () => assert.fail('compilation must not start without input allocation'),
    wesley_free: () => assert.fail('there is no allocation to release')
  });

  assert.throws(() => compile('x'), /could not allocate memory for the schema/);
});
