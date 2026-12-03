import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as nodeModule from 'node:module';
import { join, resolve } from 'node:path';
import process from 'node:process';
import test from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

import { initPlayground } from '../site/playground.js';
import { createDocument } from './playground-document-fixture.mjs';

// Use the exact browser-selected package from disk. The test makes no network requests.
const installedDriver = fileURLToPath(
  new URL('../node_modules/@electric-sql/pglite', import.meta.url)
);
const driver = resolve(process.argv[2] ?? installedDriver);
const manifest = JSON.parse(await readFile(join(driver, 'package.json'), 'utf8'));
const browserModule = `https://cdn.jsdelivr.net/npm/@electric-sql/pglite@${manifest.version}/dist/index.js`;
const localModule = pathToFileURL(join(driver, 'dist/index.js')).href;
if (nodeModule.registerHooks) {
  nodeModule.registerHooks({
    resolve(specifier, context, nextResolve) {
      return nextResolve(specifier === browserModule ? localModule : specifier, context);
    }
  });
} else {
  // Node 22.13 uses the asynchronous loader API.
  const loader = `
    export function resolve(specifier, context, nextResolve) {
      const local = specifier === ${JSON.stringify(browserModule)} ? ${JSON.stringify(localModule)} : specifier;
      return nextResolve(local, context);
    }
  `;
  nodeModule.register(`data:text/javascript,${encodeURIComponent(loader)}`, import.meta.url);
}

async function queryResult(sql) {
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
  assert.equal(
    element('pg-db-status').textContent,
    '1 row returned.',
    element('pg-term-output').textContent
  );
  return element('pg-db-result');
}

async function queryCell(sql) {
  const result = await queryResult(sql);
  return result.textContent.slice('value'.length);
}

async function queryRow(sql) {
  const result = await queryResult(sql);
  const [table] = result.children;
  const [, body] = table.children;
  const [row] = body.children;
  return row.children.map(({ textContent, className }) => ({
    textContent,
    isSqlNull: className === 'db-null'
  }));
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

test('query results keep the full precision of bigint array elements', async () => {
  const cell = await queryCell('SELECT ARRAY[9007199254740993, NULL]::bigint[] AS value');
  assert.equal(cell, '["9007199254740993",null]');
});

test('query results distinguish non-finite floating-point values from SQL NULL', async () => {
  const cell = await queryCell(
    "SELECT ARRAY['NaN'::float8, 'Infinity'::float8, '-Infinity'::float8, NULL, 1] AS value"
  );
  assert.equal(cell, '["NaN","Infinity","-Infinity",null,1]');
});

test('a scalar SQL NULL is labeled separately from literal NULL in one row', async () => {
  const cells = await queryRow(
    "SELECT NULL::text AS missing_value, 'NULL'::text AS literal_value, 'SQL NULL'::text AS literal_label"
  );
  assert.deepEqual(cells, [
    { textContent: 'SQL NULL', isSqlNull: true },
    { textContent: 'NULL', isSqlNull: false },
    { textContent: 'SQL NULL', isSqlNull: false }
  ]);
});

test('empty text, zero, and false retain their scalar table display', async () => {
  const cells = await queryRow(
    "SELECT ''::text AS empty_value, 0 AS zero_value, false AS false_value"
  );
  assert.deepEqual(
    cells.map(({ textContent }) => textContent),
    ['', '0', 'false']
  );
});
