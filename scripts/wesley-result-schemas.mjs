// Validate against the same packaged definitions advertised by wesley --schema.
import { readFileSync } from 'node:fs';
import Ajv2020 from 'ajv/dist/2020.js';

function load(name) {
  const url = new URL('../crates/wesley-bin/schemas/' + name, import.meta.url);
  return JSON.parse(readFileSync(url, 'utf8'));
}

const validator = new Ajv2020({ strict: false, ownProperties: true });
const bootstrap = validator.compile(load('parley-vous.run.bootstrap.schema.json'));
const terminal = validator.compile(load('parley-vous.end.schema.json'));
const envelope = load('wesley.result.schema.json');
const payloads = load('wesley.result-values.json');
const results = new Map();

function resultSchema(id) {
  if (!Object.hasOwn(payloads, id)) throw Error('unknown Wesley result schema');
  if (!results.has(id)) {
    const schema = structuredClone(envelope);
    schema.properties.value = payloads[id];
    schema.properties._schema.properties.id = { const: id };
    results.set(id, validator.compile(schema));
  }
  return results.get(id);
}

export function validateSuccessRecords(start, result, end, id) {
  for (const [check, record] of [
    [bootstrap, start],
    [resultSchema(id), result],
    [terminal, end]
  ]) {
    if (!check(record)) throw Error('invalid Wesley record: ' + validator.errorsText(check.errors));
  }
}
