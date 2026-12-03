import assert from 'node:assert/strict';
import test from 'node:test';

import { initPlayground } from '../site/playground.js';
import { createDocument } from './playground-document-fixture.mjs';

const schemaPath = '/workspace/schema.graphql';
const rustPath = '/workspace/build/models.rs';
const typescriptPath = '/workspace/build/types.ts';

async function startWorkbench(loadModelEmitter) {
  const document = createDocument({ withJim: true });
  const element = (id) => document.getElementById(id);
  const tabs = ['schema', 'rs'].map((key) => {
    const tab = element(`pg-tab-${key}`);
    tab.dataset.wbFile = key;
    tab.setAttribute('aria-controls', `pg-panel-${key}`);
    return tab;
  });
  document.querySelectorAll = (selector) => (selector === '[data-wb-file]' ? tabs : []);
  const artifacts = new Map();
  let save;
  await initPlayground({
    document,
    loadCompiler: async () => (sdl) => {
      const name = sdl === 'type Latest { name: String }' ? 'Latest' : 'Initial';
      return {
        ok: true,
        registryHash: 'fixture',
        irJson: JSON.stringify({
          types: [{ name, kind: 'OBJECT', fields: [{ name: 'name', type: { base: 'String' } }] }]
        }),
        rust: 'Built-in Rust output',
        typescript: 'Built-in TypeScript output'
      };
    },
    loadModelEmitter,
    loadEditor: async () => ({
      mountJimBrowser(_host, { files, onSave }) {
        save = onSave;
        return {
          getFile(path) {
            return files[path]?.content;
          },
          setFile(path, content) {
            artifacts.set(path, content);
          }
        };
      }
    })
  });
  return {
    artifacts,
    element,
    command(command) {
      element('pg-term-input').value = command;
      return element('pg-term-form').dispatch('submit');
    },
    saveNewSchema() {
      save(schemaPath, 'type Latest { name: String }');
    }
  };
}

test('the terminal and Jim files render models from both external modules', async () => {
  const workbench = await startWorkbench(async (key) => (json, ir) => {
    const types = key === 'rust' ? JSON.parse(json).types : ir.types;
    return `External ${key} model ${types[0].name}`;
  });
  await workbench.command('wesley emit rust');
  await workbench.command('wesley emit typescript');

  assert.equal(workbench.artifacts.get(rustPath), 'External rust model Initial');
  assert.equal(workbench.artifacts.get(typescriptPath), 'External typescript model Initial');
  assert.match(workbench.element('pg-term-output').textContent, /External rust model Initial/);
  assert.match(
    workbench.element('pg-term-output').textContent,
    /External typescript model Initial/
  );
});

test('earlier model generation does not overwrite the latest model preview', async () => {
  const earlier = Promise.withResolvers();
  const workbench = await startWorkbench(async (key) => (_json, ir) => {
    const [model] = ir.types;
    if (key === 'rust' && model.name === 'Initial') return earlier.promise;
    return `External ${key} model ${model.name}`;
  });
  const firstCommand = workbench.command('wesley emit rust');
  workbench.saveNewSchema();
  await workbench.command('wesley emit rust');
  earlier.resolve('External rust model Initial');
  await firstCommand;

  assert.equal(workbench.artifacts.get(rustPath), 'External rust model Latest');
  workbench.element('pg-tab-rs').dispatch('click');
  assert.equal(workbench.element('pg-panel-rs').textContent, 'External rust model Latest');
});

test('a failed emitter can recover on the next compile while other models remain available', async () => {
  const rustAttempts = [];
  const workbench = await startWorkbench(async (key, attempt) => {
    if (key === 'rust') {
      rustAttempts.push(attempt);
      if (attempt === 1) throw new Error('Rust emitter unavailable');
    }
    return (_json, ir) => `External ${key} model ${ir.types[0].name}`;
  });

  await workbench.command('wesley emit rust');
  await workbench.command('wesley emit typescript');
  assert.match(workbench.element('pg-term-output').textContent, /Rust emitter unavailable/);
  assert.equal(workbench.artifacts.get(typescriptPath), 'External typescript model Initial');
  assert.equal(workbench.element('pg-status').dataset.error, 'false');

  workbench.saveNewSchema();
  await workbench.command('wesley emit rust');
  assert.equal(workbench.artifacts.get(rustPath), 'External rust model Latest');
  assert.deepEqual(rustAttempts, [1, 2]);
});

test('clearing the terminal discards a pending model command', async () => {
  const model = Promise.withResolvers();
  const workbench = await startWorkbench(async () => () => model.promise);
  const pending = workbench.command('wesley emit rust');
  await workbench.command('clear');
  model.resolve('External Rust model');
  await pending;

  assert.equal(workbench.element('pg-term-output').textContent, '');
});
