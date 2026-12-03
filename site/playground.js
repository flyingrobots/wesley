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

function mapPgType(base) {
  switch (base) {
    case 'ID':
      return 'UUID';
    case 'Int':
      return 'INTEGER';
    case 'Float':
      return 'DOUBLE PRECISION';
    case 'Boolean':
      return 'BOOLEAN';
    case 'DateTime':
      return 'TIMESTAMPTZ';
    default:
      return 'TEXT';
  }
}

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

function irToPostgresSql(ir) {
  const types = Array.isArray(ir.types) ? ir.types : [];
  const tables = types.filter((t) => t.kind === 'OBJECT');
  if (tables.length === 0) return '-- Add an object type to generate Postgres DDL';

  return tables
    .map((t) => {
      const cols = (t.fields || []).map((f) => {
        const parts = [`  "${f.name}" ${mapPgType(f.type?.base || 'String')}`];
        const dir = f.directives || {};
        if (dir.wes_pk) parts.push('PRIMARY KEY');
        if (f.type?.nullable === false) parts.push('NOT NULL');
        if (dir.wes_unique) parts.push('UNIQUE');
        if (dir.wes_default?.value) {
          parts.push(`DEFAULT ${dir.wes_default.value}`);
        }
        if (dir.wes_fk?.ref) {
          const [refTable, refCol] = String(dir.wes_fk.ref).split('.');
          if (refTable && refCol) {
            parts.push(`REFERENCES "${refTable}"("${refCol}")`);
          }
        }
        return parts.join(' ');
      });
      return `CREATE TABLE IF NOT EXISTS "${t.name}" (\n${cols.join(',\n')}\n);`;
    })
    .join('\n\n');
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
  const {
    memory,
    wesley_alloc: alloc,
    wesley_free: free,
    wesley_compile: compile
  } = instance.exports;
  const encoder = new TextEncoder();
  const decoder = new TextDecoder();

  return function compileSdl(sdl) {
    const input = encoder.encode(sdl);
    const inPtr = alloc(input.length);
    new Uint8Array(memory.buffer, inPtr, input.length).set(input);
    const packed = compile(inPtr, input.length);
    free(inPtr, input.length);

    const outPtr = Number(packed >> 32n);
    const outLen = Number(packed & 0xffffffffn);
    const json = decoder.decode(new Uint8Array(memory.buffer, outPtr, outLen));
    free(outPtr, outLen);
    return JSON.parse(json);
  };
}

