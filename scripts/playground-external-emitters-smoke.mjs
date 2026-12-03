import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import process from 'node:process';
import test from 'node:test';
import { pathToFileURL } from 'node:url';

import { bindWesleyCompiler } from '../site/playground.js';

const pages = pathToFileURL(resolve(process.argv[2] ?? 'site') + '/');
const wasmBytes = await readFile(new URL('wesley_wasm.wasm', pages));
const { instance } = await WebAssembly.instantiate(wasmBytes, {});
const compile = bindWesleyCompiler(instance.exports);
const lowered = compile('type Product { sku: String! }');
assert.equal(lowered.ok, true, lowered.error);

test('the Pages Rust module generates a model from the browser compiler IR', async () => {
  const bindings = await import(new URL('emitters/wesley_rust_web.mjs', pages));
  const module = await readFile(new URL('emitters/wesley_rust_web_bg.wasm', pages));
  await bindings.default({ module_or_path: module });
  const model = bindings.emitRust(lowered.irJson);
  assert.match(model, /pub struct Product\s*\{/);
  assert.match(model, /pub sku: String,/);
});

test('the Pages TypeScript module generates a model from the browser compiler IR', async () => {
  const bindings = await import(new URL('emitters/typescript.mjs', pages));
  const model = bindings.emitModels(JSON.parse(lowered.irJson));
  assert.match(model, /export (interface|type) Product/);
  assert.match(model, /sku: string;/);
});

test('the Pages emitter artifact includes upstream licensing and attribution', async () => {
  const noticeFiles = [
    'rust/LICENSE',
    'rust/NOTICE',
    'rust-dependencies/wasm-bindgen-0.2.130/LICENSE-APACHE',
    'rust-dependencies/wesley-ir-0.4.0-alpha.2/NOTICE',
    'rust-dependencies/yaml-rust2-0.13.2/NOTICE',
    'typescript/LICENSE',
    'typescript/NOTICE',
    'npm/typescript/LICENSE.txt',
    'npm/typescript/ThirdPartyNoticeText.txt',
    'npm/ajv/LICENSE',
    'npm/ajv-formats/LICENSE',
    'npm/fast-deep-equal/LICENSE',
    'npm/fast-uri/LICENSE',
    'npm/json-schema-traverse/LICENSE'
  ];
  const licenses = new URL('emitters/licenses/', pages);
  const texts = await Promise.all(noticeFiles.map((file) => readFile(new URL(file, licenses))));
  for (const [index, text] of texts.entries()) {
    assert.ok(text.length > 0, `${noticeFiles[index]} is empty`);
  }
});
