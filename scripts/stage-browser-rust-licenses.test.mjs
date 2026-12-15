import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { access, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import process from 'node:process';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

const scriptPath = fileURLToPath(new URL('./stage-browser-rust-licenses.mjs', import.meta.url));
const wesleyIrManifest = fileURLToPath(new URL('../crates/wesley-ir/Cargo.toml', import.meta.url));
const wesleyCoreManifest = fileURLToPath(
  new URL('../crates/wesley-core/Cargo.toml', import.meta.url)
);

test('license staging includes path-patched wesley-ir and wesley-core while skipping emitter workspace members', async () => {
  const scratch = await mkdtemp(join(tmpdir(), 'wesley-stage-licenses-'));
  try {
    const emitterId = 'path+file:///external/rust/crates/wesley-rust-web#0.0.0';
    const irId = 'path+file:///repo/crates/wesley-ir#0.4.0-alpha.2';
    const coreId = 'path+file:///repo/crates/wesley-core#0.4.0-alpha.2';

    const metadata = {
      workspace_members: [emitterId],
      packages: [
        {
          id: emitterId,
          name: 'wesley-rust-web',
          version: '0.0.0',
          source: null,
          manifest_path: join(scratch, 'Cargo.toml')
        },
        {
          id: irId,
          name: 'wesley-ir',
          version: '0.4.0-alpha.2',
          source: null,
          manifest_path: wesleyIrManifest
        },
        {
          id: coreId,
          name: 'wesley-core',
          version: '0.4.0-alpha.2',
          source: null,
          manifest_path: wesleyCoreManifest
        }
      ],
      resolve: {
        nodes: [
          {
            id: emitterId,
            deps: [
              { pkg: irId, dep_kinds: [{ kind: null }] },
              { pkg: coreId, dep_kinds: [{ kind: null }] }
            ]
          },
          { id: irId, deps: [] },
          { id: coreId, deps: [{ pkg: irId, dep_kinds: [{ kind: null }] }] }
        ]
      }
    };

    const metadataPath = join(scratch, 'metadata.json');
    const outputDir = join(scratch, 'rust-dependencies');
    await writeFile(metadataPath, JSON.stringify(metadata));

    execFileSync(process.execPath, [scriptPath, metadataPath, outputDir], { stdio: 'pipe' });

    for (const dir of ['wesley-ir-0.4.0-alpha.2', 'wesley-core-0.4.0-alpha.2']) {
      const license = await readFile(join(outputDir, dir, 'LICENSE'), 'utf8');
      const notice = await readFile(join(outputDir, dir, 'NOTICE'), 'utf8');
      assert.ok(license.length > 0, `${dir}/LICENSE must be non-empty`);
      assert.ok(notice.length > 0, `${dir}/NOTICE must be non-empty`);
    }
    await assert.rejects(access(join(outputDir, 'wesley-rust-web-0.0.0')), { code: 'ENOENT' });
  } finally {
    await rm(scratch, { recursive: true, force: true });
  }
});
