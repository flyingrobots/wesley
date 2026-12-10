#!/usr/bin/env node
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { dirname, join, resolve } from 'node:path';
import process from 'node:process';
import { fileURLToPath, pathToFileURL } from 'node:url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const ROOT_DIR = resolve(__dirname, '..');
const ZERO_SHA = '0000000000000000000000000000000000000000';

function main() {
  process.chdir(ROOT_DIR);

  if (process.env.CI === 'true' || process.env.SKIP_PREPUSH_SANITY === '1') {
    process.exit(0);
  }

  const args = process.argv.slice(2);
  const dryRun = args.includes('--dry-run') || process.env.WESLEY_PREPUSH_DRY_RUN === '1';
  const filesArgIndex = args.indexOf('--files');
  const explicitFiles = filesArgIndex === -1 ? null : args.slice(filesArgIndex + 1).filter(Boolean);

  const changedFiles =
    explicitFiles && explicitFiles.length > 0 ? explicitFiles : collectChangedFiles(readStdin());

  if (changedFiles.length === 0) {
    console.log('[pre-push] No changed files detected; skipping sanity checks.');
    return;
  }

  const commands = buildCommands(changedFiles);
  if (commands.length === 0) {
    console.log('[pre-push] No matching sanity checks for changed files.');
    return;
  }

  console.log(`[pre-push] Changed files (${changedFiles.length}):`);
  for (const file of changedFiles) {
    console.log(`  - ${file}`);
  }

  console.log('[pre-push] Selected checks:');
  for (const command of commands) {
    console.log(`  - ${command.label}`);
    if (dryRun) {
      console.log(`    $ ${formatCommand(command)}`);
    }
  }

  if (dryRun) return;

  for (const command of commands) {
    runCommand(command);
  }
}

function buildCommands(changedFiles) {
  const commands = [];
  const seen = new Set();
  const addCommand = (key, label, cmd, args) => {
    if (seen.has(key)) return;
    seen.add(key);
    commands.push({ key, label, cmd, args });
  };

  if (needsPreflight(changedFiles)) {
    addCommand('preflight', 'Rust product preflight', 'cargo', ['xtask', 'preflight']);
  }

  if (needsLegacyPreflight(changedFiles)) {
    addCommand('legacy-preflight', 'JavaScript package preflight', 'cargo', [
      'xtask',
      'legacy-preflight'
    ]);
  }

  if (needsRepoBats(changedFiles)) {
    addCommand('repo-bats', 'Repo Bats smoke suite', 'bash', [
      'scripts/smoke/repo-bats-prepush.sh'
    ]);
  }

  return commands;
}

function needsPreflight(changedFiles) {
  return changedFiles.some(
    (file) =>
      file === 'Cargo.lock' ||
      file === 'Cargo.toml' ||
      file === 'package.json' ||
      file.startsWith('.github/') ||
      file.startsWith('.githooks/') ||
      file.startsWith('crates/') ||
      file.startsWith('docs/') ||
      file.startsWith('schemas/') ||
      file.startsWith('scripts/') ||
      file.startsWith('xtask/') ||
      file.endsWith('/package.json')
  );
}

function needsLegacyPreflight(changedFiles) {
  return changedFiles.some(
    (file) =>
      file === 'package.json' ||
      file === 'pnpm-lock.yaml' ||
      file === 'eslint.config.js' ||
      file.startsWith('scripts/')
  );
}

function needsRepoBats(changedFiles) {
  return changedFiles.some(
    (file) =>
      file.startsWith('.github/') ||
      file.startsWith('.githooks/') ||
      file.startsWith('scripts/') ||
      file.startsWith('test/') ||
      // The replay suite reads these pages.
      file.startsWith('docs/') ||
      file === 'README.md'
  );
}

function collectChangedFiles(stdinText) {
  const lines = stdinText
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean);
  const files = new Set();

  for (const line of lines) {
    const [localRef, localSha, _remoteRef, remoteSha] = line.split(/\s+/);
    if (!localRef || !localSha || localSha === ZERO_SHA) continue;
    const diffFiles = diffFilesForUpdate(localRef, localSha, remoteSha);
    for (const file of diffFiles) {
      if (file) files.add(file);
    }
  }

  return [...files].sort();
}

function diffFilesForUpdate(localRef, localSha, remoteSha) {
  if (remoteSha && remoteSha !== ZERO_SHA) {
    return gitLines(['diff', '--name-only', '--diff-filter=ACMRTUXB', remoteSha, localSha]);
  }

  const upstream = gitText(['for-each-ref', '--format=%(upstream:short)', localRef]).trim();
  if (upstream) {
    return gitLines(['diff', '--name-only', '--diff-filter=ACMRTUXB', upstream, localSha]);
  }

  const mainBase = gitText(['merge-base', localSha, 'origin/main'], { allowFailure: true }).trim();
  if (mainBase) {
    return gitLines(['diff', '--name-only', '--diff-filter=ACMRTUXB', mainBase, localSha]);
  }

  const parent = gitText(['rev-parse', `${localSha}^`], { allowFailure: true }).trim();
  if (parent) {
    return gitLines(['diff', '--name-only', '--diff-filter=ACMRTUXB', parent, localSha]);
  }

  return gitLines(['diff-tree', '--no-commit-id', '--name-only', '-r', localSha]);
}

