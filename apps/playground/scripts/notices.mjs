import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { collectNpmNotices, collectRustNotices } from '../../../tools/thirdPartyNotices.mjs';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

export function playgroundNotices() {
  const entries = [...collectNpmNotices(root), ...collectNpmNotices(resolve(root, '../preview')),
    ...collectRustNotices(resolve(root, '../..'))];
  const unique = new Map(entries.map((entry) => [`${entry.name}@${entry.version}`, entry]));
  const elkSources = [...unique.values()].filter(({ name }) => name === 'elkjs').map(({ version }) =>
    `ELK ${version} is unmodified and covered here under EPL-2.0. Corresponding source: https://github.com/kieler/elkjs and the versioned npm package (\`npm pack elkjs@${version}\`). Kontur distributes no ELK modifications.`);
  return [
    '# Playground third-party notices', '',
    'Conservative inventory of both locked production npm trees and the locked kontur-cli Rust dependency closure, including build-time dependencies and optional code not necessarily present in the bundles. Kontur\'s MIT license is provided separately as LICENSE.txt. Third-party code retains its own licenses.', '',
    ...elkSources, '',
    ...[...unique.values()].map(({ text }) => text), '',
  ].join('\n');
}
