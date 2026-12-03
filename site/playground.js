import { irToPostgresSql } from './playground-sql.js';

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

function mapZodType(field) {
  const base = field.type?.base || 'String';
  let expr = 'z.string()';
  if (base === 'ID') expr = 'z.string().uuid()';
  else if (base === 'Int') expr = 'z.number().int()';
  else if (base === 'Float') expr = 'z.number()';
  else if (base === 'Boolean') expr = 'z.boolean()';
  else if (base === 'DateTime') expr = 'z.string().datetime()';

  if (field.type?.isList) expr = `z.array(${expr})`;
  if (field.type?.nullable !== false) expr = `${expr}.nullable()`;
  return expr;
}

function irToZod(ir) {
  const types = Array.isArray(ir.types) ? ir.types : [];
  const objects = types.filter((t) => t.kind === 'OBJECT');
  if (objects.length === 0) return '// Add an object type to generate Zod schemas';

  const header = `import { z } from 'zod';\n\n`;
  const blocks = objects.map((t) => {
    const fields = (t.fields || []).map((f) => `  ${f.name}: ${mapZodType(f)},`);
    return `export const ${t.name}Schema = z.object({\n${fields.join('\n')}\n});`;
  });
  return header + blocks.join('\n\n');
}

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
      td.textContent = val === null || val === undefined ? 'NULL' : String(val);
      tr.appendChild(td);
    }
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  container.appendChild(table);
}

async function openPGlite() {
  const { PGlite } =
    await import('https://cdn.jsdelivr.net/npm/@electric-sql/pglite@0.2.15/dist/index.js');
  return new PGlite();
}

