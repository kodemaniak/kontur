import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { chromium, type Browser, type Frame } from 'playwright-core';
import * as vscode from 'vscode';

export async function run(): Promise<void> {
  const extension = vscode.extensions.getExtension('kontur.kontur-vscode-preview');
  assert.ok(extension, 'expected the packaged Kontur extension to be installed');
  await extension.activate();
  const commands = await vscode.commands.getCommands(true);
  assert.ok(commands.includes('kontur.openPreview'), 'expected Kontur: Open Preview to be registered');
  const directory = mkdtempSync(join(tmpdir(), 'kontur-session-test-'));
  const firstPath = join(directory, 'first.dsl');
  const secondPath = join(directory, 'second.dsl');
  const unrelatedPath = join(directory, 'notes.txt');
  const workspace = vscode.workspace.workspaceFolders?.[0];
  assert.ok(workspace, 'expected the test workspace to be open');
  assert.equal(vscode.workspace.isTrusted, true, 'the VSIX smoke requires its workspace to be trusted');
  const initialText = readFileSync(join(workspace.uri.fsPath, 'examples/orders-payments/workspace.dsl'), 'utf8');
  writeFileSync(firstPath, initialText);
  writeFileSync(secondPath, initialText);
  writeFileSync(unrelatedPath, 'unrelated');

  const webviewTabs = () => vscode.window.tabGroups.all.flatMap(({ tabs }) => tabs)
    .filter(({ input }) => input instanceof vscode.TabInputWebview);
  const waitForWebview = async () => {
    for (let attempt = 0; attempt < 100; attempt++) {
      const tabs = webviewTabs();
      if (tabs.length > 0) return tabs;
      await new Promise((resolve) => setTimeout(resolve, 20));
    }
    return webviewTabs();
  };
  let browser: Browser | undefined;
  let cdp: WebviewHandle | undefined;
  try {
    const first = await vscode.workspace.openTextDocument(vscode.Uri.file(firstPath));
    const firstEditor = await vscode.window.showTextDocument(first, vscode.ViewColumn.One);
    await vscode.commands.executeCommand('kontur.openPreview');
    assert.equal((await waitForWebview()).length, 1, 'expected exactly one preview panel');
    assert.ok(
      webviewTabs()[0].group.viewColumn > (firstEditor.viewColumn ?? 0),
      'expected the preview beside the bound DSL editor',
    );

    await vscode.commands.executeCommand('kontur.openPreview');
    assert.equal(webviewTabs().length, 1, 'reopening the bound document must reuse its preview');
    const unrelated = await vscode.workspace.openTextDocument(vscode.Uri.file(unrelatedPath));
    await vscode.window.showTextDocument(unrelated, vscode.ViewColumn.One);
    assert.equal(webviewTabs().length, 1, 'editor focus alone must not retarget or close the preview');
    await vscode.commands.executeCommand('kontur.openPreview');
    assert.equal(webviewTabs().length, 1, 'unsupported input must not create another preview');

    const second = await vscode.workspace.openTextDocument(vscode.Uri.file(secondPath));
    const secondEditor = await vscode.window.showTextDocument(second, vscode.ViewColumn.One);
    await vscode.commands.executeCommand('kontur.openPreview');
    await waitUntil(() => webviewTabs().length === 1, 'the replacement preview panel to be created');
    assert.equal(webviewTabs().length, 1, 'selecting another DSL document must replace the preview');
    assert.ok(webviewTabs()[0].group.viewColumn > (secondEditor.viewColumn ?? 0));

    let editor = secondEditor;
    await vscode.commands.executeCommand('workbench.action.focusRightGroup');
    await waitUntil(() => webviewTabs()[0]?.isActive === true, 'the preview webview tab to become active');
    const originalLabel = 'Requests authorization with customer and currency context';
    const changedLabel = 'Unsaved authorization relationship';
    assert.ok(initialText.includes(originalLabel), 'expected the example relationship fixture');
    const changedText = initialText.replace(originalLabel, changedLabel)
      .replace('"Operations Analyst"', '"Operations 😀 Analyst"');

    const debugPort = process.env.KONTUR_VSCODE_DEBUG_PORT;
    assert.ok(debugPort, 'expected the VS Code smoke harness to provide its local debug port');
    browser = await chromium.connectOverCDP(`http://127.0.0.1:${debugPort}`);
    cdp = await connectToWebview(browser, second.uri.toString());
    await waitForBrowser(cdp, 'document.querySelector("#build-stamp")?.textContent ?? ""',
      (value) => /built .* · [0-9a-f]{7,}/.test(String(value)), 'the preview should display its build time and commit');
    await waitForBrowser(cdp, 'document.querySelector("#diagram svg")?.dataset.elementCount ?? null',
      (value) => value !== null, 'the bundled Rust service should render the example diagram');

    const personStart = initialText.indexOf('operations_analyst = person');
    const personEnd = initialText.indexOf('\n', personStart);
    const editorSelectionBeforeClick = editor.selection;
    await cdp.evaluate('document.querySelector("#diagram [data-element-id=operations_analyst]")?.dispatchEvent(new MouseEvent("click", { bubbles: true }))');
    assert.deepEqual(editor.selection, editorSelectionBeforeClick, 'a single diagram click must not jump the editor');
    await cdp.evaluate(`document.querySelector("#diagram [data-element-id=operations_analyst]")?.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
    await waitUntil(
      () => vscode.window.activeTextEditor?.selection.start.isEqual(second.positionAt(personStart)) === true,
      'double-clicking a diagram item to select its DSL declaration',
    );
    editor = vscode.window.activeTextEditor!;
    assert.equal(editor.document.uri.toString(), second.uri.toString(), 'navigation must stay in the preview-bound document');
    assert.ok(editor.selection.end.isEqual(second.positionAt(personEnd)), 'navigation should select the declaration range');

    await cdp.evaluate('document.querySelector("#zoom-in").click()');
    const beforeEdit = await readViewBox(cdp);
    await replaceDocument(editor, changedText);
    assert.equal(second.isDirty, true, 'preview updates must not require saving the document');
    assert.equal(readFileSync(secondPath, 'utf8'), initialText, 'the extension must not save or rewrite source');
    await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
      (value) => String(value).includes(changedLabel), 'the unsaved relationship edit should reach the preview');
    await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
      (value) => value === 'false', 'the unsaved preview result should become current');
    const personUpdatedStart = changedText.indexOf('operations_analyst = person');
    const personUpdatedEnd = changedText.indexOf('\n', personUpdatedStart);
    const editorAfterEdit = await vscode.window.showTextDocument(second, vscode.ViewColumn.One);
    const apiCursor = second.positionAt(changedText.indexOf('order_api = container') + 8);
    editorAfterEdit.selection = new vscode.Selection(apiCursor, apiCursor);
    editor = editorAfterEdit;
    await waitForBrowser(cdp, 'document.querySelector("#diagram [data-element-id=order_api]")?.classList.contains("kontur-source-highlight") ?? false',
      (value) => value === true, 'the source cursor to highlight its visible container');
    editor.selection = new vscode.Selection(new vscode.Position(0, 0), new vscode.Position(0, 0));
    await waitForBrowser(cdp, 'document.querySelector("#diagram [data-element-id=order_api]")?.classList.contains("kontur-source-highlight") ?? false',
      (value) => value === false, 'a cursor outside visible declarations to clear the highlight');
    const systemCursor = second.positionAt(changedText.indexOf('order_hub = softwareSystem') + 3);
    editor.selection = new vscode.Selection(systemCursor, systemCursor);
    await waitForBrowser(cdp, 'document.querySelector("#diagram [data-element-id=order_hub]")?.classList.contains("kontur-source-highlight") ?? false',
      (value) => value === true, 'the source cursor to highlight its software-system boundary');
    const boundaryStroke = await cdp.evaluate(`(() => {
      const shape = document.querySelector('#diagram [data-element-id="order_hub"] rect');
      const style = getComputedStyle(shape);
      return { stroke: style.stroke, width: style.strokeWidth, dash: style.strokeDasharray };
    })()`) as { stroke: string; width: string; dash: string };
    assert.deepEqual(boundaryStroke, { stroke: 'rgb(162, 59, 0)', width: '3px', dash: '6px, 3px' },
      'software-system source highlighting must visibly style the system boundary');
    await cdp.evaluate(`document.querySelector("#diagram [data-element-id=operations_analyst]")?.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
    await waitUntil(
      () => vscode.window.activeTextEditor?.selection.start.isEqual(second.positionAt(personUpdatedStart)) === true,
      'Unicode-aware source navigation after an unsaved edit',
    );
    editor = vscode.window.activeTextEditor!;
    assert.ok(editor.selection.end.isEqual(second.positionAt(personUpdatedEnd)), 'Unicode characters must not shift the selected end position');
    assert.equal(readFileSync(secondPath, 'utf8'), initialText, 'source navigation must not save the unsaved DSL');
    const afterEdit = await readViewBox(cdp);
    assert.ok(afterEdit.width < beforeEdit.width * 1.5, 'the edit should retain a zoomed viewport rather than Fit');
    await cdp.evaluate('document.querySelector("#fit").click()');
    const fitBox = await readViewBox(cdp);
    assert.ok(afterEdit.width < fitBox.width, 'the panned/zoomed view should remain zoomed after the edit');
    await cdp.evaluate('document.querySelector("#zoom-in").click()');

    // Pending/invalid results intentionally clear source highlighting. Capture
    // the valid diagram after the editor selection has been cleared.
    editor.selection = new vscode.Selection(new vscode.Position(0, 0), new vscode.Position(0, 0));
    await waitForBrowser(cdp, 'document.querySelectorAll("#diagram .kontur-source-highlight, #diagram .kontur-selected").length',
      (value) => value === 0, 'transient diagram selection to clear before the stale-preview check');
    const lastValidSvg = await cdp.evaluate('document.querySelector("#diagram svg").outerHTML') as string;
    await replaceDocument(editor, 'workspace {');
    await waitForBrowser(cdp, 'document.querySelector("#diagnostics")?.textContent ?? ""',
      (value) => String(value).includes('syntax'), 'invalid DSL should display Rust diagnostics');
    assert.equal(await cdp.evaluate('document.querySelector("#status")?.dataset.stale'), 'true');
    assert.equal(await cdp.evaluate('document.querySelector("#diagram svg")?.outerHTML'), lastValidSvg,
      'invalid DSL must retain the last valid SVG');

    const selectionBeforeStaleNavigation = editor.selection;
    await cdp.evaluate(`document.querySelector("#diagram [data-element-id=operations_analyst]")?.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))`);
    await delay(100);
    assert.deepEqual(vscode.window.activeTextEditor?.selection, selectionBeforeStaleNavigation,
      'stale source mappings must not move the editor');

    await replaceDocument(editor, changedText);
    const recoveryCursor = second.positionAt(changedText.indexOf('order_api = container') + 8);
    editor.selection = new vscode.Selection(recoveryCursor, recoveryCursor);
    await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
      (value) => value === 'false', 'a valid edit should recover the preview');
    await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
      (value) => String(value).includes(changedLabel), 'the recovered diagram should show the latest relationship');
    await waitForBrowser(cdp, 'document.querySelector("#diagram [data-element-id=order_api]")?.classList.contains("kontur-source-highlight") ?? false',
      (value) => value === true, 'the current source cursor to be reevaluated after recovery');

    const hostileLabel = '<img src=x onerror=window.__konturPwned=1>';
    await replaceDocument(editor, changedText.replace(changedLabel, hostileLabel));
    await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
      (value) => String(value).includes('<img src=x'), 'the hostile label should render as text');
    assert.equal(await cdp.evaluate('document.querySelector("#diagram img, #diagram [onerror]") !== null'), false,
      'hostile DSL labels must not create active HTML');
    assert.equal(await cdp.evaluate('window.__konturPwned ?? null'), null);

    const viewportBeforeReload = await readViewBox(cdp);
    await vscode.window.showTextDocument(second, vscode.ViewColumn.Two);
    await waitUntil(() => cdp!.frame.isDetached(), 'VS Code to dispose the hidden webview document');
    await vscode.window.showTextDocument(second, vscode.ViewColumn.One);
    await vscode.commands.executeCommand('kontur.openPreview');
    await waitUntil(() => webviewTabs()[0]?.isActive === true, 'the preview panel to be revealed again');
    cdp = await connectToWebview(browser, second.uri.toString());
    await waitForBrowser(cdp, 'document.querySelector("#diagram svg")?.getAttribute("viewBox") ?? null',
      (value) => value !== null, 'the recreated webview should restore its last valid diagram');
    assert.deepEqual(await readViewBox(cdp), viewportBeforeReload,
      'the recreated webview should restore the last-valid viewport');
    await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
      (value) => String(value).includes('<img src=x'), 'the recreated view should retain the latest valid source');
    assert.equal(readFileSync(secondPath, 'utf8'), initialText, 'the extension must never save the source');

    const otherDsl = await vscode.workspace.openTextDocument(vscode.Uri.file(firstPath));
    const otherEditor = await vscode.window.showTextDocument(otherDsl, vscode.ViewColumn.One);
    await otherEditor.edit((edit) => edit.insert(otherDsl.positionAt(0), '// unrelated edit\n'));
    assert.equal(webviewTabs().length, 1, 'unrelated document edits must not open another preview');

    const servicePid = await waitForServiceProcess();
    await vscode.window.tabGroups.close(webviewTabs());
    await waitUntil(() => !processExists(servicePid), 'the preview child should stop when its panel closes');

    await exerciseExternalWorkspacePreview(workspace.uri.fsPath, directory, webviewTabs, waitForWebview);
    await exerciseMigrationPreview(workspace.uri.fsPath, webviewTabs, waitForWebview, browser);
  } finally {
    await browser?.close();
    if (webviewTabs().length > 0) await vscode.window.tabGroups.close(webviewTabs());
    rmSync(directory, { recursive: true, force: true });
  }
}

