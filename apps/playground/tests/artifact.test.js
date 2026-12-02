import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { checkArtifact } from '../scripts/checkArtifact.mjs';
import { playgroundNotices } from '../scripts/notices.mjs';

test('build and Pages artifacts reject missing, empty or incomplete license material', (t) => {
  const root = mkdtempSync(join(tmpdir(), 'kontur-artifact-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const notices = playgroundNotices();
  const license = readFileSync(new URL('../../../LICENSE', import.meta.url), 'utf8');
  for (const location of ['dist', '_site/playground']) {
    const directory = join(root, location);
    mkdirSync(directory, { recursive: true });
    for (const file of ['index.html', 'rust.html']) {
      writeFileSync(join(directory, file), readFileSync(new URL(`../${file}`, import.meta.url)));
    }
    writeFileSync(join(directory, 'LICENSE.txt'), license);
    writeFileSync(join(directory, 'THIRD_PARTY_NOTICES.md'), notices);
    assert.doesNotThrow(() => checkArtifact(directory));
    for (const [file, contents] of [['LICENSE.txt', license], ['THIRD_PARTY_NOTICES.md', notices]]) {
      rmSync(join(directory, file));
      assert.throws(() => checkArtifact(directory), new RegExp(file));
      for (const damaged of ['', 'MIT', contents.replace('Permission is hereby granted', 'removed')]) {
        writeFileSync(join(directory, file), damaged);
        assert.throws(() => checkArtifact(directory), new RegExp(file));
      }
      writeFileSync(join(directory, file), contents);
    }
    writeFileSync(join(directory, 'THIRD_PARTY_NOTICES.md'), notices.replace(/### serde_json@[^\n]+/, 'removed'));
    assert.throws(() => checkArtifact(directory), /THIRD_PARTY_NOTICES/);
    writeFileSync(join(directory, 'THIRD_PARTY_NOTICES.md'), notices);
    for (const file of ['index.html', 'rust.html']) {
      const path = join(directory, file);
      const html = readFileSync(path, 'utf8');
      writeFileSync(path, html.replace('./THIRD_PARTY_NOTICES.md', './missing.md'));
      assert.throws(() => checkArtifact(directory), new RegExp(file));
      writeFileSync(path, html);
    }
  }
});
