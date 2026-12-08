import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import type { PreviewResult } from '../src/contract';
import { claimEvidenceTargetId, definitionReferenceTargetId, definitionTargetId, relationshipEvidenceTargetId } from '../src/contract';
import { parsePreviewResponse } from '../src/serviceContract';

const repoRoot = resolve(import.meta.dirname, '../../..');

function exampleResult(): Extract<PreviewResult, { status: 'ok' }> {
  const dsl = resolve(repoRoot, 'examples/orders-payments/workspace.dsl');
  const output = execFileSync('cargo', [
    'run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'view', dsl, '--view', 'orders-payments',
  ], { cwd: repoRoot, encoding: 'utf8' });
  const result = JSON.parse(output) as PreviewResult;
  if (result.status !== 'ok') throw new Error('Expected the example view to compile');
  return result;
}

function expandedExampleResult(
  selection: { viewKey: string; parameters: Record<string, string> } | null = null,
  revision = 1,
): Extract<PreviewResult, { schemaVersion: 5; status: 'ok' }> {
  const entry = resolve(repoRoot, 'examples/migration/company.kontur');
  const fixtureRoot = resolve(repoRoot, 'examples/migration');
  const entryUri = pathToFileURL(entry).toString();
  const request = {
    schemaVersion: 3, revision, entryUri, documents: [],
    allowedRoots: [pathToFileURL(fixtureRoot).toString()], selection,
  };
  const output = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service'], {
    cwd: repoRoot, encoding: 'utf8', input: `${JSON.stringify(request)}\n`,
  });
  const result = parsePreviewResponse(output, { revision, entryUri }).result;
  if (result.schemaVersion !== 5 || result.status !== 'ok') throw new Error('Expected expanded example views');
  return result;
}

function expandedExampleResponse(
  selection: { viewKey: string; parameters: Record<string, string> } | null,
  revision: number,
): PreviewResult {
  const entry = resolve(repoRoot, 'examples/migration/company.kontur');
  const entryUri = pathToFileURL(entry).toString();
  const request = {
    schemaVersion: 3, revision, entryUri, documents: [],
    allowedRoots: [pathToFileURL(resolve(repoRoot, 'examples/migration')).toString()], selection,
  };
  const output = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service'], {
    cwd: repoRoot, encoding: 'utf8', input: `${JSON.stringify(request)}\n`,
  });
  return parsePreviewResponse(output, { revision, entryUri }).result;
}

async function openPresenter(page: Page): Promise<void> {
  await page.goto('/presenter.html');
  await page.waitForFunction(() => typeof (window as any).createKonturPreview === 'function');
}

async function apply(page: Page, revision: number, result: PreviewResult): Promise<void> {
  await page.evaluate(async ({ revision, result }) => {
    const preview = (window as any).preview;
    if (!preview) (window as any).preview = (window as any).createKonturPreview();
    await (window as any).preview.applyResult(revision, result);
  }, { revision, result });
}

test('shows diagnostics without inventing a diagram for an initial invalid result', async ({ page }) => {
  await openPresenter(page);
  await apply(page, 1, {
    schemaVersion: 1,
    status: 'error',
    diagnostics: [{ code: 'syntax', severity: 'error', message: 'Invalid DSL', location: null }],
  });

  await expect(page.locator('#diagnostics')).toContainText('Invalid DSL');
  await expect(page.locator('#diagram svg')).toHaveCount(0);
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'false');
});

test('renders Rust-projected views and emits selections using Rust-returned parameter choices', async ({ page }) => {
  await openPresenter(page);
  const result = expandedExampleResult();
  await page.evaluate(() => {
    (window as any).onKonturViewSelection = (selection: unknown) => (window as any).viewSelections.push(selection);
    (window as any).viewSelections = [];
  });
  await apply(page, 1, result);

  await expect(page.locator('#view-select option')).toHaveCount(8);
  await expect(page.locator('#diagram svg')).toBeVisible();
  await expect(page.locator('#diagram')).toContainText('SOFTWARESYSTEM');
  await page.locator('#view-select').selectOption('Technical dependencies');
  await expect.poll(() => page.evaluate(() => (window as any).viewSelections.length)).toBe(1);
  const selected = await page.evaluate(() => (window as any).viewSelections[0]);
  expect(selected).toEqual({ viewKey: 'Technical dependencies', parameters: {} });
  await apply(page, 2, expandedExampleResult(selected, 2));
  await expect(page.locator('#stage-select')).toBeVisible();
  await page.locator('#stage-select').selectOption('stage');
  await expect.poll(() => page.evaluate(() => (window as any).viewSelections.length)).toBe(2);
  expect(await page.evaluate(() => (window as any).viewSelections[1])).toEqual({
    viewKey: 'Technical dependencies', parameters: { stage: 'stage' },
  });
  await expect(page.locator('#details')).toContainText('Correlated claims');
});

