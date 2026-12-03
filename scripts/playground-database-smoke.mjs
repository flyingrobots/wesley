import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { register } from 'node:module';
import { join, resolve } from 'node:path';
import process from 'node:process';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

import { initPlayground } from '../site/playground.js';
import { createDocument } from './playground-document-fixture.mjs';

// Use the exact browser-selected package from disk. The test makes no network requests.
const driver = resolve(process.argv[2] ?? 'node_modules/@electric-sql/pglite');
const manifest = JSON.parse(await readFile(join(driver, 'package.json'), 'utf8'));
const browserModule = `https://cdn.jsdelivr.net/npm/@electric-sql/pglite@${manifest.version}/dist/index.js`;
const localModule = pathToFileURL(join(driver, 'dist/index.js')).href;
const loader = `
  export function resolve(specifier, context, nextResolve) {
    if (specifier === ${JSON.stringify(browserModule)}) {
      return nextResolve(${JSON.stringify(localModule)}, context);
    }
    return nextResolve(specifier, context);
  }
`;
register(`data:text/javascript,${encodeURIComponent(loader)}`, import.meta.url);

async function queryCell(sql) {
  const document = createDocument();
  const element = (id) => document.getElementById(id);
  await initPlayground({
    document,
    loadCompiler: async () => () => ({
      ok: true,
      registryHash: 'fixture',
      irJson: '{"types":[]}'
    })
  });
  // Replace the starter schema so the in-memory database has no seed-data requirement.
  element('pg-sdl-editor').value = 'type Query { name: String }';
  element('pg-term-input').value = `db query ${sql}`;
  await element('pg-term-form').dispatch('submit');
  assert.equal(element('pg-db-status').textContent, '1 row returned.');
  return element('pg-db-result').textContent.slice('value'.length);
}

test('query results distinguish SQL NULL from literal text in text arrays', async () => {
  const cell = await queryCell(`SELECT ARRAY[NULL, 'NULL', '', 'a,b', 'a"b']::text[] AS value`);
  assert.equal(cell, '[null,"NULL","","a,b","a\\"b"]');
});

test('query results preserve multidimensional integer arrays', async () => {
  const cell = await queryCell('SELECT ARRAY[[1, 2], [3, 4]]::int[] AS value');
  assert.equal(cell, '[[1,2],[3,4]]');
});

test('query results still display scalar integers', async () => {
  const cell = await queryCell('SELECT 42 AS value');
  assert.equal(cell, '42');
});
