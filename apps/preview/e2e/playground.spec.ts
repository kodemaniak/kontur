import { expect, test } from '@playwright/test';

test('Playground renders and recompiles with WASM under the Pages path', async ({ page }) => {
  test.skip(process.env.KONTUR_TEST_PLAYGROUND !== '1', 'Requires the built Playground.');
  await page.route('https://fonts.*/**', (route) => route.abort());
  await page.goto('/kontur/playground/index.html');
  await page.getByRole('link', { name: 'Rust-Vorschau' }).click();
  const diagram = page.locator('#diagram');
  await expect(diagram.locator('svg')).toBeVisible();
  await expect(diagram).toContainText('Order Hub');

  const editor = page.getByRole('textbox', { name: /Orders/ });
  const source = await editor.inputValue();
  page.on('pageerror', error => console.log('Browser error:', error.message));
  page.on('console', message => console.log('Browser console:', message.text()));
  await editor.fill('workspace "broken');
  await expect(page.locator('#diagnostics')).toContainText('syntax');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  await editor.fill(source.replace('Order Hub', 'Bücher 📚'));
  await expect(page.locator('#diagnostics')).toBeEmpty();
  await expect.poll(async () => ({
    updated: (await diagram.textContent())?.includes('Bücher 📚'),
    diagnostics: await page.locator('#diagnostics').textContent(),
    status: await page.locator('#status').textContent(),
  }), { timeout: 30000 }).toMatchObject({ updated: true, diagnostics: '', status: '8 elements · 9 relationships' });
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'false');
});
