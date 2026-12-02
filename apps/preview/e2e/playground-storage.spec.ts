import { expect, test } from '@playwright/test';
import { readFile } from 'node:fs/promises';

declare global {
  interface Window { restoreStorage: () => void }
}

const workspaceKey = 'kontur-dsl-sources-v2';
const source = 'workspace { model { app = system "Bücher 📚" } views { landscape "Overview" } }';

test.beforeEach(async ({ page }) => {
  test.skip(process.env.KONTUR_TEST_PLAYGROUND !== '1', 'Requires the built Playground.');
  await page.route('https://fonts.*/**', (route) => route.abort());
});

for (const blocked of ['access', workspaceKey, 'kontur-dsl-playground-v1', 'kontur-dsl-example-v1']) {
  const legacy = blocked.endsWith('-v1');
  test(`Lab initializes without overwriting drafts when storage blocks ${blocked}`, async ({ page }) => {
    const errors: string[] = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.addInitScript(({ blocked, workspaceKey, source, legacy }) => {
      const storage = localStorage;
      const saved = JSON.stringify({ sources: [{ repo: 'local', revision: '', code: source, enabled: true }], active: 0 });
      storage.setItem(workspaceKey, legacy ? 'null' : saved);
      storage.setItem('kontur-dsl-playground-v1', source);
      const descriptor = Object.getOwnPropertyDescriptor(window, 'localStorage')!;
      const getItem = Storage.prototype.getItem;
      if (blocked === 'access') {
        Object.defineProperty(window, 'localStorage', { configurable: true, get() { throw new DOMException('Blocked', 'SecurityError'); } });
      } else {
        Storage.prototype.getItem = function (key) {
          if (key === blocked) throw new DOMException('Blocked', 'SecurityError');
          return getItem.call(this, key);
        };
      }
      window.restoreStorage = () => {
        Object.defineProperty(window, 'localStorage', descriptor);
        Storage.prototype.getItem = getItem;
      };
    }, { blocked, workspaceKey, source, legacy });
    await page.goto('/kontur/playground/index.html');
    await expect(page.locator('#diagramCanvas svg')).toBeVisible();
    await expect(page.locator('#storageWarning')).toBeVisible();
    await page.getByRole('button', { name: 'Editor', exact: true }).click();
    await page.locator('#dslEditor').fill('workspace "broken');
    await expect(page.locator('#parseStatus')).toContainText('error');
    await page.evaluate(() => window.restoreStorage());
    const saved = await page.evaluate((key) => localStorage.getItem(key), workspaceKey);
    expect(saved).toBe(legacy ? 'null' : JSON.stringify({
      sources: [{ repo: 'local', revision: '', code: source, enabled: true }], active: 0,
    }));
    expect(errors).toEqual([]);
  });
}

test('quota failure does not stop diagnostics, preview recovery or source selection', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/kontur/playground/index.html');
  await expect(page.locator('#diagramCanvas svg')).toBeVisible();
  await page.evaluate(() => {
    Storage.prototype.setItem = () => { throw new DOMException('Full', 'QuotaExceededError'); };
  });
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  await page.locator('#dslEditor').fill('workspace "broken');
  await expect(page.locator('#parseStatus')).toContainText('error');
  await page.locator('#dslEditor').fill(source);
  await expect(page.locator('#parseStatus')).toHaveText('Valid model');
  await page.getByRole('button', { name: 'Visualisierung', exact: true }).click();
  await expect(page.locator('#diagramCanvas')).toContainText('Bücher 📚');
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  await page.locator('#sourceSelect').selectOption({ index: 1 });
  await expect(page.locator('#dslEditor')).not.toHaveValue(source);
  expect(errors).toEqual([]);
});

