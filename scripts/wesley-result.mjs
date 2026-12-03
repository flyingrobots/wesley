// Consume a single-result Wesley run after the process exits. Reject a partial
// stream even when its result record was already readable.
import { validateSuccessRecords } from './wesley-result-schemas.mjs';
import { duplicateKey } from './json-duplicate-key.mjs';
import { spawnSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';

function record(text) {
  const value = JSON.parse(text);
  const duplicate = duplicateKey(text, (key, depth, start) => {
    if (depth !== 1) return;
    if (key !== 'seq' && key !== 't' && !(value.event === 'end' && key === 'status')) return;
    if (!/^\s*(?:0|[1-9][0-9]*)\s*[,}]/.test(text.slice(start))) {
      throw new Error(`invalid Parley-vous integer in ${key}`);
    }
  });
  if (duplicate !== null) throw new Error(`duplicate Parley-vous key: ${duplicate}`);
  return value;
}

export function readResult(processResult, expectedId) {
  if (processResult.error) throw processResult.error;
  if (processResult.status !== 0)
    throw new Error(processResult.stderr || 'Wesley did not exit successfully');
  const text = processResult.stdout;
  if (!text.endsWith('\n')) throw new Error('incomplete Wesley output');
  const lines = text.slice(0, -1).split('\n').map(record);
  const [start, result, end] = lines;
  if (lines.length !== 3) throw Error('expected a single-result Wesley run');
  validateSuccessRecords(start, result, end, expectedId);
  if (
    start.tool !== 'wesley' ||
    end.status !== 0 ||
    start.paths.receipt !== end.receipt ||
    result.run !== start.run ||
    end.run !== start.run ||
    result.seq <= start.seq ||
    end.seq <= result.seq
  ) {
    throw Error('mismatched Wesley run or terminal status');
  }
  if (
    expectedId === 'wesley.schema_hash.result' &&
    !/^[0-9a-f]{64}$/.test(result.value?.schemaHash)
  ) {
    throw new Error('schema hash returned an invalid digest');
  }
  return result.value;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [binary, id, ...args] = process.argv.slice(2);
  try {
    if (!binary || !id)
      throw new Error(
        'usage: node wesley-result.mjs <binary> <result-schema-id> <command> [options]'
      );
    const value = readResult(
      spawnSync(binary, args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 }),
      id
    );
    process.stdout.write(JSON.stringify(value, null, 2) + '\n');
  } catch (error) {
    process.stderr.write(String(error.message) + '\n');
    process.exitCode = 1;
  }
}
