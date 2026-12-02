import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { collectNpmNotices } from '../../../tools/thirdPartyNotices.mjs';
import { playgroundNotices } from '../scripts/notices.mjs';

test('notices cover both locked browser trees and Rust with full texts and distinct versions', () => {
  const notices = playgroundNotices();
  for (const app of ['playground', 'preview']) {
    const lock = JSON.parse(readFileSync(new URL(`../../${app}/package-lock.json`, import.meta.url)));
    assert.ok(notices.includes(`mermaid@${lock.packages['node_modules/mermaid'].version}`));
  }
  assert.match(notices, /serde_json@1\.0\.149/);
  assert.match(notices, /unicode-ident@1\.0\.27/);
  assert.match(notices, /Unicode-3\.0/);
  assert.match(notices, /Permission is hereby granted/);
  assert.match(notices, /Apache License/);
  assert.match(notices, /Eclipse Public License/);
  assert.match(notices, /EPL-2\.0/);
  assert.match(notices, /npm pack elkjs@0\.9\.3/);
  assert.match(notices, /Copyright \(c\) 2016 Wilson Page/);
  assert.match(notices, /Copyright \(c\) 2013 Wilson Page/);
  const identities = [...notices.matchAll(/^### (.+?) —/gm)].map((match) => match[1]);
  assert.equal(identities.length, new Set(identities).size);
  for (const file of ['index.html', 'rust.html']) {
    const html = readFileSync(new URL(`../${file}`, import.meta.url), 'utf8');
    assert.match(html, /href="\.\/THIRD_PARTY_NOTICES\.md"/);
    assert.match(html, /href="\.\/LICENSE\.txt"/);
  }
});

test('notice collection fails with the package identity when license material is missing', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'kontur-notices-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const pkg = join(root, 'node_modules', 'missing-license');
  mkdirSync(pkg, { recursive: true });
  writeFileSync(join(root, 'package.json'), JSON.stringify({ name: 'fixture', dependencies: { 'missing-license': '1.0.0' } }));
  writeFileSync(join(pkg, 'package.json'), JSON.stringify({ name: 'missing-license', version: '1.0.0', license: 'MIT' }));
  assert.throws(() => collectNpmNotices(root), /missing-license@1\.0\.0/);
  writeFileSync(join(pkg, 'license-update.mjs'), 'console.log("not a license");');
  assert.throws(() => collectNpmNotices(root), /missing-license@1\.0\.0/);
  const license = readFileSync(new URL('../../../LICENSE', import.meta.url), 'utf8');
  writeFileSync(join(pkg, 'README.md'), `# Package\n\n## License\n\n${license}\n## Usage\nNot a license.\n`);
  const [notice] = collectNpmNotices(root);
  assert.ok(notice.text.includes(license.trim()));
  assert.ok(!notice.text.includes('Not a license.'));
});
