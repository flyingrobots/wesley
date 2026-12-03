import assert from 'node:assert/strict';
import test from 'node:test';

import { irToPostgresSql } from '../site/playground-sql.js';

test('playground DDL creates both tables before adding a foreign key', () => {
  const id = { name: 'id', type: { base: 'ID', nullable: false }, directives: { wes_pk: {} } };
  const ddl = irToPostgresSql({
    types: [
      {
        name: 'Post',
        kind: 'OBJECT',
        fields: [
          {
            name: 'author',
            type: { base: 'ID', nullable: false },
            directives: { wes_fk: { ref: 'User.id' } }
          }
        ]
      },
      { name: 'User', kind: 'OBJECT', fields: [id] }
    ]
  });

  // PostgreSQL resolves a referenced table when the constraint is declared.
  const declarations = ddl.match(/(?:CREATE TABLE(?: IF NOT EXISTS)?|REFERENCES) "[^"]+"/g);
  assert.deepEqual(declarations, [
    'CREATE TABLE IF NOT EXISTS "Post"',
    'CREATE TABLE IF NOT EXISTS "User"',
    'REFERENCES "User"'
  ]);
});

test('playground DDL maps scalar and nested lists to array columns', () => {
  const ddl = irToPostgresSql({
    types: [
      {
        name: 'Matrix',
        kind: 'OBJECT',
        fields: [
          { name: 'tags', type: { base: 'String', isList: true, nullable: true } },
          {
            name: 'ratings',
            type: {
              base: 'Int',
              isList: true,
              nullable: false,
              listWrappers: [{ nullable: false }, { nullable: false }],
              leafNullable: false
            }
          }
        ]
      }
    ]
  });

  assert.match(ddl, /"tags" TEXT\[\],/);
  assert.match(ddl, /"ratings" INTEGER\[\]\[\] NOT NULL/);
});
