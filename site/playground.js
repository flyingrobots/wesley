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
  const editorEl = document.getElementById('pg-sdl-editor');
  const irEl = document.getElementById('pg-ir-output');
  const outEl = document.getElementById('pg-target-output');
  const hashEl = document.getElementById('pg-hash-badge');
  const statusEl = document.getElementById('pg-status');
  const tabBtns = Array.from(document.querySelectorAll('[data-pg-tab]'));
  const bootDbBtn = document.getElementById('pg-boot-db');
  const runSqlBtn = document.getElementById('pg-run-sql');
  const sqlInputEl = document.getElementById('pg-sql-query');
  const dbOutEl = document.getElementById('pg-db-result');

  if (
    !editorEl ||
    !irEl ||
    !outEl ||
    !hashEl ||
    !statusEl ||
    !bootDbBtn ||
    !runSqlBtn ||
    !sqlInputEl ||
    !dbOutEl
  ) {
    return;
  }

  editorEl.value = DEFAULT_SDL;
  let compileWasm = null;
  let activeTab = 'sql';
  let lastCompiled = null;
  let db = null;

  function renderOutputs() {
    if (!lastCompiled) return;
    if (!lastCompiled.ok) {
      statusEl.textContent = lastCompiled.error;
      statusEl.dataset.error = 'true';
      return;
    }

    statusEl.textContent = 'Compiled in browser via wesley-core WASM';
    statusEl.dataset.error = 'false';
    hashEl.textContent = lastCompiled.registryHash.slice(0, 12);
    irEl.textContent = lastCompiled.irJson;

    for (let i = 0; i < tabBtns.length; i += 1) {
      tabBtns[i].setAttribute(
        'aria-selected',
        tabBtns[i].dataset.pgTab === activeTab ? 'true' : 'false'
      );
    }

    if (activeTab === 'sql') outEl.textContent = lastCompiled.sql;
    else if (activeTab === 'ts') outEl.textContent = lastCompiled.typescript;
    else if (activeTab === 'rs') outEl.textContent = lastCompiled.rust;
    else outEl.textContent = lastCompiled.zod;
  }

  function runCompile() {
    if (!compileWasm) return;
    const res = compileWasm(editorEl.value);
    if (!res.ok) {
      lastCompiled = res;
      renderOutputs();
      return;
    }
    const irObj = JSON.parse(res.irJson);
    lastCompiled = {
      ...res,
      sql: irToPostgresSql(irObj),
      zod: irToZod(irObj)
    };
    renderOutputs();
  }

  let debounceTimer = null;
  editorEl.addEventListener('input', () => {
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(runCompile, 180);
  });

  for (let i = 0; i < tabBtns.length; i += 1) {
    tabBtns[i].addEventListener('click', () => {
      activeTab = tabBtns[i].dataset.pgTab;
      renderOutputs();
    });
  }

  bootDbBtn.addEventListener('click', async () => {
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
      // Seed demo rows if User/Post tables exist
      try {
        await db.exec(`
          INSERT INTO "User" (email) VALUES ('ada@flyingrobots.dev') ON CONFLICT DO NOTHING;
          INSERT INTO "Post" (user_id, title, published)
          SELECT id, 'Hello from Wesley WASM', true FROM "User" LIMIT 1;
        `);
      } catch {
        // User may have edited the schema; ignore default seed if columns differ
      }
      const res = await db.query(sqlInputEl.value);
      renderTableResult(dbOutEl, res);
      runSqlBtn.disabled = false;
      bootDbBtn.textContent = 'Re-apply Schema';
    } catch (err) {
      dbOutEl.textContent = String(err);
    } finally {
      bootDbBtn.disabled = false;
    }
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

  loadWesleyWasm()
    .then((fn) => {
      compileWasm = fn;
      runCompile();
      return fn;
    })
    .catch((err) => {
      statusEl.textContent = `WASM load failed: ${err.message}`;
      statusEl.dataset.error = 'true';
    });
}

initPlayground();
