import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import process from 'node:process';

const [metadataPath, output] = process.argv.slice(2);
assert.ok(metadataPath && output, 'Expected Cargo metadata and an output directory.');
const metadata = JSON.parse(readFileSync(metadataPath, 'utf8'));
const packages = new Map(metadata.packages.map((entry) => [entry.id, entry]));
const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
const emitter = metadata.packages.find((entry) => entry.name === 'wesley-rust-web');
assert.ok(emitter, 'Cargo metadata must contain the browser emitter.');

const runtime = new Set([emitter.id]);
for (const id of runtime) {
  for (const dependency of nodes.get(id).deps) {
    if (dependency.dep_kinds.some(({ kind }) => kind === null)) {
      runtime.add(dependency.pkg);
    }
  }
}

const workspaceMembers = new Set(metadata.workspace_members ?? []);
const apache = new URL('../LICENSE', import.meta.url);
const wesleyNotice = new URL('../NOTICE', import.meta.url);
for (const id of runtime) {
  const dependency = packages.get(id);
  if (workspaceMembers.has(id)) continue;

  const identity = `${dependency.name}-${dependency.version}`;
  const directory = dirname(dependency.manifest_path);
  const destination = join(output, identity);
  mkdirSync(destination, { recursive: true });

  const texts = readdirSync(directory, { withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => entry.name)
    .filter((name) => /^(?:licen[cs]e|notice|copying|unlicense)(?:[._-]|$)/i.test(name));
  for (const name of texts) {
    copyFileSync(join(directory, name), join(destination, name));
  }
  if (texts.some((name) => !/^notice/i.test(name))) continue;

  // These releases (and local path patches to this repository) omit license texts from the crate directory.
  if (dependency.name === 'wesley-core' || dependency.name === 'wesley-ir') {
    copyFileSync(apache, join(destination, 'LICENSE'));
    copyFileSync(wesleyNotice, join(destination, 'NOTICE'));
  } else if (dependency.name === 'bunny-num' && dependency.license === 'Apache-2.0') {
    copyFileSync(apache, join(destination, 'LICENSE'));
    writeFileSync(
      join(destination, 'NOTICE'),
      'bunny-num\nCopyright (c) Bunny contributors\n' +
        'Source: https://github.com/flyingrobots/bunny\n'
    );
  } else if (identity === 'yaml-rust2-0.13.2') {
    copyFileSync(apache, join(destination, 'LICENSE-APACHE'));
    writeFileSync(
      join(destination, 'NOTICE'),
      'yaml-rust2\nCopyright (c) 2015 Chen Yuheng\nCopyright (c) 2023 Ethiraric\n' +
        'Source: https://github.com/Ethiraric/yaml-rust2/tree/9e837cf162ea7869608b27eaf82ecbb656baebe8\n'
    );
  } else {
    throw new Error(`No license text found in the Cargo package for ${identity}`);
  }
}
