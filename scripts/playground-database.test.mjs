import assert from 'node:assert/strict';
import test from 'node:test';

import { initPlayground } from '../site/playground.js';

function createDocument({ withJim = false } = {}) {
  const elements = new Map();
  const document = {
    createElement() {
      const listeners = new Map();
      const attributes = new Map();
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
        setAttribute(name, value) {
          attributes.set(name, value);
        },
        getAttribute(name) {
          return attributes.get(name);
        },
        focus() {
          document.activeElement = this;
        },
        dispatch(event, details = {}) {
          return listeners.get(event)?.({ preventDefault() {}, ...details });
        }
      };
    },
    getElementById(id) {
      if (id === 'pg-jim-host' && !withJim) return null;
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

async function startPlayground(databases, compile = compileFixture, fileNames = []) {
  const document = createDocument();
  const element = (id) => document.getElementById(id);
  const tabs = fileNames.map((file) => {
    const tab = element(`pg-tab-${file}`);
    tab.dataset.wbFile = file;
    tab.setAttribute('aria-controls', `pg-panel-${file}`);
    return tab;
  });
  document.querySelectorAll = (selector) => (selector === '[data-wb-file]' ? tabs : []);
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
    document,
    command(command) {
      element('pg-term-input').value = command;
      return element('pg-term-form').dispatch('submit');
    }
  };
}

test('the arrow keys select and focus the next workspace file', async () => {
  const { document, element } = await startPlayground([], compileFixture, ['schema', 'ir']);
  const schema = element('pg-tab-schema');
  const ir = element('pg-tab-ir');

  schema.focus();
  schema.dispatch('keydown', { key: 'ArrowRight' });

  assert.equal(document.activeElement, ir);
  assert.equal(schema.getAttribute('aria-selected'), 'false');
  assert.equal(ir.getAttribute('aria-selected'), 'true');
  assert.equal(schema.tabIndex, -1);
  assert.equal(ir.tabIndex, 0);
  assert.equal(element('pg-panel-schema').hidden, true);
  assert.equal(element('pg-panel-ir').hidden, false);
  assert.match(element('pg-panel-ir').textContent, /"types"/);
});

test('Jim restores the persisted schema and updates its read-only previews after a save', async () => {
  const document = createDocument({ withJim: true });
  const compiled = Promise.withResolvers();
  const buffers = new Map();
  let save;
  const schema = '/workspace/schema.graphql';
  const sql = '/workspace/build/schema.sql';

  await initPlayground({
    document,
    loadCompiler: async () => (source) => {
      compiled.resolve();
      if (source === 'broken') throw new Error('invalid SDL');
      return compileFixture(source);
    },
    loadEditor: async () => {
      await compiled.promise;
      return {
        mountJimBrowser(host, { files, onSave }) {
          assert.equal(host, document.getElementById('pg-jim-host'));
          for (const [path, file] of Object.entries(files)) buffers.set(path, file);
          save = onSave;
          return {
            getFile: () => 'Persisted',
            setFile(path, content, { readOnly }) {
              buffers.set(path, { content, readOnly });
            }
          };
        }
      };
    }
  });

  assert.equal(document.getElementById('pg-sdl-editor').hidden, true);
  assert.equal(document.getElementById('pg-jim-host').hidden, false);
  assert.equal(buffers.get(schema).readOnly, false);
  assert.equal(buffers.get(sql).readOnly, true);
  assert.match(buffers.get(sql).content, /CREATE TABLE IF NOT EXISTS "Persisted"/);
  save(schema, 'Updated');
  assert.match(buffers.get(sql).content, /CREATE TABLE IF NOT EXISTS "Updated"/);
  save(schema, 'broken');
  assert.match(buffers.get(sql).content, /invalid SDL/);
});

test('the database announces a row count without copying table contents', async () => {
  const database = {
    async exec() {},
    async query() {
      return { fields: [{ name: 'name' }], rows: [{ name: 'First result' }] };
    }
  };
  const { element, command } = await startPlayground([database]);
  element('pg-sdl-editor').value = 'Search';
  await command('db query SELECT name FROM "Search"');

  assert.equal(element('pg-db-status').textContent, '1 row returned.');
  assert.match(element('pg-db-result').textContent, /First result/);
  assert.doesNotMatch(element('pg-term-output').textContent, /First result/);
});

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

test('the terminal advertises and runs its browser-only command names', async () => {
  const calls = [];
  const database = {
    async exec(sql) {
      calls.push(sql);
    }
  };
  const { element, command } = await startPlayground([database]);
  const output = element('pg-term-output');

  await command('help');
  assert.match(output.textContent, /Playground commands/);
  assert.match(output.textContent, /preview sql/);
  assert.doesNotMatch(output.textContent, /wesley db|wesley emit postgres/);

  element('pg-sdl-editor').value = 'BrowserTable';
  await command('db apply');
  await command('preview sql');

  assert.equal(calls.length, 1);
  assert.match(calls[0], /CREATE TABLE IF NOT EXISTS "BrowserTable"/);
  assert.match(output.textContent, /CREATE TABLE IF NOT EXISTS "BrowserTable"/);
});
