import { irToPostgresSql } from './playground-sql.js';
import { irToZod } from './playground-zod.js';

const LEGACY_PLAYGROUND_COMMANDS = new Map([
  ['wesley db apply', 'db apply'],
  ['wesley emit postgres', 'preview sql']
]);

const WORKSPACE_SCHEMA = '/workspace/schema.graphql';
const MODEL_EMITTERS = {
  rust: { name: 'Rust', path: './emitters/wesley_rust_web.mjs' },
  typescript: { name: 'TypeScript', path: './emitters/typescript.mjs' }
};

const WORKSPACE_ARTIFACTS = {
  ir: { key: 'irJson', path: '/workspace/build/wesley.ir.json' },
  sql: { key: 'sql', path: '/workspace/build/schema.sql' },
  ts: { key: 'typescript', path: '/workspace/build/types.ts' },
  rs: { key: 'rust', path: '/workspace/build/models.rs' },
  zod: { key: 'zod', path: '/workspace/build/schemas.zod.ts' }
};

const DEFAULT_SDL = `scalar DateTime

type User @wes_table {
  id: ID! @wes_pk @wes_default(value: "gen_random_uuid()")
  email: String! @wes_unique
  created_at: DateTime! @wes_default(value: "now()")
}

type Post @wes_table {
  id: ID! @wes_pk @wes_default(value: "gen_random_uuid()")
  user_id: ID! @wes_fk(ref: "User.id")
  title: String!
  published: Boolean! @wes_default(value: "false")
}`;

async function loadWesleyWasm() {
  const response = await fetch('./wesley_wasm.wasm');
  if (!response.ok) {
    throw new Error(`Failed to fetch wesley_wasm.wasm (${response.status})`);
  }
  const bytes = await response.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return bindWesleyCompiler(instance.exports);
}

export function bindWesleyCompiler(exports) {
  const { memory, wesley_alloc: alloc, wesley_free: free, wesley_compile: compile } = exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  return function compileSdl(sdl) {
    const input = encoder.encode(sdl);
    const inPtr = alloc(input.length) >>> 0;
    if (inPtr === 0) throw new Error('The compiler could not allocate memory for the schema');
    let packed;
    try {
      new Uint8Array(memory.buffer, inPtr, input.length).set(input);
      packed = compile(inPtr, input.length);
    } finally {
      free(inPtr, input.length);
    }
    if (packed === 0n) throw new Error('The compiler could not return a result');

    const outPtr = Number((packed >> 32n) & 0xffffffffn);
    const outLen = Number(packed & 0xffffffffn);
    let json;
    try {
      json = decoder.decode(new Uint8Array(memory.buffer, outPtr, outLen));
    } finally {
      free(outPtr, outLen);
    }
    return JSON.parse(json);
  };
}

function serializeDatabaseArrayValue(_key, item) {
  if (typeof item === 'bigint' || (typeof item === 'number' && !Number.isFinite(item))) {
    return String(item);
  }
  return item;
}

