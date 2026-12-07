#!/usr/bin/env node
import { writeFileSync, readdirSync } from 'node:fs';
import { join, basename, extname } from 'node:path';
import { spawnSync } from 'node:child_process';
import { readResult } from './wesley-result.mjs';

const FIXTURE_DIR = process.env.WESLEY_IR_FIXTURE_DIR || 'test/fixtures/ir-parity';
const CARGO = process.env.CARGO || 'cargo';
const WESLEY_CLI_ARGS = ['run', '--quiet', '-p', 'wesley-bin', '--'];
const WESLEY_CLI_BIN = process.env.WESLEY_CLI_BIN || null;

function runWesley(args) {
  const command = WESLEY_CLI_BIN || CARGO;
  const commandArgs = WESLEY_CLI_BIN ? args : [...WESLEY_CLI_ARGS, ...args];
  const result = spawnSync(command, commandArgs, {
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe']
  });

  return readResult(result, `wesley.schema_${args[1]}.result`);
}

async function generate() {
  const files = readdirSync(FIXTURE_DIR)
    .filter((f) => extname(f) === '.graphql')
    .sort((a, b) => a.localeCompare(b));
  let hasError = false;

  for (const file of files) {
    const sdlPath = join(FIXTURE_DIR, file);
    const base = basename(file, '.graphql');

    console.log(`Processing ${file}...`);

    try {
      const irJson = runWesley(['schema', 'lower', '--schema', sdlPath, '--json']);
      const { schemaHash: hash } = runWesley(['schema', 'hash', '--schema', sdlPath]);

      writeFileSync(join(FIXTURE_DIR, `${base}.l1.json`), JSON.stringify(irJson, null, 2) + '\n');
      writeFileSync(join(FIXTURE_DIR, `${base}.l1.hash`), `${hash}\n`);

      console.log(`  Hash: ${hash}`);
    } catch (error) {
      hasError = true;
      console.error(`  Error processing ${file}: ${error.message}`);
    }
  }

  if (hasError) {
    process.exitCode = 1;
  }
}

generate().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