async function exerciseMigrationPreview(
  repoRoot: string,
  webviewTabs: () => vscode.Tab[],
  waitForWebview: () => Promise<vscode.Tab[]>,
  browser: Browser | undefined,
): Promise<void> {
  assert.ok(browser, 'the VSIX smoke should have an attached browser');
  const entryPath = join(repoRoot, 'examples/migration/company.kontur');
  const document = await vscode.workspace.openTextDocument(vscode.Uri.file(entryPath));
  const editor = await vscode.window.showTextDocument(document, vscode.ViewColumn.One);
  await vscode.commands.executeCommand('kontur.openPreview');
  assert.equal((await waitForWebview()).length, 1, 'the migration fixture should open in the packaged preview');
  await vscode.commands.executeCommand('workbench.action.focusRightGroup');
  const cdp = await connectToWebview(browser, document.uri.toString());
  const viewKeys = [
    'Company landscape', 'Bookshop containers', 'Order components', 'Bookshop APIs',
    'Ownership', 'Production deployment', 'Platform capabilities', 'Technical dependencies',
  ];
  await waitForBrowser(cdp, 'document.querySelectorAll("#view-select option").length',
    (value) => value === 8, 'all eight migration views to be present in the packaged extension');

  for (const viewKey of viewKeys) {
    await cdp.evaluate(`(() => {
      const select = document.querySelector('#view-select');
      select.value = ${JSON.stringify(viewKey)};
      select.dispatchEvent(new Event('change', { bubbles: true }));
    })()`);
    await waitForBrowser(cdp, 'document.querySelector("#view-title")?.textContent ?? ""',
      (value) => String(value).startsWith(viewKey), `the packaged ${viewKey} projection`);
    await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
      (value) => value === 'false', `${viewKey} to finish rendering as current`);
  }

  await cdp.evaluate(`(() => {
    const select = document.querySelector('#view-select');
    select.value = 'Production deployment';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await waitForBrowser(cdp, 'document.querySelector("#view-title")?.textContent ?? ""',
    (value) => String(value).startsWith('Production deployment'), 'the packaged deployment view');

  for (const [selector, label] of [['#environment-select', 'deployment environment'], ['#stage-select', 'application stage']]) {
    const option = await cdp.evaluate(`(() => {
      const select = document.querySelector(${JSON.stringify(selector)});
      if (select.hidden) return null;
      const desired = ${JSON.stringify(label === 'deployment environment' ? 'Development' : 'dev')};
      return [...select.options].find(option => option.textContent?.includes(desired))?.value ?? null;
    })()`);
    if (option !== null) {
      await cdp.evaluate(`(() => {
        const select = document.querySelector(${JSON.stringify(selector)});
        select.value = ${JSON.stringify(option)};
        select.dispatchEvent(new Event('change', { bubbles: true }));
      })()`);
      if (label === 'application stage') {
        await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
          (value) => String(value).includes('Developer laptop'), `the selected ${label} projection`);
      }
    }
  }

  await cdp.evaluate(`(() => {
    const select = document.querySelector('#view-select');
    select.value = 'Company landscape';
    select.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
  await waitForBrowser(cdp, 'document.querySelector("#view-title")?.textContent ?? ""',
    (value) => String(value).startsWith('Company landscape'), 'the packaged correlation landscape');

  await cdp.evaluate(`(() => {
    const item = [...document.querySelectorAll('#diagram [data-element-id]')]
      .find(node => node.dataset.elementId?.endsWith('#bookshop_identity'));
    item?.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  })()`);
  await waitForBrowser(cdp, 'document.querySelector("#details")?.textContent ?? ""',
    (value) => String(value).includes('Correlated claims'), 'the consumer correlation claim details');
  const claimText = await cdp.evaluate('document.querySelector("#details")?.textContent ?? ""');
  assert.match(String(claimText), /conflict/i, 'conflicting claim variants should be visible without a winner');
  assert.match(String(claimText), /Open .* evidence/, 'claim evidence should have accessible navigation actions');

  const assertionStart = document.getText().indexOf('bookshop_identity = sameSystem');
  await cdp.evaluate(`(() => [...document.querySelectorAll('#details button')]
    .find(button => button.textContent === 'Open consumer assertion')?.click())()`);
  await waitUntil(() => vscode.window.activeTextEditor?.document.uri.toString() === document.uri.toString()
    && vscode.window.activeTextEditor.selection.start.line === document.positionAt(assertionStart).line,
    'the packaged correlation assertion to navigate to its source');
  assert.equal(vscode.window.activeTextEditor?.document.uri.toString(), document.uri.toString());
  assert.equal(webviewTabs().length, 1);

  // Source navigation updates transient highlighting asynchronously. Clear it
  // before comparing the retained diagram, rather than snapshotting that state.
  const sourceEditor = vscode.window.activeTextEditor!;
  sourceEditor.selection = new vscode.Selection(new vscode.Position(0, 0), new vscode.Position(0, 0));
  await waitForBrowser(cdp, 'document.querySelectorAll("#diagram .kontur-source-highlight, #diagram .kontur-selected").length',
    (value) => value === 0, 'transient diagram selection to clear before the stale-preview check');
  const validText = document.getText();
  const lastValidSvg = await cdp.evaluate('document.querySelector("#diagram svg")?.outerHTML');
  await replaceDocument(editor, 'workspace {');
  await waitForBrowser(cdp, 'document.querySelector("#diagnostics")?.textContent ?? ""',
    (value) => String(value).includes('syntax'), 'expanded DSL syntax errors in the packaged preview');
  assert.equal(await cdp.evaluate('document.querySelector("#status")?.dataset.stale'), 'true');
  assert.equal(await cdp.evaluate('document.querySelector("#diagram svg")?.outerHTML'), lastValidSvg,
    'invalid expanded DSL must keep the last valid diagram');
  await replaceDocument(editor, validText);
  await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
    (value) => value === 'false', 'expanded DSL recovery in the packaged preview');
  await waitForBrowser(cdp, 'document.querySelector("#view-title")?.textContent ?? ""',
    (value) => String(value).startsWith('Company landscape'), 'the selected view after expanded DSL recovery');
}

async function exerciseExternalWorkspacePreview(
  repoRoot: string,
  scratch: string,
  webviewTabs: () => vscode.Tab[],
  waitForWebview: () => Promise<vscode.Tab[]>,
): Promise<void> {
  const examples = join(repoRoot, 'examples/external-workspaces');
  const canonicalScratch = realpathSync(scratch);
  const companyRoot = join(canonicalScratch, 'company');
  const bookshopRoot = join(canonicalScratch, 'bookshop');
  cpSync(join(examples, 'company'), companyRoot, { recursive: true });
  cpSync(join(examples, 'bookshop'), bookshopRoot, { recursive: true });
  const companyFile = join(companyRoot, 'company.kontur');
  writeFileSync(companyFile, readFileSync(join(companyRoot, 'company.dsl')));
  const originalCompany = readFileSync(companyFile, 'utf8');
  const bookshopFile = join(bookshopRoot, 'bookshop.dsl');
  const originalBookshop = readFileSync(bookshopFile, 'utf8');
  const platformFile = join(bookshopRoot, 'platform.dsl');
  const originalPlatform = readFileSync(platformFile, 'utf8');
  const navigationBookshop = originalBookshop
    .replace('Accepts and tracks orders', 'Accepts 😀 and tracks orders')
    .replace(/\n/g, '\r\n');
  writeFileSync(bookshopFile, navigationBookshop);

  const base = vscode.workspace.workspaceFolders?.length ?? 0;
  assert.ok(vscode.workspace.updateWorkspaceFolders(
    base, 0,
    { uri: vscode.Uri.file(companyRoot), name: 'Company fixture' },
    { uri: vscode.Uri.file(bookshopRoot), name: 'Bookshop fixture' },
  ));
  await waitUntil(() => (vscode.workspace.workspaceFolders?.length ?? 0) === base + 2, 'trusted sibling workspace roots');
  await delay(50);
  try {
    const company = await vscode.workspace.openTextDocument(vscode.Uri.file(companyFile));
    await vscode.window.showTextDocument(company, vscode.ViewColumn.One);
    await vscode.commands.executeCommand('kontur.openPreview');
    assert.equal((await waitForWebview()).length, 1);
    await vscode.commands.executeCommand('workbench.action.focusRightGroup');
    const companyTabs = vscode.window.tabGroups.all.flatMap(({ tabs }) => tabs)
      .filter(({ input }) => input instanceof vscode.TabInputText && input.uri.fsPath === companyFile);
    assert.equal(companyTabs.length, 1);
    await vscode.window.tabGroups.close(companyTabs);
    assert.equal(webviewTabs().length, 1, 'closing the entry editor must not close its preview');

    const debugPort = process.env.KONTUR_VSCODE_DEBUG_PORT!;
    const browser = await chromium.connectOverCDP(`http://127.0.0.1:${debugPort}`);
    try {
      let cdp = await connectToWebview(browser, company.uri.toString());
      await waitForBrowser(cdp, 'document.querySelector("#diagram svg")?.dataset.elementCount ?? null',
        (value) => value !== null, 'the composed Company/Bookshop preview');
      await cdp.evaluate(`(() => [...document.querySelectorAll('#diagram [data-element-id]')]
        .find(node => node.getAttribute('aria-label')?.includes('Orders'))?.dispatchEvent(new MouseEvent('dblclick', { bubbles: true })))()`);
      const ordersStart = navigationBookshop.indexOf('orders = container "Orders"');
      const ordersEnd = navigationBookshop.indexOf('\r\n', ordersStart);
      await waitUntil(() => {
        const active = vscode.window.activeTextEditor;
        return active?.document.uri.fsPath === bookshopFile
          && active.selection.start.isEqual(active.document.positionAt(ordersStart))
          && active.selection.end.isEqual(active.document.positionAt(ordersEnd));
      }, 'cross-file navigation to select the exact Bookshop declaration');
      let editor = vscode.window.activeTextEditor!;
      assert.deepEqual(editor.selection, new vscode.Selection(
        editor.document.positionAt(ordersStart), editor.document.positionAt(ordersEnd),
      ), 'external Unicode/CRLF locations must select the exact declaration');

      const oldName = 'orders = container "Orders"';
      const newName = 'orders = container "Unsaved Orders"';
      const changedBookshop = navigationBookshop.replace(oldName, newName);
      assert.notEqual(changedBookshop, navigationBookshop);
      await replaceDocument(editor, changedBookshop);
      assert.equal(readFileSync(bookshopFile, 'utf8'), navigationBookshop, 'external edits must not be saved');
      await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
        (value) => String(value).includes('Unsaved Orders'), 'unsaved external dependency edits in the preview');

      const lastValidViewBox = await readViewBox(cdp);
      await replaceDocument(editor, 'workspace {');
      await waitForBrowser(cdp, 'document.querySelector("#diagnostics")?.textContent ?? ""',
        (value) => String(value).includes('syntax'), 'external dependency diagnostics');
      assert.equal(await cdp.evaluate('document.querySelector("#status")?.dataset.stale'), 'true');
      assert.equal(await cdp.evaluate('document.querySelector("#diagram")?.textContent.includes("Unsaved Orders")'), true);
      assert.deepEqual(await readViewBox(cdp), lastValidViewBox, 'invalid dependency input must retain the last valid diagram and viewport');

      await replaceDocument(editor, changedBookshop);
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'false', 'preview recovery after correcting the external dependency');
      const viewport = await readViewBox(cdp);

      await replaceDocument(editor, navigationBookshop);
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'false', 'preview recovery after restoring the external buffer');

      const diskPlatform = originalPlatform.replace('Platform Orders', 'Disk Platform Orders');
      writeFileSync(platformFile, diskPlatform);
      await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
        (value) => String(value).includes('Disk Platform Orders'), 'a closed dependency disk change to reach the preview');
      writeFileSync(platformFile, originalPlatform);
      await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
        (value) => String(value).includes('Platform Orders') && !String(value).includes('Disk Platform Orders'),
        'the dependency disk change to be reflected after restoring its source');

      rmSync(bookshopFile);
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'true', 'missing external dependency diagnostics');
      writeFileSync(bookshopFile, navigationBookshop);
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'false', 'preview recovery after recreating a missing dependency without editing the entry');
      assert.deepEqual(await readViewBox(cdp), viewport, 'dependency recovery must preserve viewport state');
      assert.equal(readFileSync(bookshopFile, 'utf8'), navigationBookshop, 'the preview must leave external files untouched');

      const companyEditor = await vscode.window.showTextDocument(
        await vscode.workspace.openTextDocument(vscode.Uri.file(companyFile)), vscode.ViewColumn.One,
      );
      const missingNestedPath = join(bookshopRoot, 'new', 'nested', 'platform.dsl');
      const missingNestedImport = originalCompany.replace(
        '"../bookshop/platform.dsl"', '"../bookshop/new/nested/platform.dsl"',
      );
      await replaceDocument(companyEditor, missingNestedImport);
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'true', 'a missing dependency below an absent parent directory');
      mkdirSync(join(bookshopRoot, 'new', 'nested'), { recursive: true });
      writeFileSync(missingNestedPath, readFileSync(join(examples, 'bookshop/platform.dsl')));
      await waitForBrowser(cdp, 'document.querySelector("#diagram")?.textContent ?? ""',
        (value) => String(value).includes('Platform Orders'), 'creating missing dependency ancestors to recover without entry edits');
      await waitForBrowser(cdp, 'document.querySelector("#status")?.dataset.stale',
        (value) => value === 'false', 'preview recovery after creating missing dependency ancestors');
    } finally {
      await browser.close();
    }
  } finally {
    vscode.workspace.updateWorkspaceFolders(base, 2);
  }
}

