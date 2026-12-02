import { writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { collectNpmNotices } from '../../../tools/thirdPartyNotices.mjs';

const appRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const entries = collectNpmNotices(appRoot).map(({ text }) => text);

const notice = [
  '# Preview third-party notices',
  '',
  'Generated from the locked production dependency tree by `scripts/writeNotices.mjs`. This list includes the browser bundle and its production dependencies; development-only tools are excluded. Each package’s license and notice text is reproduced below.',
  '',
  'The bundle includes unmodified `elkjs@0.9.3` under EPL-2.0. Its corresponding source is available in the [upstream repository](https://github.com/kieler/elkjs) and the versioned npm package (`npm pack elkjs@0.9.3`). Kontur distributes no ELK modifications.',
  '',
  ...entries,
  '',
].join('\n');

if (!notice.includes('mermaid@12.2.0') || !notice.includes('elkjs@0.9.3') || !notice.includes('Eclipse Public License')) {
  throw new Error('Generated preview notices are missing Mermaid or ELK license information.');
}

writeFileSync(join(appRoot, 'THIRD_PARTY_NOTICES.md'), notice);
writeFileSync(join(appRoot, 'dist', 'THIRD_PARTY_NOTICES.md'), notice);
