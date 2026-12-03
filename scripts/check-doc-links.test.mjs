import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const checker = fileURLToPath(new URL('./check-doc-links.mjs', import.meta.url));

function check(t, links, extraFiles = {}) {
  const cwd = mkdtempSync(join(tmpdir(), 'wesley-doc-links-'));
  t.after(() => rmSync(cwd, { recursive: true }));
  mkdirSync(join(cwd, 'guide'));
  writeFileSync(
    join(cwd, 'guide', 'README.md'),
    [
      '# My `API`',
      '# My API',
      '# My API-1',
      'Café',
      '====',
      '<a name="old-api"></a>',
      '<span id="explicit"></span>',
      '',
      '```md',
      '# Fenced heading',
      '[fake](missing-in-sample.md)',
      '```'
    ].join('\n')
  );
  writeFileSync(join(cwd, 'README.md'), links);
  writeFileSync(join(cwd, 'code.rs'), '');
  for (const [path, text] of Object.entries(extraFiles)) writeFileSync(join(cwd, path), text);
  return spawnSync(process.execPath, [checker], { cwd, encoding: 'utf8' });
}

test('checks rendered headings, duplicate collisions, references, explicit anchors and paths', (t) => {
  const result = check(
    t,
    [
      '# Home',
      '[same](#home)',
      '[section](guide/README.md#my-api)',
      '[duplicate][second]',
      '[collision](guide/README.md#my-api-1-1)',
      '[unicode](guide/#caf%C3%A9)',
      '[named](guide/README.md#old-api)',
      '[explicit](guide/README.md#explicit)',
      '[top](#top)',
      '[file](code.rs#L1)',
      '[directory](guide)',
      '[external](https://example.invalid/absent#anchor)',
      '',
      '[second]: guide/README.md#my-api-1'
    ].join('\n')
  );
  assert.equal(result.status, 0, result.stderr);
});

test('reports the complete missing destinations, including links to headings shown only in fences', (t) => {
  const result = check(
    t,
    '[missing](guide/README.md#fenced-heading)\n[bad](#missing)\n[path](missing.md)'
  );
  assert.equal(result.status, 1);
  for (const target of ['guide/README.md#fenced-heading', '#missing', 'missing.md']) {
    assert.ok(result.stderr.includes(target), result.stderr);
  }
});

test('YAML metadata does not create headings, while a leading rule can precede a Setext heading', (t) => {
  const metadata = check(
    t,
    '---\nstatus: Accepted\n---\n\n# Guide\n\n[bad](#status-accepted)\n[good](#guide)'
  );
  assert.equal(metadata.status, 1, metadata.stdout);
  assert.match(metadata.stderr, /README\.md: #status-accepted/);
  assert.doesNotMatch(metadata.stderr, /README\.md: #guide/);
  const thematic = check(t, '---\n\nAPI: Reference\n---\n\n[good](#api-reference)');
  assert.equal(thematic.status, 0, thematic.stderr);
});

test('YAML metadata uses the same line endings as Markdown headings', (t) => {
  const result = check(
    t,
    [
      '---',
      'status: Accepted',
      '---',
      '',
      '# Guide',
      '',
      '[bad](#status-accepted)',
      '[good](#guide)'
    ].join('\r')
  );
  assert.equal(result.status, 1, result.stdout);
  assert.match(result.stderr, /README\.md: #status-accepted/);
  assert.doesNotMatch(result.stderr, /README\.md: #guide/);
});

test('resolves repository-root links to headings from a nested document', (t) => {
  const result = check(t, '[nested](guide/source.md)', {
    'guide/source.md': '[section](/guide/README.md#my-api)'
  });
  assert.equal(result.status, 0, result.stderr);
});

test('reports a missing fragment on a repository-root link', (t) => {
  const result = check(t, '[section](/guide/README.md#removed)');
  assert.equal(result.status, 1);
  assert.match(result.stderr, /README\.md: \/guide\/README\.md#removed/);
});
