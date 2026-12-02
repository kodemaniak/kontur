import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { playgroundNotices } from './notices.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

export function checkArtifact(directory) {
  const license = readFileSync(resolve(directory, 'LICENSE.txt'), 'utf8');
  assert.ok(license === readFileSync(resolve(root, '../../LICENSE'), 'utf8'), 'LICENSE.txt is incomplete or outdated.');
  const notices = readFileSync(resolve(directory, 'THIRD_PARTY_NOTICES.md'), 'utf8');
  assert.ok(notices === playgroundNotices(), 'THIRD_PARTY_NOTICES.md is incomplete or outdated.');
  for (const file of ['index.html', 'rust.html']) {
    const html = readFileSync(resolve(directory, file), 'utf8');
    for (const link of ['LICENSE.txt', 'THIRD_PARTY_NOTICES.md']) {
      assert.ok(html.includes(`href="./${link}"`), `${file} must link to ${link}.`);
    }
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const directory = resolve(process.argv[2] ?? resolve(root, 'dist'));
  checkArtifact(directory);
  console.log(`Playground licensing contract passed: ${directory}`);
}
