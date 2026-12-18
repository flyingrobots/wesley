import test from 'node:test';
import assert from 'node:assert/strict';

import {
  buildGitDiscoveryEnv,
  buildCommands,
  formatCommand,
  formatSpawnFailure,
  resolveCommand
} from './pre-push-sanity.mjs';

test('pre-push sanity builds argv commands for selected checks', () => {
  const commands = buildCommands(
    [
      'crates/wesley-bin/src/main.rs',
      'scripts/pre-push-sanity.mjs',
      ['packages', 'wesley-holmes', 'src', 'cli.mjs'].join('/')
    ],
    {}
  );

  assert.deepEqual(commandByKey(commands, 'preflight'), {
    key: 'preflight',
    label: 'Rust product preflight',
    cmd: 'cargo',
    args: ['xtask', 'preflight']
  });
  assert.deepEqual(commandByKey(commands, 'legacy-preflight'), {
    key: 'legacy-preflight',
    label: 'JavaScript package preflight',
    cmd: 'cargo',
    args: ['xtask', 'legacy-preflight']
  });
  assert.deepEqual(commandByKey(commands, 'repo-bats'), {
    key: 'repo-bats',
    label: 'Repo Bats smoke suite',
    cmd: 'cargo',
    args: ['xtask', 'repo-bats']
  });
  assert.equal(commands.length, 3);
});

test('pre-push sanity omits repo-bats when SKIP_BATS_PREPUSH=1', () => {
  const commands = buildCommands(['crates/wesley-bin/src/main.rs', 'scripts/pre-push-sanity.mjs'], {
    SKIP_BATS_PREPUSH: '1'
  });

  assert.equal(commandByKey(commands, 'repo-bats'), undefined);
  assert.ok(commandByKey(commands, 'preflight'));
  assert.ok(commandByKey(commands, 'legacy-preflight'));
  assert.equal(commands.length, 2);
});

test('pre-push sanity formats dry-run commands without making them executable input', () => {
  assert.equal(
    formatCommand({
      cmd: 'pnpm',
      args: ['test']
    }),
    'pnpm test'
  );
  assert.equal(
    formatCommand({
      cmd: 'tool',
      args: ['value with spaces', "quote'value"]
    }),
    "tool 'value with spaces' 'quote'\"'\"'value'"
  );
});

test('pre-push sanity resolves pnpm through cmd on Windows only', () => {
  const command = {
    cmd: 'pnpm',
    args: ['test']
  };

  assert.deepEqual(resolveCommand(command, { platform: 'linux' }), command);
  assert.deepEqual(
    resolveCommand(command, {
      platform: 'win32',
      env: { ComSpec: 'C:\\Windows\\System32\\cmd.exe' }
    }),
    {
      cmd: 'C:\\Windows\\System32\\cmd.exe',
      args: ['/d', '/s', '/c', 'pnpm', 'test']
    }
  );
});

test('pre-push sanity reports command startup errors with actionable context', () => {
  assert.equal(
    formatSpawnFailure(
      {
        label: 'JavaScript package preflight',
        cmd: 'pnpm',
        args: ['test']
      },
      new Error('spawn pnpm ENOENT')
    ),
    [
      '[pre-push] Failed to start JavaScript package preflight: pnpm test',
      '[pre-push] spawn pnpm ENOENT'
    ].join('\n')
  );
});

test('pre-push sanity removes hook-local Git context from child checks', () => {
  const env = buildGitDiscoveryEnv({
    PATH: '/fixture/bin',
    GIT_ALTERNATE_OBJECT_DIRECTORIES: '/caller/objects',
    GIT_CONFIG: '/caller/config',
    GIT_CONFIG_PARAMETERS: "'core.hooksPath'='fixture'",
    GIT_CONFIG_COUNT: '1',
    GIT_CONFIG_KEY_0: 'core.hooksPath',
    GIT_CONFIG_VALUE_0: '/caller/hooks',
    GIT_OBJECT_DIRECTORY: '/caller/objects',
    GIT_DIR: '/caller/.git',
    GIT_WORK_TREE: '/caller',
    GIT_IMPLICIT_WORK_TREE: '0',
    GIT_GRAFT_FILE: '/caller/grafts',
    GIT_INDEX_FILE: '/caller/.git/index',
    GIT_NO_REPLACE_OBJECTS: '1',
    GIT_REPLACE_REF_BASE: 'caller-ref',
    GIT_PREFIX: 'nested/',
    GIT_SHALLOW_FILE: '/caller/shallow',
    GIT_COMMON_DIR: '/caller/.git',
    WESLEY_XTASK_TRIGGER: 'manual'
  });

  assert.deepEqual(env, {
    PATH: '/fixture/bin',
    GIT_OPTIONAL_LOCKS: '0',
    WESLEY_XTASK_TRIGGER: 'pre-push'
  });
});

function commandByKey(commands, key) {
  return commands.find((command) => command.key === key);
}