function renderTableResult(container, result) {
  const document = container.ownerDocument;
  container.replaceChildren();
  const rows = result?.rows || [];
  const fields = result?.fields || [];
  if (fields.length === 0) {
    const p = document.createElement('p');
    p.className = 'db-empty';
    p.textContent = `Query executed (${result?.affectedRows ?? 0} rows affected).`;
    container.appendChild(p);
    return;
  }

  const table = document.createElement('table');
  table.className = 'db-table';
  const thead = document.createElement('thead');
  const headRow = document.createElement('tr');
  for (let i = 0; i < fields.length; i += 1) {
    const th = document.createElement('th');
    th.textContent = fields[i].name;
    headRow.appendChild(th);
  }
  thead.appendChild(headRow);
  table.appendChild(thead);

  const tbody = document.createElement('tbody');
  for (let r = 0; r < rows.length; r += 1) {
    const tr = document.createElement('tr');
    for (let c = 0; c < fields.length; c += 1) {
      const td = document.createElement('td');
      const val = rows[r][fields[c].name];
      td.textContent = Array.isArray(val)
        ? JSON.stringify(val, serializeDatabaseArrayValue)
        : String(val ?? 'SQL NULL');
      if (val === null || val === undefined) td.className = 'db-null';
      tr.appendChild(td);
    }
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
}

async function openPGlite() {
  const { PGlite } =
    await import('https://cdn.jsdelivr.net/npm/@electric-sql/pglite@0.6.1/dist/index.js');
  return new PGlite();
}

async function loadDefaultModelEmitter(key, attempt) {
  const url = new URL(MODEL_EMITTERS[key].path, import.meta.url);
  // Some browsers retain failed imports in the document's module map.
  if (attempt > 1) url.searchParams.set('retry', String(attempt));
  const bindings = await import(url);
  if (key === 'rust') {
    await bindings.default();
    return bindings.emitRust;
  }
  return (_json, ir) => bindings.emitModels(ir);
}

export function initPlayground({
  document = globalThis.document,
  loadCompiler = loadWesleyWasm,
  loadModelEmitter = loadDefaultModelEmitter,
  loadEditor = () => import('./jim-web.js'),
  openDatabase = openPGlite
} = {}) {
  const editorEl = document.getElementById('pg-sdl-editor');
  const jimHostEl = document.getElementById('pg-jim-host');
  const hashEl = document.getElementById('pg-hash-badge');
  const statusEl = document.getElementById('pg-status');
  const fileTabs = Array.from(document.querySelectorAll('[data-wb-file]'));
  const filePanels = fileTabs.map((tab) =>
    document.getElementById(tab.getAttribute('aria-controls'))
  );
  const termOutEl = document.getElementById('pg-term-output');
  const termForm = document.getElementById('pg-term-form');
  const termInput = document.getElementById('pg-term-input');
  const chipBtns = Array.from(document.querySelectorAll('[data-cmd]'));
  const bootDbBtn = document.getElementById('pg-boot-db');
  const runSqlBtn = document.getElementById('pg-run-sql');
  const sqlInputEl = document.getElementById('pg-sql-query');
  const dbOutEl = document.getElementById('pg-db-result');
  const dbStatusEl = document.getElementById('pg-db-status');

  if (
    !editorEl ||
    !hashEl ||
    !statusEl ||
    !termOutEl ||
    !termForm ||
    !termInput ||
    !bootDbBtn ||
    !runSqlBtn ||
    !sqlInputEl ||
    !dbOutEl ||
    !dbStatusEl
  ) {
    return;
  }

  editorEl.value = DEFAULT_SDL;
  let compileWasm = null;
  let jimHandle = null;
  let jimFailed = false;
  let debounceTimer = null;
  let activeFile = 0;
  let lastCompiled = null;
  const modelEmitters = new Map();
  let terminalRevision = 0;
  let db = null;
  let applyingSchema = null;
  const cmdHistory = [];
  let historyIdx = -1;

  function appendTerm(text, cls = '') {
    const line = document.createElement('div');
    if (cls) line.className = cls;
    line.textContent = text;
    termOutEl.appendChild(line);
    termOutEl.scrollTop = termOutEl.scrollHeight;
  }

  function renderWorkbench() {
    fileTabs.forEach((tab, index) => {
      const active = index === activeFile;
      tab.setAttribute('aria-selected', String(active));
      tab.tabIndex = active ? 0 : -1;
      filePanels[index].hidden = !active;
    });

    const file = fileTabs[activeFile]?.dataset.wbFile;
    if (!file || file === 'schema') {
      if (jimHostEl && jimHandle) {
        jimHostEl.hidden = jimFailed;
        editorEl.hidden = !jimFailed;
      }
      return;
    }
    if (jimHostEl) jimHostEl.hidden = true;
    filePanels[activeFile].textContent = artifactText(WORKSPACE_ARTIFACTS[file].key);
  }

  function artifactText(key) {
    if (!lastCompiled) return '// Waiting for wesley_wasm.wasm...';
    if (!lastCompiled.ok) return `// Compilation failed:\n// ${lastCompiled.error}`;
    return lastCompiled[key];
  }

  function refreshCompilation() {
    if (jimHandle) {
      for (const { key, path } of Object.values(WORKSPACE_ARTIFACTS)) {
        jimHandle.setFile(path, artifactText(key), { readOnly: true });
      }
    }
    renderWorkbench();
    renderCompilerStatus();
  }

  function renderCompilerStatus() {
    if (!lastCompiled) return;
    if (!lastCompiled.ok) {
      statusEl.textContent = lastCompiled.error;
      statusEl.dataset.error = 'true';
      hashEl.textContent = '—';
    } else {
      statusEl.textContent = 'Compiled in browser via wesley-core WASM';
      statusEl.dataset.error = 'false';
      hashEl.textContent = lastCompiled.registryHash.slice(0, 12);
    }
  }

  function modelEmitter(key) {
    const previous = modelEmitters.get(key);
    if (previous?.pending) return previous.pending;
    const attempt = (previous?.attempt ?? 0) + 1;
    const pending = Promise.resolve()
      .then(() => loadModelEmitter(key, attempt))
      .catch((error) => {
        modelEmitters.set(key, { attempt });
        throw error;
      });
    modelEmitters.set(key, { attempt, pending });
    return pending;
  }

  async function generateModel(compiled, key, ir) {
    let result;
    try {
      const emit = await modelEmitter(key);
      result = { ok: true, text: await emit(compiled.irJson, ir) };
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error);
      result = { ok: false, text: `${MODEL_EMITTERS[key].name} generation failed: ${reason}` };
    }
    compiled[key] = result.ok ? result.text : `// ${result.text}`;
    if (lastCompiled === compiled) refreshCompilation();
    return result;
  }

  function runCompile() {
    clearTimeout(debounceTimer);
    if (!compileWasm) return;
    const sdl = editorEl.value;
    try {
      const res = compileWasm(sdl);
      lastCompiled = { ...res, sdl };
      if (res.ok) {
        const ir = JSON.parse(res.irJson);
        lastCompiled.sql = irToPostgresSql(ir);
        lastCompiled.zod = irToZod(ir);
        lastCompiled.models = {};
        for (const [key, { name }] of Object.entries(MODEL_EMITTERS)) {
          lastCompiled[key] = `// Generating ${name}…`;
          lastCompiled.models[key] = generateModel(lastCompiled, key, ir);
        }
      }
    } catch (error) {
      lastCompiled = {
        sdl,
        ok: false,
        error: error instanceof Error ? error.message : String(error)
      };
    }
    refreshCompilation();
  }

  async function replaceDatabase(compiled) {
    const next = await openDatabase();
    try {
      await next.exec(compiled.sql);
      if (compiled.sdl === DEFAULT_SDL) {
        await next.exec(`
          INSERT INTO "User" (email) VALUES ('ada@flyingrobots.dev');
          INSERT INTO "Post" (user_id, title, published)
          SELECT id, 'Hello from Wesley WASM', true FROM "User" LIMIT 1;
        `);
      }
    } catch (error) {
      await next.close();
      throw error;
    }

    const previous = db;
    db = next;
    dbOutEl.textContent = 'Schema applied. Run a query to view rows.';
    dbStatusEl.textContent = dbOutEl.textContent;
    if (previous) await previous.close();
  }

  async function ensureDbAndApply() {
    if (applyingSchema) {
      throw new Error('A schema apply is already running. Try again when it finishes.');
    }
    if (!lastCompiled?.ok || lastCompiled.sdl !== editorEl.value) runCompile();
    if (!lastCompiled?.ok) {
      throw new Error(lastCompiled?.error || 'The schema compiler is still loading');
    }

    bootDbBtn.disabled = true;
    runSqlBtn.disabled = true;
    bootDbBtn.textContent = 'Applying schema…';
    applyingSchema = replaceDatabase(lastCompiled);
    try {
      await applyingSchema;
    } finally {
      applyingSchema = null;
      bootDbBtn.disabled = false;
      runSqlBtn.disabled = !db;
      bootDbBtn.textContent = db ? 'Reset database from schema' : 'Boot PGLite';
    }
  }

  async function showDatabaseQuery(sql) {
    const queriedDatabase = db;
    const result = await queriedDatabase.query(sql);
    if (db === queriedDatabase) {
      renderTableResult(dbOutEl, result);
      const returnsRows = (result.fields?.length ?? 0) > 0;
      const count = returnsRows ? (result.rows?.length ?? 0) : (result.affectedRows ?? 0);
      dbStatusEl.textContent = `${count} ${count === 1 ? 'row' : 'rows'} ${returnsRows ? 'returned' : 'affected'}.`;
    }
  }

  function showDatabaseError(error) {
    dbOutEl.textContent = String(error);
    dbStatusEl.textContent = dbOutEl.textContent;
  }

  async function execCommand(rawCmd) {
    const entered = rawCmd.trim();
    if (!entered) return;
    const cmd =
      LEGACY_PLAYGROUND_COMMANDS.get(entered) ??
      (entered.startsWith('wesley db query ') ? entered.slice('wesley '.length) : entered);
    cmdHistory.push(entered);
    historyIdx = cmdHistory.length;
    appendTerm(`playground> ${entered}`, 'term-line--cmd');

    if (cmd === 'clear') {
      terminalRevision += 1;
      termOutEl.replaceChildren();
      return;
    }
    if (cmd === 'help') {
      appendTerm(
        [
          'Playground commands:',
          '  wesley doctor             Check WASM compiler & PGLite status',
          '  wesley schema lower       Lower schema.graphql to L1 IR JSON',
          '  wesley schema hash        Print L1 registry SHA-256 hash',
          '  wesley emit rust          Emit Rust models from schema.graphql',
          '  wesley emit typescript    Emit TypeScript declarations',
          '  preview sql               Show the playground’s Postgres DDL',
          '  db apply                  Create a fresh PGLite database from the schema',
          '  db query <SQL>            Run SQL against in-browser PGLite',
          '  clear                     Clear terminal output'
        ].join('\n')
      );
      return;
    }
    if (cmd === 'wesley doctor') {
      appendTerm(
        `wasm-compiler: ${compileWasm ? 'ready (wesley_wasm.wasm)' : 'loading'}\npglite-db:     ${db ? 'running' : 'idle (run db apply)'}`,
        'term-line--ok'
      );
      return;
    }
    if (!lastCompiled) {
      appendTerm('wesley_wasm.wasm is still loading...', 'term-line--err');
      return;
    }
    if (!lastCompiled.ok && (cmd.startsWith('wesley ') || cmd === 'preview sql')) {
      appendTerm(`error: ${lastCompiled.error}`, 'term-line--err');
      return;
    }

    if (cmd.startsWith('wesley schema lower')) {
      appendTerm(lastCompiled.irJson);
    } else if (cmd.startsWith('wesley schema hash')) {
      appendTerm(lastCompiled.registryHash, 'term-line--ok');
    } else if (cmd.startsWith('wesley emit rust') || cmd.startsWith('wesley emit typescript')) {
      const key = cmd.startsWith('wesley emit rust') ? 'rust' : 'typescript';
      const commandRevision = terminalRevision;
      const result = await lastCompiled.models[key];
      if (terminalRevision === commandRevision) {
        appendTerm(result.text, result.ok ? '' : 'term-line--err');
      }
    } else if (cmd === 'preview sql') {
      appendTerm(lastCompiled.sql);
    } else if (cmd === 'db apply') {
      try {
        await ensureDbAndApply();
        appendTerm('Applied Postgres DDL to a fresh PGLite database.', 'term-line--ok');
      } catch (err) {
        appendTerm(`db error: ${err}`, 'term-line--err');
      }
    } else if (cmd.startsWith('db query ')) {
      const sql = cmd.slice('db query '.length).trim();
      try {
        if (applyingSchema) await applyingSchema;
        if (!db) await ensureDbAndApply();
        sqlInputEl.value = sql;
        await showDatabaseQuery(sql);
        appendTerm('Query finished. Results are in the database viewer.', 'term-line--ok');
      } catch (err) {
        appendTerm(`sql error: ${err}`, 'term-line--err');
      }
    } else {
      appendTerm(`unknown command: ${cmd} (type "help" for commands)`, 'term-line--err');
    }
  }

  function scheduleCompile() {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(runCompile, 180);
  }

  editorEl.addEventListener('input', scheduleCompile);

  async function mountEditor() {
    if (!jimHostEl) return;
    // Keep native focus traversal when the canvas consumes editor keystrokes.
    jimHostEl.addEventListener(
      'keydown',
      (event) => {
        if (event.key === 'Tab') event.stopPropagation();
      },
      { capture: true }
    );
    try {
      const { mountJimBrowser } = await loadEditor();
      const files = { [WORKSPACE_SCHEMA]: { content: editorEl.value, readOnly: false } };
      for (const { key, path } of Object.values(WORKSPACE_ARTIFACTS)) {
        files[path] = { content: artifactText(key), readOnly: true };
      }
      jimHostEl.hidden = false;
      editorEl.hidden = true;
      jimHandle = await mountJimBrowser(jimHostEl, {
        workingDirectory: '/workspace',
        initialFile: WORKSPACE_SCHEMA,
        storage: document.defaultView?.localStorage,
        files,
        onChange(file, content) {
          if (file !== WORKSPACE_SCHEMA) return;
          editorEl.value = content;
          scheduleCompile();
        },
        onSave(file, content) {
          if (file !== WORKSPACE_SCHEMA) return;
          editorEl.value = content;
          runCompile();
        }
      });
      const canvas = jimHostEl.querySelector?.('canvas');
      const hiddenTextarea = jimHostEl.querySelector?.('textarea');
      if (hiddenTextarea) hiddenTextarea.tabIndex = -1;
      if (canvas) canvas.tabIndex = 0;
      const persisted = jimHandle.getFile(WORKSPACE_SCHEMA);
      if (typeof persisted === 'string' && persisted !== editorEl.value) {
        editorEl.value = persisted;
        runCompile();
      } else {
        refreshCompilation();
      }
    } catch (error) {
      jimHandle = null;
      jimFailed = true;
      jimHostEl.hidden = true;
      editorEl.hidden = false;
      appendTerm(`Jim editor unavailable: ${error}`, 'term-line--err');
    }
  }

  fileTabs.forEach((tab, index) => {
    tab.addEventListener('click', () => {
      activeFile = index;
      renderWorkbench();
    });
    tab.addEventListener('keydown', (event) => {
      const previousFile = (index + fileTabs.length - 1) % fileTabs.length;
      const nextFile = (index + 1) % fileTabs.length;
      const destinations = {
        ArrowLeft: previousFile,
        ArrowRight: nextFile,
        Home: 0,
        End: fileTabs.length - 1
      };
      if (!Object.hasOwn(destinations, event.key)) return;
      event.preventDefault();
      activeFile = destinations[event.key];
      renderWorkbench();
      fileTabs[activeFile].focus();
    });
  });

  termForm.addEventListener('submit', (event) => {
    event.preventDefault();
    const val = termInput.value;
    termInput.value = '';
    return execCommand(val);
  });

  termInput.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowUp' && historyIdx > 0) {
      event.preventDefault();
      historyIdx -= 1;
      termInput.value = cmdHistory[historyIdx] || '';
    } else if (event.key === 'ArrowDown' && historyIdx < cmdHistory.length) {
      event.preventDefault();
      historyIdx += 1;
      termInput.value = cmdHistory[historyIdx] || '';
    }
  });

  for (let i = 0; i < chipBtns.length; i += 1) {
    chipBtns[i].addEventListener('click', () => {
      execCommand(chipBtns[i].dataset.cmd);
    });
  }

  bootDbBtn.addEventListener('click', async () => {
    try {
      await ensureDbAndApply();
      await showDatabaseQuery(sqlInputEl.value);
    } catch (err) {
      showDatabaseError(err);
    }
  });

  runSqlBtn.addEventListener('click', async () => {
    if (!db) return;
    try {
      await showDatabaseQuery(sqlInputEl.value);
    } catch (err) {
      showDatabaseError(err);
    }
  });

  appendTerm('Wesley browser workbench ready. Type "help" or click a command above.');

  const initializeCompiler = loadCompiler()
    .then((fn) => {
      compileWasm = fn;
      runCompile();
      appendTerm('wesley_wasm.wasm loaded (wesley-core).', 'term-line--ok');
      return fn;
    })
    .catch((err) => {
      lastCompiled = { ok: false, error: `WASM load failed: ${err.message}` };
      refreshCompilation();
      appendTerm(lastCompiled.error, 'term-line--err');
    });
  return Promise.all([initializeCompiler, mountEditor()]);
}

if (globalThis.document) void initPlayground();
