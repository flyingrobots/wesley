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
