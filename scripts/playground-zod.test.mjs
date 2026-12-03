import assert from 'node:assert/strict';
import test from 'node:test';

import { irToZod } from '../site/playground-zod.js';

test('playground Zod output preserves leaf and wrapper nullability', () => {
  const source = irToZod({
    types: [
      {
        name: 'Matrix',
        kind: 'OBJECT',
        fields: [
          {
            name: 'tags',
            type: { base: 'String', isList: true, nullable: false, listItemNullable: true }
          },
          {
            name: 'ratings',
            type: {
              base: 'Int',
              isList: true,
              nullable: true,
              listWrappers: [{ nullable: true }, { nullable: false }],
              leafNullable: false
            }
          }
        ]
      }
    ]
  });

  assert.match(source, /tags: z\.array\(z\.string\(\)\.nullable\(\)\),/);
  assert.match(source, /ratings: z\.array\(z\.array\(z\.number\(\)\.int\(\)\)\)\.nullable\(\),/);
});
