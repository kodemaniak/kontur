import { readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { collectRustNotices } from '../../../tools/thirdPartyNotices.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const repoRoot = resolve(root, '../..');
const previewNotices = readFileSync(resolve(root, '../preview/dist/THIRD_PARTY_NOTICES.md'), 'utf8').trimEnd();
const packages = collectRustNotices(repoRoot);
const rustNotices = packages.map(({ text }) => text);

if (!packages.some((pkg) => pkg.name === 'serde_json' && pkg.version === '1.0.149')) {
  throw new Error('Locked Rust dependency closure omitted serde_json@1.0.149.');
}
if (!rustNotices.join('\n').includes('Unicode-3.0')) {
  throw new Error('Rust dependency license texts omitted Unicode-3.0.');
}

const contents = [
  previewNotices,
  '',
  '## Rust CLI dependency licenses',
  '',
  'Generated from the locked `kontur-cli` dependency closure with `cargo metadata --locked`. Kontur\'s own MIT license is included separately as `LICENSE.txt`.',
  '',
  ...rustNotices,
  '',
].join('\n');
writeFileSync(resolve(root, 'media/THIRD_PARTY_NOTICES.md'), contents);