test('keeps a removed selection stale without fallback and offers explicit current choices', async ({ page }) => {
  await openPresenter(page);
  const valid = expandedExampleResult();
  await apply(page, 1, valid);
  const previousSvg = await page.locator('#diagram svg').evaluate((svg) => svg.outerHTML);
  const obsolete = expandedExampleResponse({ viewKey: 'Removed view', parameters: {} }, 2);
  expect(obsolete.schemaVersion).toBe(5);
  if (obsolete.schemaVersion !== 5) throw new Error('Expected expanded selection error');
  expect(obsolete.status).toBe('error');
  await apply(page, 2, obsolete);

  await expect(page.locator('#diagnostics')).toContainText('Removed view');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  expect(await page.locator('#diagram svg').evaluate((svg) => svg.outerHTML)).toBe(previousSvg);
  await expect(page.locator('#view-select option')).toHaveCount(valid.views.length);
  await expect(page.locator('#view-select')).toHaveValue('');
});

test('exposes correlation assertion, member, claim evidence, and definition targets as distinct navigation actions', async ({ page }) => {
  await openPresenter(page);
  const result = expandedExampleResult();
  const navigations: { id: string; revision: number }[] = [];
  await page.evaluate(() => {
    (window as any).navigations = [];
    (window as any).onKonturNavigate = (id: string, revision: number) => (window as any).navigations.push({ id, revision });
  });
  await apply(page, 1, result);
  const correlation = result.claims.correlations[0];
  const evidenceTarget = claimEvidenceTargetId(correlation.id, 'description', 0, 0);
  await page.getByRole('button', { name: `Open member ${correlation.members[0]}` }).click();
  await page.getByRole('button', { name: 'Open consumer assertion' }).click();
  await page.getByRole('button', { name: /Open description evidence/ }).first().click();
  expect(await page.evaluate(() => (window as any).navigations)).toEqual([
    { id: correlation.members[0], revision: 1 },
    { id: correlation.id, revision: 1 },
    { id: evidenceTarget, revision: 1 },
  ]);
  await page.evaluate(() => (window as any).preview.markPending(2, { viewKey: 'Production deployment', parameters: {} }));
  expect(await page.locator('#details').evaluate((element) => (element as HTMLElement).inert)).toBe(true);

  const deployment = expandedExampleResult({
    viewKey: 'Production deployment',
    parameters: { environment: 'bookshop.kontur#production', stage: 'prod' },
  }, 3);
  const instance = deployment.projection.elements.find((element) => element.definitionId);
  expect(instance?.definitionSource).not.toBeNull();
  await apply(page, 3, deployment);
  await page.evaluate((id) => {
    const node = [...document.querySelectorAll<HTMLElement>('[data-element-id]')].find((item) => item.dataset.elementId === id);
    node?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  }, instance!.id);
  await page.getByRole('button', { name: 'Open element definition' }).click();
  await page.getByRole('button', { name: 'Open definition reference' }).click();
  expect(await page.evaluate(() => (window as any).navigations.slice(-2))).toEqual([{
    id: definitionTargetId(instance!.id), revision: 3,
  }, {
    id: definitionReferenceTargetId(instance!.id), revision: 3,
  }]);
});

test('shows derived relationships and exposes each contributing endpoint evidence location', async ({ page }) => {
  await openPresenter(page);
  const result = expandedExampleResult({ viewKey: 'Technical dependencies', parameters: { stage: 'stage' } });
  const relationshipIndex = result.projection.relationships.findIndex((relationship) => relationship.derived && relationship.evidence.length > 0);
  expect(relationshipIndex).toBeGreaterThanOrEqual(0);
  const relationship = result.projection.relationships[relationshipIndex];
  await page.evaluate(() => {
    (window as any).navigations = [];
    (window as any).onKonturNavigate = (id: string, revision: number) => (window as any).navigations.push({ id, revision });
  });
  await apply(page, 1, result);
  await page.evaluate((id) => {
    const node = [...document.querySelectorAll<HTMLElement>('[data-element-id]')].find((item) => item.dataset.elementId === id);
    node?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  }, relationship.sourceId);
  await expect(page.locator('#details')).toContainText('Endpoint relationships');
  await expect(page.locator('#details')).toContainText('Derived');
  const evidence = relationship.evidence[0];
  await page.getByRole('button', { name: new RegExp(`Open relationship evidence .*:${evidence.line}:${evidence.column}`) }).first().click();
  expect(await page.evaluate(() => (window as any).navigations.at(-1))).toEqual({
    id: relationshipEvidenceTargetId(relationshipIndex, 0), revision: 1,
  });
});