export function initPlayground({
  document = globalThis.document,
  loadCompiler = loadWesleyWasm,
  openDatabase = openPGlite
} = {}) {
  const editorEl = document.getElementById('pg-sdl-editor');
  const readonlyEl = document.getElementById('pg-readonly-view');
  const hashEl = document.getElementById('pg-hash-badge');
  const statusEl = document.getElementById('pg-status');
  const fileTabs = Array.from(document.querySelectorAll('[data-wb-file]'));
  const termOutEl = document.getElementById('pg-term-output');
  const termForm = document.getElementById('pg-term-form');
  const termInput = document.getElementById('pg-term-input');
  const chipBtns = Array.from(document.querySelectorAll('[data-cmd]'));
  const bootDbBtn = document.getElementById('pg-boot-db');
  const runSqlBtn = document.getElementById('pg-run-sql');
  const sqlInputEl = document.getElementById('pg-sql-query');
  const dbOutEl = document.getElementById('pg-db-result');

  if (
    !editorEl ||
    !readonlyEl ||
    !hashEl ||
    !statusEl ||
    !termOutEl ||
    !termForm ||
    !termInput ||
    !bootDbBtn ||
    !runSqlBtn ||
    !sqlInputEl ||
    !dbOutEl
  ) {
    return;
  }

  editorEl.value = DEFAULT_SDL;
  let compileWasm = null;
  let activeFile = 'schema';
  let lastCompiled = null;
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
    for (let i = 0; i < fileTabs.length; i += 1) {
      fileTabs[i].setAttribute(
        'aria-selected',
        fileTabs[i].dataset.wbFile === activeFile ? 'true' : 'false'
      );
    }

    if (activeFile === 'schema') {
      editorEl.hidden = false;
      readonlyEl.hidden = true;
    } else {
      editorEl.hidden = true;
      readonlyEl.hidden = false;
      if (!lastCompiled) {
        readonlyEl.textContent = '// Waiting for wesley_wasm.wasm...';
      } else if (!lastCompiled.ok) {
        readonlyEl.textContent = `// Compilation failed:\n// ${lastCompiled.error}`;
      } else if (activeFile === 'ir') {
        readonlyEl.textContent = lastCompiled.irJson;
      } else if (activeFile === 'sql') {
        readonlyEl.textContent = lastCompiled.sql;
      } else if (activeFile === 'ts') {
        readonlyEl.textContent = lastCompiled.typescript;
      } else if (activeFile === 'rs') {
        readonlyEl.textContent = lastCompiled.rust;
      } else {
        readonlyEl.textContent = lastCompiled.zod;
      }
    }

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

  function runCompile() {
    if (!compileWasm) return;
    const sdl = editorEl.value;
    try {
      const res = compileWasm(sdl);
      lastCompiled = { ...res, sdl };
      if (res.ok) {
        const ir = JSON.parse(res.irJson);
        lastCompiled.sql = irToPostgresSql(ir);
        lastCompiled.zod = irToZod(ir);
      }
    } catch (error) {
      lastCompiled = {
        sdl,
        ok: false,
        error: error instanceof Error ? error.message : String(error)
      };
    }
    renderWorkbench();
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
    if (db === queriedDatabase) renderTableResult(dbOutEl, result);
    return result;
  }

  async function execCommand(rawCmd) {
    const cmd = rawCmd.trim();
    if (!cmd) return;
    cmdHistory.push(cmd);
    historyIdx = cmdHistory.length;
    appendTerm(`wesley$ ${cmd}`, 'term-line--cmd');

    if (cmd === 'clear') {
      termOutEl.replaceChildren();
      return;
    }
    if (cmd === 'help') {
      appendTerm(
        [
          'Available commands:',
          '  wesley doctor             Check WASM compiler & PGLite status',
          '  wesley schema lower       Lower schema.graphql to L1 IR JSON',
          '  wesley schema hash        Print L1 registry SHA-256 hash',
          '  wesley emit rust          Emit Rust models from schema.graphql',
          '  wesley emit typescript    Emit TypeScript declarations',
          '  wesley emit postgres      Emit Postgres DDL from L1 IR',
          '  wesley db apply           Create a fresh PGLite database from the schema',
          '  wesley db query <SQL>     Run SQL against in-browser PGLite',
          '  clear                     Clear terminal output'
        ].join('\n')
      );
      return;
    }
    if (cmd === 'wesley doctor') {
      appendTerm(
        `wasm-compiler: ${compileWasm ? 'ready (wesley_wasm.wasm)' : 'loading'}\npglite-db:     ${db ? 'running' : 'idle (run wesley db apply)'}`,
        'term-line--ok'
      );
      return;
    }
    if (!lastCompiled) {
      appendTerm('wesley_wasm.wasm is still loading...', 'term-line--err');
      return;
    }
    if (!lastCompiled.ok && cmd.startsWith('wesley ') && cmd !== 'wesley db apply') {
      appendTerm(`error: ${lastCompiled.error}`, 'term-line--err');
      return;
    }

    if (cmd.startsWith('wesley schema lower')) {
      appendTerm(lastCompiled.irJson);
    } else if (cmd.startsWith('wesley schema hash')) {
      appendTerm(lastCompiled.registryHash, 'term-line--ok');
    } else if (cmd.startsWith('wesley emit rust')) {
      appendTerm(lastCompiled.rust);
    } else if (cmd.startsWith('wesley emit typescript')) {
      appendTerm(lastCompiled.typescript);
    } else if (cmd.startsWith('wesley emit postgres')) {
      appendTerm(lastCompiled.sql);
    } else if (cmd === 'wesley db apply') {
      try {
        await ensureDbAndApply();
        appendTerm('Applied Postgres DDL to a fresh PGLite database.', 'term-line--ok');
      } catch (err) {
        appendTerm(`db error: ${err}`, 'term-line--err');
      }
    } else if (cmd.startsWith('wesley db query ')) {
      const sql = cmd.slice('wesley db query '.length).trim();
      try {
        if (applyingSchema) await applyingSchema;
        if (!db) await ensureDbAndApply();
        sqlInputEl.value = sql;
        const res = await showDatabaseQuery(sql);
        appendTerm(JSON.stringify(res.rows || [], null, 2), 'term-line--ok');
      } catch (err) {
        appendTerm(`sql error: ${err}`, 'term-line--err');
      }
    } else {
      appendTerm(`unknown command: ${cmd} (type "help" for commands)`, 'term-line--err');
    }
  }

  let debounceTimer = null;
  editorEl.addEventListener('input', () => {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(runCompile, 180);
  });

  for (let i = 0; i < fileTabs.length; i += 1) {
    fileTabs[i].addEventListener('click', () => {
      activeFile = fileTabs[i].dataset.wbFile;
      renderWorkbench();
    });
  }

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
      dbOutEl.textContent = String(err);
    }
  });

  runSqlBtn.addEventListener('click', async () => {
    if (!db) return;
    try {
      await showDatabaseQuery(sqlInputEl.value);
    } catch (err) {
      dbOutEl.textContent = String(err);
    }
  });

  appendTerm('Wesley browser workbench ready. Type "help" or click a command above.');

  return loadCompiler()
    .then((fn) => {
      compileWasm = fn;
      runCompile();
      appendTerm('wesley_wasm.wasm loaded (wesley-core + rust/ts emitters).', 'term-line--ok');
      return fn;
    })
    .catch((err) => {
      statusEl.textContent = `WASM load failed: ${err.message}`;
      statusEl.dataset.error = 'true';
      appendTerm(`WASM load failed: ${err.message}`, 'term-line--err');
    });
}

if (globalThis.document) void initPlayground();