type WebviewHandle = {
  frame: Frame;
  evaluate(expression: string): Promise<unknown>;
};

async function connectToWebview(browser: Browser, documentUri: string): Promise<WebviewHandle> {
  let lastFrames: { page: string; url: string }[] = [];
  for (let attempt = 0; attempt < 100; attempt++) {
    const pages = browser.contexts().flatMap((context) => context.pages());
    lastFrames = [];
    for (const page of pages) {
      for (const frame of page.frames()) {
        lastFrames.push({ page: page.url(), url: frame.url() });
        if (!frame.url().startsWith('vscode-webview://')) continue;
        try {
          const uri = await frame.evaluate(() => document.querySelector<HTMLMetaElement>(
            'meta[name="kontur-document-uri"]',
          )?.content);
          if (uri === documentUri) {
            return {
              frame,
              evaluate: (expression) => frame.evaluate(expression),
            };
          }
        } catch { /* The webview may be navigating while VS Code recreates its frame. */ }
      }
    }
    await delay(50);
  }
  throw new Error(`Could not attach to the packaged Kontur webview: ${JSON.stringify(lastFrames)}`);
}

async function replaceDocument(editor: vscode.TextEditor, text: string): Promise<void> {
  const document = editor.document;
  await editor.edit((edit) => edit.replace(
    new vscode.Range(document.positionAt(0), document.positionAt(document.getText().length)), text,
  ));
}

