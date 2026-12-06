import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { readFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { compileWithWasm } from '../src/wasm.js';

const root = new URL('../../../', import.meta.url);
const example = await readFile(new URL('examples/orders-payments/workspace.dsl', root), 'utf8');
const wasm = await readFile(new URL('../dist/kontur_cli.wasm', import.meta.url));
const { instance } = await WebAssembly.instantiate(wasm);
const entryPath = resolve(new URL('examples/orders-payments/workspace.dsl', root).pathname);
const entryUri = pathToFileURL(entryPath).toString();
const allowedRoot = pathToFileURL(resolve(entryPath, '..')).toString();
const texts = [example, 'workspace "broken', example.replace('Order Hub', 'Bücher 📚')];
const requests = texts.map((text, index) => JSON.stringify({
  schemaVersion: 2, revision: index + 1, entryUri,
  documents: [{ documentUri: entryUri, text }], allowedRoots: [allowedRoot],
}));
const native = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service'], {
  cwd: root, input: requests.join('\n') + '\n', encoding: 'utf8',
}).trim().split('\n').map((line) => normalizeLocations(JSON.parse(line).result));

function normalizeLocations(value) {
  if (Array.isArray(value)) return value.map(normalizeLocations);
  if (value && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([key, child]) => [
      key,
      key === 'file' && child === entryPath ? 'workspace.dsl' : normalizeLocations(child),
    ]));
  }
  return value;
}

assert.deepEqual(native.map(({ status }) => status), ['ok', 'error', 'ok']);
for (const [index, text] of texts.entries()) {
  assert.deepEqual(JSON.parse(compileWithWasm(instance.exports, text)), native[index]);
}
console.log('WASM and native preview agree on the shared example, Unicode and syntax diagnostics.');