test('real Chromium storage quota leaves edits usable and visibly unsaved', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/kontur/playground/index.html');
  await expect(page.locator('#diagramCanvas svg')).toBeVisible();
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  const full = await page.evaluate(() => {
    try {
      for (let i = 0; i < 100; i++) localStorage.setItem(`quota-fixture-${i}`, 'x'.repeat(100_000));
    } catch (error) { return error instanceof DOMException && error.name === 'QuotaExceededError'; }
    return false;
  });
  expect(full).toBe(true);
  const latest = `${source}\n// ${'x'.repeat(200_000)}`;
  await page.locator('#dslEditor').fill(latest);
  await expect(page.locator('#storageWarning')).toBeVisible();
  await expect(page.locator('#parseStatus')).toHaveText('Valid model');
  await expect(page.locator('#dslEditor')).toHaveValue(latest);
  expect(errors).toEqual([]);
});

test('unsaved warning persists, current DSL exports, and successful saving restores the complete workspace', async ({ page }) => {
  await page.goto('/kontur/playground/index.html');
  await expect(page.locator('#diagramCanvas svg')).toBeVisible();
  await expect(page.locator('#storageWarning')).toBeHidden();
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  await page.locator('#sourceRepo').fill('local/repo');
  await page.locator('#sourceRevision').fill('pinned');
  await page.locator('#sourceFile').fill('draft.kontur');
  const saved = await page.evaluate((key) => localStorage.getItem(key), workspaceKey);
  await page.evaluate(() => {
    const setItem = Storage.prototype.setItem;
    Storage.prototype.setItem = () => { throw new DOMException('Full', 'QuotaExceededError'); };
    window.restoreStorage = () => { Storage.prototype.setItem = setItem; };
  });
  await page.locator('#dslEditor').fill(source);
  const warning = page.locator('#storageWarning');
  await expect(warning).toBeVisible();
  await expect(warning).toHaveAttribute('role', 'status');
  await expect(warning).toContainText('nicht gespeichert');
  await expect(warning).toContainText('Neuladen');
  await expect(warning).toContainText('DSL');
  await expect(page.locator('#parseStatus')).toHaveText('Valid model');
  await page.getByRole('button', { name: 'Visualisierung', exact: true }).click();
  await expect(page.locator('#diagramCanvas')).toContainText('Bücher 📚');
  await expect(warning).toBeVisible();
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  await page.locator('#sourceSelect').selectOption({ index: 1 });
  await expect(warning).toBeVisible();
  await page.locator('#sourceSelect').selectOption({ index: 0 });
  await expect(page.locator('#dslEditor')).toHaveValue(source);
  const downloadEvent = page.waitForEvent('download');
  await page.locator('#downloadDslButton').click();
  const download = await downloadEvent;
  expect(await readFile((await download.path())!, 'utf8')).toBe(source);
  expect(await page.evaluate((key) => localStorage.getItem(key), workspaceKey)).toBe(saved);

  await page.evaluate(() => window.restoreStorage());
  const latest = `${source}\n// saved again`;
  await page.locator('#dslEditor').fill(latest);
  await expect(warning).toBeHidden();
  await page.getByRole('button', { name: 'Visualisierung', exact: true }).click();
  const overview = await page.locator('#viewSelect option').filter({ hasText: 'Overview' }).getAttribute('value');
  await page.locator('#viewSelect').selectOption(overview!);
  const snapshot = await page.evaluate((key) => JSON.parse(localStorage.getItem(key)!), workspaceKey);
  expect(snapshot.sources[0]).toMatchObject({ repo: 'local/repo', revision: 'pinned', file: 'draft.kontur', code: latest, enabled: true });
  await page.reload();
  await expect(page.locator('#diagramCanvas svg')).toBeVisible();
  await expect(warning).toBeHidden();
  expect(await page.evaluate((key) => JSON.parse(localStorage.getItem(key)!), workspaceKey)).toEqual(snapshot);
  await page.getByRole('button', { name: 'Editor', exact: true }).click();
  await expect(page.locator('#dslEditor')).toHaveValue(latest);
  await expect(page.locator('#sourceRepo')).toHaveValue('local/repo');
  await expect(page.locator('#sourceRevision')).toHaveValue('pinned');
  await expect(page.locator('#sourceFile')).toHaveValue('draft.kontur');
});