function renderTableResult(container, result) {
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

function initPlayground() {
  const jimHostEl = document.getElementById('pg-jim-host');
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
  let jimHandle = null;
  let jimFailed = false;
  let activeFile = 'schema';
  let lastCompiled = null;
  let db = null;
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
      if (!jimFailed && jimHostEl) {
        jimHostEl.hidden = false;
        editorEl.hidden = true;
      } else {
        if (jimHostEl) jimHostEl.hidden = true;
        editorEl.hidden = false;
      }
      readonlyEl.hidden = true;
    } else {
      if (jimHostEl) jimHostEl.hidden = true;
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
    } else {
      statusEl.textContent = 'Compiled in browser via wesley-core WASM';
      statusEl.dataset.error = 'false';
      hashEl.textContent = lastCompiled.registryHash.slice(0, 12);
    }
  }

  function runCompile() {
    if (!compileWasm) return;
    const res = compileWasm(editorEl.value);
    if (!res.ok) {
      lastCompiled = res;
      renderWorkbench();
      return;
    }
    const irObj = JSON.parse(res.irJson);
    lastCompiled = {
      ...res,
      sql: irToPostgresSql(irObj),
      zod: irToZod(irObj)
    };
    if (jimHandle) {
      jimHandle.setFile('/workspace/build/wesley.ir.json', lastCompiled.irJson, { readOnly: true });
      jimHandle.setFile('/workspace/build/schema.sql', lastCompiled.sql, { readOnly: true });
      jimHandle.setFile('/workspace/build/types.ts', lastCompiled.typescript, { readOnly: true });
      jimHandle.setFile('/workspace/build/models.rs', lastCompiled.rust, { readOnly: true });
      jimHandle.setFile('/workspace/build/schemas.zod.ts', lastCompiled.zod, { readOnly: true });
    }
    renderWorkbench();
  }

  async function ensureDbAndApply() {
    bootDbBtn.disabled = true;
    bootDbBtn.textContent = 'Booting PGLite...';
    try {
      if (!db) {
        const { PGlite } =
          await import('https://cdn.jsdelivr.net/npm/@electric-sql/pglite@0.2.15/dist/index.js');
        db = new PGlite();
      }
      if (lastCompiled?.ok && lastCompiled.sql) {
        await db.exec(lastCompiled.sql);
      }
      try {
        await db.exec(`
          INSERT INTO "User" (email) VALUES ('ada@flyingrobots.dev') ON CONFLICT DO NOTHING;
          INSERT INTO "Post" (user_id, title, published)
          SELECT id, 'Hello from Wesley WASM', true FROM "User" LIMIT 1;
        `);
      } catch {
        // Ignore default seed if user customized schema columns
      }
      const res = await db.query(sqlInputEl.value);
      renderTableResult(dbOutEl, res);
      runSqlBtn.disabled = false;
      bootDbBtn.textContent = 'Re-apply Schema';
      return res;
    } finally {
      bootDbBtn.disabled = false;
    }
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
          '  wesley db apply           Boot PGLite and apply generated DDL',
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
    if (!lastCompiled.ok && cmd.startsWith('wesley ')) {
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
        const res = await ensureDbAndApply();
        appendTerm(
          `Applied Postgres DDL to PGLite (${res.rows?.length ?? 0} rows in view).`,
          'term-line--ok'
        );
      } catch (err) {
        appendTerm(`db error: ${err}`, 'term-line--err');
      }
    } else if (cmd.startsWith('wesley db query ')) {
      const sql = cmd.slice('wesley db query '.length).trim();
      try {
        if (!db) await ensureDbAndApply();
        sqlInputEl.value = sql;
        const res = await db.query(sql);
        renderTableResult(dbOutEl, res);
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
    execCommand(val);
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

  bootDbBtn.addEventListener('click', () => {
    ensureDbAndApply().catch((err) => {
      dbOutEl.textContent = String(err);
    });
  });

  runSqlBtn.addEventListener('click', async () => {
    if (!db) return;
    try {
      const res = await db.query(sqlInputEl.value);
      renderTableResult(dbOutEl, res);
    } catch (err) {
      dbOutEl.textContent = String(err);
    }
  });

  appendTerm('Wesley browser workbench ready. Type "help" or click a command above.');

  if (jimHostEl) {
    let jimCompileTimer = null;
    import('./jim-web.js')
      .then(async ({ mountJimBrowser }) => {
        jimHandle = await mountJimBrowser(jimHostEl, {
          workingDirectory: '/workspace',
          initialFile: '/workspace/schema.graphql',
          storage: window.localStorage,
          files: {
            '/workspace/schema.graphql': { content: editorEl.value, readOnly: false },
            '/workspace/build/wesley.ir.json': {
              content: '// Compile to generate IR',
              readOnly: true
            },
            '/workspace/build/schema.sql': {
              content: '-- Compile to generate SQL',
              readOnly: true
            },
            '/workspace/build/types.ts': {
              content: '// Compile to generate TypeScript',
              readOnly: true
            },
            '/workspace/build/models.rs': {
              content: '// Compile to generate Rust',
              readOnly: true
            },
            '/workspace/build/schemas.zod.ts': {
              content: '// Compile to generate Zod',
              readOnly: true
            }
          },
          onChange: (filePath, content) => {
            if (filePath === '/workspace/schema.graphql') {
              editorEl.value = content;
              window.clearTimeout(jimCompileTimer);
              jimCompileTimer = window.setTimeout(runCompile, 220);
            }
          },
          onSave: (filePath, content) => {
            if (filePath === '/workspace/schema.graphql') {
              editorEl.value = content;
              runCompile();
            }
          }
        });
        const persisted = jimHandle.getFile('/workspace/schema.graphql');
        if (typeof persisted === 'string' && persisted.length > 0) {
          editorEl.value = persisted;
        }
        renderWorkbench();
        appendTerm('jim-web canvas editor mounted (localStorage-backed).', 'term-line--ok');
        return jimHandle;
      })
      .catch((err) => {
        jimHandle = null;
        jimFailed = true;
        if (jimHostEl) jimHostEl.hidden = true;
        editorEl.hidden = false;
        appendTerm(`jim-web fallback to textarea: ${err.message}`, 'term-line--err');
      });
  }

  loadWesleyWasm()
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

initPlayground();
