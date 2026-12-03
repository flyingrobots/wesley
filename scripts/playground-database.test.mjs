import assert from 'node:assert/strict';
import test from 'node:test';

import { initPlayground } from '../site/playground.js';

function createDocument() {
  const elements = new Map();
  const document = {
    createElement() {
      const listeners = new Map();
      const children = [];
      let content = '';
      return {
        ownerDocument: document,
        dataset: {},
        value: '',
        get textContent() {
          return content + children.map((child) => child.textContent).join('');
        },
        set textContent(value) {
          content = value;
          children.length = 0;
        },
        appendChild(child) {
          children.push(child);
        },
        replaceChildren() {
          this.textContent = '';
        },
        addEventListener(event, listener) {
          listeners.set(event, listener);
        },
        dispatch(event) {
          return listeners.get(event)({ preventDefault() {} });
        }
      };
    },
    getElementById(id) {
      if (!elements.has(id)) elements.set(id, document.createElement());
      return elements.get(id);
    },
    querySelectorAll() {
      return [];
    }
  };
  return document;
}

function compileFixture(table) {
  return {
    ok: true,
    registryHash: 'fixture',
    irJson: JSON.stringify({
      types: [{ name: table, kind: 'OBJECT', fields: [{ name: 'name', type: { base: 'String' } }] }]
    })
  };
}

async function startPlayground(databases, compile = compileFixture) {
  const document = createDocument();
  const element = (id) => document.getElementById(id);
  await initPlayground({
    document,
    loadCompiler: async () => compile,
    openDatabase: async () => {
      assert.notEqual(databases.length, 0, 'each apply must open its own expected database');
      return databases.shift();
    }
  });
  return {
    element,
    command(command) {
      element('pg-term-input').value = command;
      return element('pg-term-form').dispatch('submit');
    }
  };
}

test('a second schema apply is refused while the first schema is applying', async () => {
  const applyStarted = Promise.withResolvers();
  const finishApply = Promise.withResolvers();
  const database = {
    exec(sql) {
      applyStarted.resolve(sql);
      return finishApply.promise;
    }
  };
  const { element, command } = await startPlayground([database]);
  element('pg-sdl-editor').value = 'First';
  const first = command('wesley db apply');
  const sql = await applyStarted.promise;
  assert.match(sql, /CREATE TABLE IF NOT EXISTS "First"/);

  element('pg-sdl-editor').value = 'Second';
  const second = command('wesley db apply');
  finishApply.resolve();
  await Promise.all([first, second]);

  const terminal = element('pg-term-output').textContent;
  assert.match(terminal, /A schema apply is already running/);
  assert.equal(terminal.match(/Applied Postgres DDL/g)?.length, 1);
});

test('a query from the previous database cannot repopulate the viewer after reset', async () => {
  const queryStarted = Promise.withResolvers();
  const finishQuery = Promise.withResolvers();
  const databases = [
    {
      async exec() {},
      async close() {},
      query(sql) {
        queryStarted.resolve(sql);
        return finishQuery.promise;
      }
    },
    { async exec() {} }
  ];
  const { element, command } = await startPlayground(databases);
  element('pg-sdl-editor').value = 'Original';
  await command('wesley db apply');
  const viewer = element('pg-db-result');
  viewer.textContent = 'Old rows';

  element('pg-sql-query').value = 'SELECT name FROM "Original"';
  const pending = element('pg-run-sql').dispatch('click');
  assert.equal(await queryStarted.promise, 'SELECT name FROM "Original"');

  element('pg-sdl-editor').value = 'Replacement';
  await command('wesley db apply');
  assert.equal(viewer.textContent, 'Schema applied. Run a query to view rows.');
  finishQuery.resolve({ fields: [{ name: 'name' }], rows: [{ name: 'Outdated row' }] });
  await pending;

  assert.equal(viewer.textContent, 'Schema applied. Run a query to view rows.');
});

test('a compiler trap clears the previous schema hash and reports the error', async () => {
  const { element, command } = await startPlayground([], (sdl) => {
    if (sdl === 'Broken') throw new Error('compiler trap');
    return compileFixture(sdl);
  });
  const hash = element('pg-hash-badge');
  assert.equal(hash.textContent, 'fixture');
  element('pg-sdl-editor').value = 'Broken';

  await command('wesley db apply');

  assert.equal(element('pg-status').textContent, 'compiler trap');
  assert.equal(hash.textContent, '—');
});

test('apply retries a failed compilation without requiring a schema edit', async () => {
  let attempts = 0;
  const database = { async exec() {} };
  const { element, command } = await startPlayground([database], (sdl) => {
    if (sdl === 'Retry' && ++attempts === 1) throw new Error('temporary compiler failure');
    return compileFixture(sdl);
  });
  element('pg-sdl-editor').value = 'Retry';
  await command('wesley db apply');
  assert.equal(element('pg-status').textContent, 'temporary compiler failure');

  await command('wesley db apply');
  assert.equal(attempts, 2);
  assert.equal(element('pg-db-result').textContent, 'Schema applied. Run a query to view rows.');
});
