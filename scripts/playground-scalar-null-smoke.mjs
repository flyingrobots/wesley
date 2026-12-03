import assert from 'node:assert/strict';
import test from 'node:test';

import { queryRow } from './playground-database-results.test.mjs';

test('a scalar SQL NULL is labeled separately from literal NULL in one row', async () => {
  const [missing, literal] = await queryRow(
    "SELECT NULL::text AS missing_value, 'NULL'::text AS literal_value"
  );
  assert.deepEqual(missing, { textContent: 'SQL NULL', className: 'db-null' });
  assert.deepEqual(literal, { textContent: 'NULL', className: undefined });
});

test('empty text, zero, and false retain their scalar table display', async () => {
  const cells = await queryRow(
    "SELECT ''::text AS empty_value, 0 AS zero_value, false AS false_value"
  );
  assert.deepEqual(
    cells.map(({ textContent }) => textContent),
    ['', '0', 'false']
  );
});
