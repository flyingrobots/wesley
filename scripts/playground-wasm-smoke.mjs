import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import { bindWesleyCompiler } from '../site/playground.js';

const artifact = process.argv[2];
assert.ok(artifact, 'supply the compiled playground Wasm artifact');
const { instance } = await WebAssembly.instantiate(await readFile(artifact), {});
const compile = bindWesleyCompiler(instance.exports);
const schema = 'type Query { greeting: String }';

const initial = compile(schema);
assert.equal(initial.ok, true, initial.error);
assert.ok(JSON.parse(initial.irJson).types.some((type) => type.name === 'Query'));

const malformed = compile('type Query {');
assert.equal(malformed.ok, false);
assert.ok(malformed.error, 'malformed SDL must return a diagnostic');

assert.throws(() => compile(' '.repeat(1_048_577)), /could not allocate memory for the schema/);
assert.deepEqual(compile(schema), initial);
