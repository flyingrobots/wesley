const SCHEMA_FIELDS = [
  {
    id: 'User.id',
    sdl: '  id: ID! @wes_pk',
    ir: '      { "name": "id", "type": { "base": "ID", "nullable": false }, "directives": { "wes_pk": true } }',
    sql: '  id UUID PRIMARY KEY,',
    ts: '  readonly id: string;',
    rs: '  pub id: String,'
  },
  {
    id: 'User.email',
    sdl: '  email: String! @wes_unique',
    ir: '      { "name": "email", "type": { "base": "String", "nullable": false }, "directives": { "wes_unique": true } }',
    sql: '  email TEXT UNIQUE NOT NULL,',
    ts: '  readonly email: string;',
    rs: '  pub email: String,'
  },
  {
    id: 'Post.id',
    sdl: '  id: ID! @wes_pk',
    ir: '      { "name": "id", "type": { "base": "ID", "nullable": false }, "directives": { "wes_pk": true } }',
    sql: '  id UUID PRIMARY KEY,',
    ts: '  readonly id: string;',
    rs: '  pub id: String,'
  },
  {
    id: 'Post.user_id',
    sdl: '  user_id: ID! @wes_fk(ref: "User.id")',
    ir: '      { "name": "user_id", "type": { "base": "ID", "nullable": false }, "directives": { "wes_fk": { "ref": "User.id" } } }',
    sql: '  user_id UUID NOT NULL REFERENCES "User"(id),',
    ts: '  readonly user_id: string;',
    rs: '  pub user_id: String,'
  },
  {
    id: 'Post.title',
    sdl: '  title: String!',
    ir: '      { "name": "title", "type": { "base": "String", "nullable": false } }',
    sql: '  title TEXT NOT NULL,',
    ts: '  readonly title: string;',
    rs: '  pub title: String,'
  },
  {
    id: 'Post.published',
    sdl: '  published: Boolean!',
    ir: '      { "name": "published", "type": { "base": "Boolean", "nullable": false } }',
    sql: '  published BOOLEAN NOT NULL',
    ts: '  readonly published: boolean;',
    rs: '  pub published: bool,'
  }
];

const OUTPUT_TABS = {
  ir: {
    label: 'L1 IR',
    filename: 'wesley.ir.json',
    lines: [
      { text: '{' },
      { text: '  "version": "1.0.0",' },
      { text: '  "types": [' },
      { text: '    { "name": "User", "kind": "OBJECT", "fields": [' },
      { text: SCHEMA_FIELDS[0].ir, field: 'User.id' },
      { text: SCHEMA_FIELDS[1].ir, field: 'User.email' },
      { text: '    ]},' },
      { text: '    { "name": "Post", "kind": "OBJECT", "fields": [' },
      { text: SCHEMA_FIELDS[2].ir, field: 'Post.id' },
      { text: SCHEMA_FIELDS[3].ir, field: 'Post.user_id' },
      { text: SCHEMA_FIELDS[4].ir, field: 'Post.title' },
      { text: SCHEMA_FIELDS[5].ir, field: 'Post.published' },
      { text: '    ]}' },
      { text: '  ]' },
      { text: '}' }
    ]
  },
  sql: {
    label: 'Postgres SQL',
    filename: 'schema.sql',
    lines: [
      { text: 'CREATE TABLE "User" (' },
      { text: SCHEMA_FIELDS[0].sql, field: 'User.id' },
      { text: SCHEMA_FIELDS[1].sql, field: 'User.email' },
      { text: ');' },
      { text: '' },
      { text: 'CREATE TABLE "Post" (' },
      { text: SCHEMA_FIELDS[2].sql, field: 'Post.id' },
      { text: SCHEMA_FIELDS[3].sql, field: 'Post.user_id' },
      { text: SCHEMA_FIELDS[4].sql, field: 'Post.title' },
      { text: SCHEMA_FIELDS[5].sql, field: 'Post.published' },
      { text: ');' }
    ]
  },
  ts: {
    label: 'TypeScript',
    filename: 'types.ts',
    lines: [
      { text: 'export interface User {' },
      { text: SCHEMA_FIELDS[0].ts, field: 'User.id' },
      { text: SCHEMA_FIELDS[1].ts, field: 'User.email' },
      { text: '}' },
      { text: '' },
      { text: 'export interface Post {' },
      { text: SCHEMA_FIELDS[2].ts, field: 'Post.id' },
      { text: SCHEMA_FIELDS[3].ts, field: 'Post.user_id' },
      { text: SCHEMA_FIELDS[4].ts, field: 'Post.title' },
      { text: SCHEMA_FIELDS[5].ts, field: 'Post.published' },
      { text: '}' }
    ]
  },
  rs: {
    label: 'Rust',
    filename: 'models.rs',
    lines: [
      { text: '#[derive(Debug, Clone)]' },
      { text: 'pub struct User {' },
      { text: SCHEMA_FIELDS[0].rs, field: 'User.id' },
      { text: SCHEMA_FIELDS[1].rs, field: 'User.email' },
      { text: '}' },
      { text: '' },
      { text: '#[derive(Debug, Clone)]' },
      { text: 'pub struct Post {' },
      { text: SCHEMA_FIELDS[2].rs, field: 'Post.id' },
      { text: SCHEMA_FIELDS[3].rs, field: 'Post.user_id' },
      { text: SCHEMA_FIELDS[4].rs, field: 'Post.title' },
      { text: SCHEMA_FIELDS[5].rs, field: 'Post.published' },
      { text: '}' }
    ]
  }
};

