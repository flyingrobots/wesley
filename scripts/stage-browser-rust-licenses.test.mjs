import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { access, mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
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
    const bunnyId = 'registry+https://github.com/rust-lang/crates.io-index#bunny-num@0.8.0';
    const bunnyDir = join(scratch, 'bunny-num-0.8.0');
    await mkdir(bunnyDir, { recursive: true });
    await writeFile(
      join(bunnyDir, 'Cargo.toml'),
      '[package]\nname = "bunny-num"\nversion = "0.8.0"\n'
    );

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
        },
        {
          id: bunnyId,
          name: 'bunny-num',
          version: '0.8.0',
          license: 'Apache-2.0',
          source: 'registry+https://github.com/rust-lang/crates.io-index',
          manifest_path: join(bunnyDir, 'Cargo.toml')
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
          {
            id: coreId,
            deps: [
              { pkg: irId, dep_kinds: [{ kind: null }] },
              { pkg: bunnyId, dep_kinds: [{ kind: null }] }
            ]
          },
          { id: bunnyId, deps: [] }
        ]
      }
    };

    const metadataPath = join(scratch, 'metadata.json');
    const outputDir = join(scratch, 'rust-dependencies');
    await writeFile(metadataPath, JSON.stringify(metadata));

    execFileSync(process.execPath, [scriptPath, metadataPath, outputDir], { stdio: 'pipe' });

    for (const dir of ['wesley-ir-0.4.0-alpha.2', 'wesley-core-0.4.0-alpha.2', 'bunny-num-0.8.0']) {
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
