import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import process from 'node:process';
import test from 'node:test';

test('workspace Clippy rejects implicit String clones', () => {
  const scratch = mkdtempSync(join(tmpdir(), 'wesley-clippy-implicit-clone-'));
  try {
    const archive = spawnSync('git', ['archive', 'HEAD'], { maxBuffer: 32 * 1024 * 1024 });
    assert.equal(archive.status, 0, archive.stderr?.toString());
    const extraction = spawnSync('tar', ['-x', '-C', scratch], { input: archive.stdout });
    assert.equal(extraction.status, 0, extraction.stderr?.toString());

    const examples = join(scratch, 'crates', 'wesley-core', 'examples');
    mkdirSync(examples, { recursive: true });
    writeFileSync(
      join(examples, 'implicit_clone_probe.rs'),
      '//! A compilation probe for the workspace Clippy policy.\n' +
        'fn main() {\n' +
        '    let original = String::from("Wesley");\n' +
        '    let _copy = original.to_string();\n' +
        '}\n'
    );

    const cargo = spawnSync(
      'cargo',
      [
        'clippy',
        '--locked',
        '--offline',
        '--target-dir',
        join(scratch, 'target'),
        '-p',
        'wesley-core',
        '--example',
        'implicit_clone_probe',
        '--message-format=json'
      ],
      {
        cwd: scratch,
        encoding: 'utf8',
        env: { ...process.env, CARGO_BUILD_BUILD_DIR: join(scratch, 'build') },
        maxBuffer: 8 * 1024 * 1024
      }
    );
    assert.ifError(cargo.error);
    const messages = cargo.stdout
      .trim()
      .split('\n')
      .filter(Boolean)
      .map((line) => JSON.parse(line));
    const rejected = messages.some(
      ({ message }) =>
        message?.level === 'error' &&
        message.code?.code === 'clippy::implicit_clone' &&
        message.spans.some(
          ({ is_primary, file_name }) =>
            is_primary && basename(file_name) === 'implicit_clone_probe.rs'
        )
    );
    assert.ok(rejected, `Clippy should reject the probe with implicit_clone.\n${cargo.stderr}`);
    assert.equal(cargo.status, 101);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});
