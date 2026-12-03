import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readResult } from './wesley-result.mjs';

const schema = 'wesley.schema_lower.result';
function fixture() {
  const record = (event, seq, id, data) => ({
    event,
    seq,
    t: 1,
    run: 'run-1',
    _schema: { id, version: '1.0.0' },
    ...data
  });
  return [
    record('run', 0, 'parley-vous.run.bootstrap', {
      tool: 'wesley',
      v: '1',
      paths: { receipt: '/receipt' }
    }),
    record('result', 3, schema, { value: { version: '1.0.0', types: [] } }),
    record('end', 4, 'parley-vous.end', { receipt: '/receipt', redacted: false, status: 0 })
  ];
}
function stream(lines, status = 0) {
  return { status, stderr: '', stdout: lines.map((item) => JSON.stringify(item) + '\n').join('') };
}
test('the reader returns the IR only after a successful end', () => {
  const lines = fixture();
  assert.deepEqual(readResult(stream(lines), schema), { version: '1.0.0', types: [] });
});
test('a result followed by a crash remains unusable', () => {
  const lines = fixture().slice(0, 2);
  assert.throws(() => readResult(stream(lines, 0), schema));
});
test('a failing process takes precedence over a successful terminal record', () => {
  assert.throws(() => readResult(stream(fixture(), 4), schema));
});
test('a mismatched result schema is rejected', () => {
  assert.throws(() => readResult(stream(fixture()), 'wesley.schema_hash.result'));
});
test('a foreign terminal record cannot finish this run', () => {
  const lines = fixture();
  lines[2].run = 'another';
  assert.throws(() => readResult(stream(lines), schema));
});
test('an unterminated final record is truncated even when it parses', () => {
  const input = stream(fixture());
  input.stdout = input.stdout.trimEnd();
  assert.throws(() => readResult(input, schema));
});
test('a schema-lower label cannot turn an unrelated payload into IR', () => {
  const lines = fixture();
  lines[1].value = { artifact: 'elsewhere' };
  assert.throws(() => readResult(stream(lines), schema));
});

for (const [name, from, to] of [
  ['decimal sequence', '"seq":0', '"seq":0.0'],
  ['exponent timestamp', '"t":1', '"t":1e0'],
  ['negative zero status', '"status":0', '"status":-0'],
  ['conflicting terminal status', '"status":0', '"status":4,"status":0'],
  ['escaped duplicate payload key', '"types":[]', '"types":7,"typ\\u0065s":[]']
]) {
  test('rejects ' + name + ' before returning a value', () => {
    const input = stream(fixture());
    input.stdout = input.stdout.replace(from, to);
    assert.throws(() => readResult(input, schema));
  });
}
test('non-integer data inside a payload stays legal', () => {
  const lines = fixture();
  lines[1].value.types = [{ sample: { seq: 1.5, status: 3.25 } }];
  assert.deepEqual(readResult(stream(lines), schema), lines[1].value);
});