async function readViewBox(cdp: WebviewHandle): Promise<{ x: number; y: number; width: number; height: number }> {
  const values = await cdp.evaluate('document.querySelector("#diagram svg").getAttribute("viewBox").split(/\\s+/).map(Number)') as number[];
  return { x: values[0], y: values[1], width: values[2], height: values[3] };
}

async function waitForBrowser(
  cdp: WebviewHandle,
  expression: string,
  predicate: (value: unknown) => boolean,
  message: string,
): Promise<unknown> {
  let lastValue: unknown;
  for (let attempt = 0; attempt < 120; attempt++) {
    try {
      lastValue = await cdp.evaluate(expression);
      if (predicate(lastValue)) return lastValue;
    } catch {
      // The document execution context is briefly unavailable during a webview reload.
    }
    await delay(50);
  }
  throw new Error(`Timed out waiting for ${message}; last value: ${String(lastValue)}`);
}

async function waitForServiceProcess(): Promise<number> {
  for (let attempt = 0; attempt < 100; attempt++) {
    const pid = findServiceProcess();
    if (pid !== undefined) return pid;
    await delay(50);
  }
  throw new Error('The packaged preview-service process was not running.');
}

function findServiceProcess(): number | undefined {
  const processes = execFileSync('ps', ['-eo', 'pid=,ppid=,args='], { encoding: 'utf8' });
  for (const line of processes.split('\n')) {
    const match = /^\s*(\d+)\s+(\d+)\s+(.*)$/.exec(line);
    if (match && Number(match[2]) === process.pid && match[3].includes('/bin/kontur preview-service')) {
      return Number(match[1]);
    }
  }
  return undefined;
}

function processExists(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

async function waitUntil(condition: () => boolean, message: string): Promise<void> {
  for (let attempt = 0; attempt < 100; attempt++) {
    if (condition()) return;
    await delay(50);
  }
  throw new Error(`Timed out waiting for ${message}.`);
}

function delay(milliseconds: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}