const SDL_VIEW_LINES = [
  { text: 'scalar DateTime' },
  { text: '' },
  { text: 'type User @wes_table {' },
  { text: SCHEMA_FIELDS[0].sdl, field: 'User.id' },
  { text: SCHEMA_FIELDS[1].sdl, field: 'User.email' },
  { text: '}' },
  { text: '' },
  { text: 'type Post @wes_table {' },
  { text: SCHEMA_FIELDS[2].sdl, field: 'Post.id' },
  { text: SCHEMA_FIELDS[3].sdl, field: 'Post.user_id' },
  { text: SCHEMA_FIELDS[4].sdl, field: 'Post.title' },
  { text: SCHEMA_FIELDS[5].sdl, field: 'Post.published' },
  { text: '}' }
];

function initInspector() {
  const sdlEl = document.getElementById('inspector-sdl');
  const irEl = document.getElementById('inspector-ir');
  const outEl = document.getElementById('inspector-output');
  const outNameEl = document.getElementById('inspector-output-name');
  const badgeEl = document.getElementById('tracked-field-badge');
  const tabBtns = Array.from(document.querySelectorAll('[data-output-tab]'));
  if (!sdlEl || !irEl || !outEl || !outNameEl || !badgeEl || tabBtns.length === 0) return;

  let activeField = 'Post.published';
  let activeTab = 'sql';

  function renderLines(container, lines) {
    container.replaceChildren();
    for (let i = 0; i < lines.length; i += 1) {
      const item = lines[i];
      const row = document.createElement('div');
      row.className = 'code-line';
      if (item.field) {
        row.dataset.field = item.field;
        row.tabIndex = 0;
        if (item.field === activeField) {
          row.dataset.active = 'true';
        }
        row.addEventListener('click', () => {
          activeField = item.field;
          sync();
        });
        row.addEventListener('keydown', (event) => {
          if (event.key === 'Enter' || event.key === ' ') {
            event.preventDefault();
            activeField = item.field;
            sync();
          }
        });
      }
      row.textContent = item.text || ' ';
      container.appendChild(row);
    }
  }

  function sync() {
    badgeEl.textContent = activeField;
    const spec = OUTPUT_TABS[activeTab];
    outNameEl.textContent = spec.filename;
    for (let i = 0; i < tabBtns.length; i += 1) {
      const btn = tabBtns[i];
      btn.setAttribute('aria-selected', btn.dataset.outputTab === activeTab ? 'true' : 'false');
    }
    renderLines(sdlEl, SDL_VIEW_LINES);
    renderLines(irEl, OUTPUT_TABS.ir.lines);
    renderLines(outEl, spec.lines);
  }

  for (let i = 0; i < tabBtns.length; i += 1) {
    const btn = tabBtns[i];
    btn.addEventListener('click', () => {
      activeTab = btn.dataset.outputTab;
      sync();
    });
  }

  sync();
}

initInspector();