test('keeps hostile architecture labels and claim values inert', async ({ page }) => {
  await openPresenter(page);
  const result = structuredClone(expandedExampleResult());
  const hostile = '<img src=x onerror="window.compromised=true">';
  result.projection.elements[0].name = hostile;
  result.claims.correlations[0].description.variants[0].value = hostile;
  await apply(page, 1, result);
  await expect(page.locator('#details')).toContainText(hostile);
  await expect(page.locator('#diagram img, #details img')).toHaveCount(0);
  expect(await page.evaluate(() => (window as any).compromised)).toBeUndefined();
});

test('keeps claim evidence controls inside a narrow preview pane', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 900 });
  await openPresenter(page);
  await apply(page, 1, expandedExampleResult());
  const dimensions = await page.locator('#details').evaluate((element) => ({
    clientWidth: element.clientWidth,
    scrollWidth: element.scrollWidth,
  }));
  expect(dimensions.scrollWidth).toBeLessThanOrEqual(dimensions.clientWidth);
});

test('preserves same-selection framing, fits changed selections, and restores before a pending selection', async ({ page }) => {
  await openPresenter(page);
  const initial = expandedExampleResult();
  await page.evaluate((result) => {
    let renders = 0;
    const render = async () => {
      const size = ++renders >= 3 ? 400 : 200;
      return { svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${size} ${size / 2}"><text>Architecture</text></svg>` };
    };
    (window as any).preview = (window as any).createKonturPreview(render);
    return (window as any).preview.applyResult(1, result);
  }, initial);
  await page.locator('#zoom-in').click();
  const box = () => page.locator('#diagram svg').getAttribute('viewBox');
  const zoomed = await box();
  await page.evaluate((result) => (window as any).preview.applyResult(2, result), initial);
  expect(await box()).toBe(zoomed);

  const changedSelection = structuredClone(initial);
  changedSelection.selection = { viewKey: 'Ownership', parameters: { environment: null, stage: null } };
  changedSelection.projection.key = 'Ownership';
  changedSelection.projection.kind = 'ownership';
  await page.evaluate((result) => (window as any).preview.applyResult(3, result), changedSelection);
  expect(await box()).toBe('0 0 400 200');

  const state = await page.evaluate(() => (window as any).preview.getState());
  await page.evaluate((saved) => {
    const recreated = (window as any).createKonturPreview();
    (window as any).preview = recreated;
    return recreated.restore(saved).then(() => recreated.markPending(4, { viewKey: 'Technical dependencies', parameters: { stage: 'stage' } }));
  }, state);
  await expect(page.locator('#view-select')).toHaveValue('Technical dependencies');
  await expect(page.locator('#view-title')).toContainText('Ownership');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  expect(await box()).toBe(state.viewport && `${state.viewport.x} ${state.viewport.y} ${state.viewport.width} ${state.viewport.height}`);
});

test('a late render for a previous view cannot commit after a newer view selection', async ({ page }) => {
  await openPresenter(page);
  const first = expandedExampleResult();
  const second = structuredClone(first);
  second.selection = { viewKey: 'Ownership', parameters: { environment: null, stage: null } };
  second.projection.key = 'Ownership';
  second.projection.kind = 'ownership';
  second.projection.elements[0].name = 'Current ownership view';
  await page.evaluate(async ({ first, second }) => {
    let releaseFirst!: () => void;
    let firstStarted!: () => void;
    const started = new Promise<void>((resolveStarted) => { firstStarted = resolveStarted; });
    const gate = new Promise<void>((resolveGate) => { releaseFirst = resolveGate; });
    (window as any).releaseFirstView = releaseFirst;
    let calls = 0;
    const render = async (_id: string, definition: string) => {
      if (++calls === 1) {
        firstStarted(); await gate;
        return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><text>Old landscape</text></svg>' };
      }
      return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 200"><text>Current ownership</text></svg>' };
    };
    const preview = (window as any).createKonturPreview(render);
    (window as any).preview = preview;
    const oldRender = preview.applyResult(1, first);
    await started;
    await preview.markPending(2, { viewKey: 'Ownership', parameters: {} });
    await preview.applyResult(2, second);
    (window as any).oldRender = oldRender;
  }, { first, second });
  await expect(page.locator('#diagram')).toContainText('Current ownership');
  await page.evaluate(async () => {
    (window as any).releaseFirstView();
    await (window as any).oldRender;
  });
  await expect(page.locator('#diagram')).toContainText('Current ownership');
  await expect(page.locator('#diagram')).not.toContainText('Old landscape');
  await expect(page.locator('#view-title')).toContainText('Ownership');
});

test('shows alias-only external badges accessibly without extra workspace boxes', async ({ page }) => {
  await openPresenter(page);
  const legacy = exampleResult();
  const composed = {
    schemaVersion: 4 as const,
    status: 'ok' as const,
    mainWorkspaceId: 'company',
    workspaces: [{ id: 'company', name: 'Company' }, { id: 'bookshop', name: 'Bookshop' }],
    imports: [
      { workspaceId: 'bookshop', alias: 'bs' },
      { workspaceId: 'bookshop', alias: 'catalog' },
    ],
    view: {
      ...legacy.view,
      elements: legacy.view.elements.map((element, index) => ({
        ...element,
        workspaceId: index === 1 ? 'bookshop' : 'company',
      })),
      boundaries: legacy.view.boundaries.map((boundary, index) => ({
        ...boundary, workspaceId: index === 0 ? 'bookshop' : 'company',
      })),
      relationships: legacy.view.relationships.map((relationship) => ({ ...relationship, workspaceId: 'company' })),
    },
  } as Extract<PreviewResult, { status: 'ok' }>;
  await apply(page, 1, composed);

  await expect(page.locator('#diagram svg g.cluster')).toHaveCount(legacy.view.boundaries.length);
  await expect(page.getByRole('button', { name: /imported as bs, catalog/ })).toHaveCount(2);
  await expect(page.locator('#diagram')).toContainText('bs');
  await expect(page.locator('#diagram')).toContainText('catalog');
  await expect(page.locator('#diagram')).not.toContainText('Workspace: Bookshop');
  const badge = page.locator('#diagram svg foreignObject span').filter({ hasText: /^bs$/ }).first();
  await expect(badge).toBeVisible();
  await expect.poll(() => badge.evaluate((element) => getComputedStyle(element).backgroundColor)).toBe('rgb(232, 238, 248)');
});

test('marks pending updates, retains last valid output on core and transport errors, and recovers', async ({ page }) => {
  await openPresenter(page);
  await apply(page, 1, exampleResult());
  const diagram = page.locator('#diagram svg');
  await expect(diagram).toBeVisible();
  const lastValid = await diagram.evaluate((svg) => svg.outerHTML);

  await page.evaluate(() => (window as any).preview.markPending(2));
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  expect(await diagram.evaluate((svg) => svg.outerHTML)).toBe(lastValid);

  await apply(page, 2, {
    schemaVersion: 1,
    status: 'error',
    diagnostics: [{ code: 'semantic', severity: 'error', message: 'Invalid view', location: null }],
  });
  await expect(page.locator('#diagnostics')).toContainText('Invalid view');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  expect(await diagram.evaluate((svg) => svg.outerHTML)).toBe(lastValid);

  await page.evaluate(() => (window as any).preview.showHostError(2, 'Preview service unavailable'));
  await expect(page.locator('#diagnostics')).toContainText('Preview service unavailable');
  expect(await diagram.evaluate((svg) => svg.outerHTML)).toBe(lastValid);

  const recovered = structuredClone(exampleResult());
  recovered.view.relationships[0].label = 'Recovered relationship';
  await apply(page, 3, recovered);
  await expect(page.locator('#diagram')).toContainText('Recovered relationship');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'false');
});

