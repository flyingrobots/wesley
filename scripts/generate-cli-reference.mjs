#!/usr/bin/env node
// Writes docs/cli.md from the CLI's own help output, or with --check reports
// whether the committed page still matches the binary.
//
//   node scripts/generate-cli-reference.mjs --wesley <binary> [--check]
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { spawnSync } from 'node:child_process';

import { parseHelp } from './wesley-help.mjs';

const args = process.argv.slice(2);
const flag = args.indexOf('--wesley');
if (flag === -1 || !args[flag + 1]) {
  console.error('usage: generate-cli-reference.mjs --wesley <binary> [--check]');
  process.exit(2);
}
const wesley = resolve(args[flag + 1]);
const check = args.includes('--check');
const PAGE = 'docs/cli.md';

function run(argv) {
  const result = spawnSync(wesley, ['--human', ...argv], { encoding: 'utf8', timeout: 10_000 });
  if (result.error) {
    console.error(`\`wesley ${argv.join(' ')}\` did not finish: ${result.error.message}`);
    process.exit(2);
  }
  // Help that also writes to stderr shows users something this page would omit.
  if (result.status === 0 && result.stderr !== '') {
    console.error(`\`wesley ${argv.join(' ')}\` wrote to stderr:\n${result.stderr}`);
    process.exit(2);
  }
  if (result.status !== 0) {
    console.error(`\`wesley ${argv.join(' ')}\` exited ${result.status}\n${result.stderr}`);
    process.exit(2);
  }
  return result.stdout.replace(/\n+$/, '');
}

const version = run(['--version']);
const rootHelp = run(['--help']);

// The help pages are discovered from the root help, not listed here, so a new
// command family cannot be left out of the reference. Commands that share a
// first word share a help page; one of them is enough to print it.
function helpPages(help) {
  const pages = new Map();
  for (const command of parseHelp(help).commands) {
    const argv = command.split(' ');
    if (argv[0] !== 'version' && !pages.has(argv[0])) pages.set(argv[0], argv);
  }
  if (pages.size === 0) {
    console.error('`wesley --help` listed no commands');
    process.exit(2);
  }
  return pages;
}
const pages = helpPages(rootHelp);
const parts = [
  '# CLI reference',
  '',
  `Wesley ${version} writes a sequence of JSON Lines records by default. Use \`--human\` to read command output in a terminal. The listings below show the human help for this version. See the [CLI output guide](../crates/wesley-cli/README.md) for machine-readable results and diagnostics.`,
  '',
  '## wesley',
  '',
  'Use the root help to find a command and the options shared by all commands.',
  '',
  '```text',
  rootHelp,
  '```',
  '',
  '_Listing 1. Available commands and global options._'
];
let listing = 1;
for (const [title, argv] of pages) {
  const command = `wesley --human ${argv.join(' ')} --help`;
  listing += 1;
  parts.push(
    '',
    `## ${title}`,
    '',
    `Run \`${command}\` to display this help in your terminal.`,
    '',
    '```text',
    run([...argv, '--help']),
    '```',
    '',
    `_Listing ${listing}. Usage and options for \`${title}\`._`
  );
}
parts.push(
  '',
  '## Exit status',
  '',
  'Commands exit 0 on success. A nonzero status signals failure or a command-specific outcome. For example, `wesley schema diff --exit-code` exits 1 when it detects a breaking change.',
  '',
  'To refresh this page from a local build, run `node scripts/generate-cli-reference.mjs --wesley "$(cargo xtask built-cli)"` at the repository root.',
  ''
);
const generated = parts.join('\n');

if (!check) {
  writeFileSync(PAGE, generated);
  console.log(`wrote ${PAGE} from wesley ${version}`);
} else if (readFileSync(PAGE, 'utf8') === generated) {
  console.log(`${PAGE} matches wesley ${version}`);
} else {
  console.error(
    `${PAGE} does not match \`wesley --help\`. Regenerate it:\n  node scripts/generate-cli-reference.mjs --wesley ${args[flag + 1]}`
  );
  process.exit(1);
}