function gitLines(args) {
  return gitText(args)
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean);
}

function gitText(args, options = {}) {
  const result = spawnSync('git', args, {
    cwd: ROOT_DIR,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe']
  });
  if (result.status !== 0) {
    if (options.allowFailure) return '';
    throw new Error(`git ${args.join(' ')} failed: ${result.stderr.trim()}`);
  }
  return result.stdout;
}

function runCommand(command) {
  console.log(`[pre-push] Running ${command.label}`);
  const { status, logPath, error } = captureCommand(command, {
    cwd: ROOT_DIR,
    env: buildGitDiscoveryEnv(process.env),
    logDir: defaultLogDir()
  });
  if (error) {
    console.error(formatSpawnFailure(command, error));
    process.exit(1);
  }
  if (status !== 0) {
    console.error(
      `[pre-push] ${command.label} failed with status ${status}; output kept in ${logPath}`
    );
    process.exit(status ?? 1);
  }
}

// Runs a command, echoes its output, and keeps the full output in a log file so a failure
// on a push cannot be lost to the terminal that ran it.
function captureCommand(command, { cwd, env, logDir }) {
  const resolvedCommand = resolveCommand(command);
  const result = spawnSync(resolvedCommand.cmd, resolvedCommand.args, {
    cwd,
    env,
    stdio: ['ignore', 'pipe', 'pipe'],
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    shell: false
  });
  const stdout = result.stdout ?? '';
  const stderr = result.stderr ?? '';
  process.stdout.write(stdout);
  process.stderr.write(stderr);
  mkdirSync(logDir, { recursive: true });
  const logPath = join(logDir, `${command.key}-${Date.now()}.log`);
  writeFileSync(logPath, `${stdout}${stderr}`);
  return { status: result.status, logPath, error: result.error };
}

function defaultLogDir() {
  const gitDir = spawnSync('git', ['rev-parse', '--absolute-git-dir'], {
    cwd: ROOT_DIR,
    encoding: 'utf8'
  }).stdout.trim();
  return join(gitDir || join(ROOT_DIR, '.git'), 'pre-push-logs');
}

function readStdin() {
  try {
    return readFileSync(0, 'utf8');
  } catch {
    return '';
  }
}

function formatCommand(command) {
  return [command.cmd, ...command.args].map(formatCommandArg).join(' ');
}

function resolveCommand(command, { platform = process.platform, env = process.env } = {}) {
  if (platform === 'win32' && command.cmd === 'pnpm') {
    return {
      cmd: env.ComSpec || 'cmd.exe',
      args: ['/d', '/s', '/c', command.cmd, ...command.args]
    };
  }
  return command;
}

function formatSpawnFailure(command, error) {
  return [
    `[pre-push] Failed to start ${command.label}: ${formatCommand(command)}`,
    `[pre-push] ${error?.message ?? 'unknown spawn error'}`
  ].join('\n');
}

function formatCommandArg(value) {
  const raw = String(value);
  if (raw.length > 0 && /^[A-Za-z0-9_./:=@%+,-]+$/.test(raw)) {
    return raw;
  }
  return `'${raw.replaceAll("'", "'\"'\"'")}'`;
}

function buildGitDiscoveryEnv(env) {
  const childEnv = { ...env };
  for (const variable of [
    'GIT_ALTERNATE_OBJECT_DIRECTORIES',
    'GIT_CONFIG',
    'GIT_CONFIG_PARAMETERS',
    'GIT_CONFIG_COUNT',
    'GIT_OBJECT_DIRECTORY',
    'GIT_DIR',
    'GIT_WORK_TREE',
    'GIT_IMPLICIT_WORK_TREE',
    'GIT_GRAFT_FILE',
    'GIT_INDEX_FILE',
    'GIT_NO_REPLACE_OBJECTS',
    'GIT_REPLACE_REF_BASE',
    'GIT_PREFIX',
    'GIT_SHALLOW_FILE',
    'GIT_COMMON_DIR'
  ]) {
    delete childEnv[variable];
  }
  for (const variable of Object.keys(childEnv)) {
    if (/^GIT_CONFIG_(?:KEY|VALUE)_\d+$/.test(variable)) {
      delete childEnv[variable];
    }
  }
  childEnv.GIT_OPTIONAL_LOCKS = env.GIT_OPTIONAL_LOCKS || '0';
  return childEnv;
}

function isDirectInvocation() {
  const entry = process.argv[1];
  return Boolean(entry) && import.meta.url === pathToFileURL(resolve(entry)).href;
}

if (isDirectInvocation()) {
  main();
}

export {
  buildCommands,
  buildGitDiscoveryEnv,
  captureCommand,
  formatCommand,
  formatSpawnFailure,
  resolveCommand
};