test('retains the last SVG after Mermaid failure and invalidates a delayed obsolete render', async ({ page }) => {
  await openPresenter(page);
  const initial = exampleResult();
  await page.evaluate((result) => {
    const render = async (_id: string, definition: string) => {
      if (definition.includes('FAIL_RENDER')) throw new Error('Synthetic Mermaid render failure');
      return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><text>Current diagram</text></svg>' };
    };
    (window as any).preview = (window as any).createKonturPreview(render);
    return (window as any).preview.applyResult(1, result);
  }, initial);
  const diagram = page.locator('#diagram svg');
  await expect(diagram).toBeVisible();
  await page.locator('#zoom-in').click();
  const lastValid = await diagram.evaluate((svg) => svg.outerHTML);

  const failedRender = structuredClone(initial);
  failedRender.view.relationships[0].label = 'FAIL_RENDER';
  await apply(page, 2, failedRender);
  await expect(page.locator('#diagnostics')).toContainText('Synthetic Mermaid render failure');
  await expect(page.locator('#status')).toHaveAttribute('data-stale', 'true');
  expect(await diagram.evaluate((svg) => svg.outerHTML)).toBe(lastValid);

  const older = structuredClone(initial);
  older.view.relationships[0].label = 'Older response';
  const newest = structuredClone(initial);
  newest.view.relationships[0].label = 'Newest response';
  await page.evaluate(async ({ older, newest }) => {
    let releaseOlder!: () => void;
    let started!: () => void;
    const olderStarted = new Promise<void>((resolveStarted) => { started = resolveStarted; });
    const olderGate = new Promise<void>((resolveOlder) => { releaseOlder = resolveOlder; });
    (window as any).releaseOlder = releaseOlder;
    const render = async (_id: string, definition: string) => {
      if (definition.includes('Older response')) {
        started();
        await olderGate;
        return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><text>Older response</text></svg>' };
      }
      return { svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100"><text>Newest response</text></svg>' };
    };
    const preview = (window as any).createKonturPreview(render);
    (window as any).preview = preview;
    const oldRender = preview.applyResult(4, older);
    await olderStarted;
    await preview.applyResult(5, newest);
    (window as any).oldRender = oldRender;
  }, { older, newest });
  await expect(page.locator('#diagram')).toContainText('Newest response');
  await page.evaluate(async () => {
    (window as any).releaseOlder();
    await (window as any).oldRender;
  });
  await expect(page.locator('#diagram')).toContainText('Newest response');
  await expect(page.locator('#diagram')).not.toContainText('Older response');
});

test('preserves zoom and pan across equal geometry and preserves relative framing when geometry changes', async ({ page }) => {
  await openPresenter(page);
  const base = exampleResult();
  const equalGeometry = structuredClone(base);
  const changedGeometry = structuredClone(base);
  changedGeometry.view.relationships[0].label = 'Larger graph';

  await page.evaluate((result) => {
    const render = async (_id: string, definition: string) => {
      const size = definition.includes('Larger graph') ? '0 0 400 200' : '0 0 200 100';
      return {
        svg: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${size}"><text>Architecture</text></svg>`,
      };
    };
    (window as any).preview = (window as any).createKonturPreview(render);
    return (window as any).preview.applyResult(1, result);
  }, base);

  await page.locator('#fit').click();
  await page.locator('#zoom-in').click();
  const bounds = await page.locator('#diagram').boundingBox();
  if (!bounds) throw new Error('Expected the diagram canvas to be laid out');
  await page.mouse.move(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
  await page.mouse.down();
  await page.mouse.move(bounds.x + bounds.width / 2 + 35, bounds.y + bounds.height / 2 + 20);
  await page.mouse.up();

  const readBox = () => page.locator('#diagram svg').evaluate((svg) =>
    (svg.getAttribute('viewBox') ?? '').split(/\s+/).map(Number));
  const beforeEqual = await readBox();
  await apply(page, 2, equalGeometry);
  const afterEqual = await readBox();
  expect(afterEqual).toEqual(beforeEqual);

  await apply(page, 3, changedGeometry);
  const afterChanged = await readBox();
  expect(afterChanged[2]).toBeCloseTo(beforeEqual[2] * 2, 5);
  expect(afterChanged[3]).toBeCloseTo(beforeEqual[3] * 2, 5);
  expect((afterChanged[0] + afterChanged[2] / 2) / 400)
    .toBeCloseTo((beforeEqual[0] + beforeEqual[2] / 2) / 200, 5);
  expect((afterChanged[1] + afterChanged[3] / 2) / 200)
    .toBeCloseTo((beforeEqual[1] + beforeEqual[3] / 2) / 100, 5);
});

test('dispose removes the mounted presenter and makes later results inert', async ({ page }) => {
  await openPresenter(page);
  await page.evaluate(() => {
    (window as any).preview = (window as any).createKonturPreview();
    (window as any).preview.dispose();
  });

  await expect(page.locator('#diagram')).toHaveCount(0);
});
