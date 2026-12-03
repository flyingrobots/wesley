import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import { bindWesleyCompiler } from '../site/playground.js';

const artifact = process.argv[2];
assert.ok(artifact, 'supply the compiled playground Wasm artifact');
const { instance } = await WebAssembly.instantiate(await readFile(artifact), {});
const compile = bindWesleyCompiler(instance.exports);
const schema = 'type Query { greeting: String }';
const maxSchemaBytes = 1_048_576;

const initial = compile(schema);
assert.equal(initial.ok, true, initial.error);
assert.ok(JSON.parse(initial.irJson).types.some((type) => type.name === 'Query'));

const malformed = compile('type Query {');
assert.equal(malformed.ok, false);
assert.ok(malformed.error, 'malformed SDL must return a diagnostic');

const atLimit = compile(schema.padEnd(maxSchemaBytes, ' '));
assert.equal(atLimit.ok, true, atLimit.error);
assert.equal(atLimit.registryHash, initial.registryHash);

assert.throws(
  () => compile(schema.padEnd(maxSchemaBytes + 1, ' ')),
  /could not allocate memory for the schema/
);
const { memory, wesley_alloc, wesley_compile, wesley_free } = instance.exports;
assert.equal(wesley_compile(0, 1), 0n, 'null input must be refused');

const input = wesley_alloc(1);
assert.notEqual(input, 0, 'the browser can allocate one writable byte');
try {
  new Uint8Array(memory.buffer, input, 1)[0] = 0xff;
  const packed = wesley_compile(input, 1);
  assert.notEqual(packed, 0n, 'invalid UTF-8 must return a diagnostic buffer');
  const output = Number(BigInt.asUintN(64, packed) >> 32n);
  const length = Number(packed & 0xffffffffn);
  try {
    const json = new TextDecoder().decode(new Uint8Array(memory.buffer, output, length));
    const result = JSON.parse(json);
    assert.equal(result.ok, false);
    assert.match(result.error, /^invalid UTF-8 input:/);
  } finally {
    wesley_free(output, length);
  }
} finally {
  wesley_free(input, 1);
}
assert.deepEqual(compile(schema), initial);
