import * as vscode from 'vscode';
import { dirname, resolve, sep } from 'node:path';
import { realpathSync, statSync } from 'node:fs';
import { PreviewSession, type PreviewSessionMessage } from './previewSession';
import { isSupportedHost } from './platform';
import { PreviewService } from './serviceProcess';
import { findSourceElementId, parseNavigationRequest, sourceRange, type SourceMappingDocument } from './sourceMapping';
import {
  claimEvidenceTargetId,
  definitionTargetId,
  definitionReferenceTargetId,
  relationshipEvidenceTargetId,
  type ExpandedPreviewResult,
  type LocationDto,
  type ResolvedViewDto,
} from '../../preview/src/contract';
import type { PreviewServiceResponse } from '../../preview/src/serviceContract';

declare const __BUILD_STAMP__: string;

const PREVIEW_VIEW_TYPE = 'kontur.preview';
const PREVIEW_COMMAND = 'kontur.openPreview';

type ActiveSession = {
  document: vscode.TextDocument;
  panel: vscode.WebviewPanel;
  session: PreviewSession;
  subscriptions: vscode.Disposable[];
  ready: boolean;
  latestMessage?: PreviewSessionMessage;
  watchers: vscode.Disposable[];
  watcherKey: string;
  lastValidDependencies: PreviewServiceResponse['dependencies'];
  navigatingUri?: string;
  sourceMap?: {
    revision: number;
    view?: ResolvedViewDto;
    targets: Map<string, { location: LocationDto; uri: string; snapshot?: string }>;
  };
  latestSelection?: EditorSelectionMessage;
};

type EditorSelectionMessage = { type: 'editor-selection'; revision: number; id: string | null };

let activeSession: ActiveSession | undefined;

export function activate(context: vscode.ExtensionContext): void {
  context.subscriptions.push(
    vscode.commands.registerCommand(PREVIEW_COMMAND, () => openPreview(context)),
    vscode.workspace.onDidChangeTextDocument((event) => {
      if (activeSession && event.contentChanges.length > 0 && isSupportedSource(event.document)) {
        activeSession.session.documentChanged(canonicalUri(event.document));
      }
    }),
    vscode.workspace.onDidOpenTextDocument((document) => {
      const current = activeSession;
      if (current && isSupportedSource(document) && current.navigatingUri !== canonicalUri(document)) {
        current.session.documentAvailabilityChanged(canonicalUri(document));
      }
    }),
    vscode.workspace.onDidCloseTextDocument((document) => {
      if (activeSession && isSupportedSource(document)) {
        activeSession.session.documentAvailabilityChanged(canonicalUri(document));
      }
    }),
    vscode.workspace.onDidChangeWorkspaceFolders(() => {
      if (!activeSession) return;
      disposeWatchers(activeSession);
      activeSession.session.refresh();
    }),
    vscode.window.onDidChangeTextEditorSelection((event) => {
      const current = activeSession;
      if (current) postEditorSelection(current, event.textEditor.document, event.selections[0]?.active);
    }),
  );
}

export function deactivate(): Promise<void> | undefined {
  return activeSession ? closeSession(activeSession, true) : undefined;
}

async function openPreview(context: vscode.ExtensionContext): Promise<void> {
  const document = vscode.window.activeTextEditor?.document;
  if (!document || !isSupportedSource(document)) {
    void vscode.window.showInformationMessage('Open a local .dsl or .kontur document to preview its architecture.');
    return;
  }
  try {
    if (!statSync(document.uri.fsPath).isFile()) throw new Error('not a file');
  } catch {
    void vscode.window.showInformationMessage('Preview requires an existing local .dsl or .kontur file.');
    return;
  }
  if (!vscode.workspace.isTrusted) {
    void vscode.window.showErrorMessage('Kontur preview is disabled in Restricted Mode. Trust this workspace to load local dependencies.');
    return;
  }
  if (!isSupportedHost()) {
    void vscode.window.showErrorMessage('Kontur preview supports Linux and macOS on x64 and arm64.');
    return;
  }

  if (activeSession?.document.uri.toString() === document.uri.toString()) {
    activeSession.panel.reveal(vscode.ViewColumn.Beside);
    activeSession.session.retry();
    return;
  }
  if (activeSession) await closeSession(activeSession, true);

  const mediaRoot = vscode.Uri.joinPath(context.extensionUri, 'media');
  const panel = vscode.window.createWebviewPanel(
    PREVIEW_VIEW_TYPE,
    'Kontur Preview',
    vscode.ViewColumn.Beside,
    { enableScripts: true, localResourceRoots: [mediaRoot] },
  );
  let current: ActiveSession | undefined;
  const session = new PreviewSession({
    documentUri: document.uri.toString(),
    readDocuments: () => vscode.workspace.textDocuments
      .filter(isSupportedSource)
      .map((source) => ({ documentUri: source.uri.toString(), text: source.getText() })),
    allowedRoots: () => allowedRoots(document),
    createService: () => new PreviewService(context.asAbsolutePath('bin/kontur')),
    post: (message) => {
      if (!current) return;
      current.latestMessage = message;
      if (message.type === 'pending') {
        current.sourceMap = undefined;
        current.latestSelection = undefined;
      } else if (message.type === 'result') {
        if (message.result.status === 'ok' && 'view' in message.result) {
          current.sourceMap = createSourceMap(message.revision, message.result.view, message, document);
          current.lastValidDependencies = message.dependencies;
        } else if (message.result.schemaVersion === 5 && message.result.status === 'ok') {
          current.sourceMap = createArchitectureSourceMap(message.revision, message.result, message, document);
          current.lastValidDependencies = message.dependencies;
        }
        else current.sourceMap = undefined;
        current.latestSelection = undefined;
      } else {
        current.sourceMap = undefined;
        current.latestSelection = undefined;
      }
      if (current.ready) void panel.webview.postMessage(toWebviewMessage(message));
      if (message.type === 'result' && message.result.status === 'ok' && 'view' in message.result) {
        const editor = vscode.window.activeTextEditor ?? boundEditor(current);
        if (editor) postEditorSelection(current, editor.document, editor.selection.active);
      }
      if (message.type === 'result') {
        const watchable = message.result.status === 'ok'
          ? message.dependencies
          : [...current.lastValidDependencies, ...message.dependencies];
        if (replaceDependencyWatchers(current, watchable, document)) current.session.refresh();
      }
    },
  });
  current = {
    document, panel, session, subscriptions: [], ready: false,
    watchers: [], watcherKey: '', lastValidDependencies: [],
  };
  activeSession = current;
  current.subscriptions.push(panel.onDidDispose(() => { void closeSession(current, false); }));
  current.subscriptions.push(panel.webview.onDidReceiveMessage((message: unknown) => {
    if (isReadyMessage(message)) {
      current.ready = true;
      if (current.latestMessage) void panel.webview.postMessage(toWebviewMessage(current.latestMessage));
      if (current.latestSelection && current.sourceMap?.revision === current.latestSelection.revision) {
        void panel.webview.postMessage(current.latestSelection);
      }
      return;
    }
    const selection = parseViewSelectionMessage(message);
    if (selection) {
      current.session.selectView(selection);
      return;
    }
    const sourceMap = current.sourceMap;
    if (!sourceMap) return;
    const id = parseNavigationRequest(message, sourceMap.revision, new Set(sourceMap.targets.keys()));
    const target = id ? sourceMap.targets.get(id) : undefined;
    if (!target) return;
    void navigateToSource(current, sourceMap.revision, target);
  }));
  panel.webview.html = webviewHtml(panel.webview, context.extensionUri, document.uri.toString());
  session.start();
}

function isSupportedSource(document: vscode.TextDocument): boolean {
  return document.uri.scheme === 'file' && /\.(dsl|kontur)$/i.test(document.uri.path);
}

function allowedRoots(entry: vscode.TextDocument): string[] {
  return [
    vscode.Uri.file(dirname(entry.uri.fsPath)).toString(),
    ...(vscode.workspace.workspaceFolders ?? [])
      .filter((folder) => folder.uri.scheme === 'file')
      .map((folder) => folder.uri.toString()),
  ];
}

function disposeWatchers(session: ActiveSession): void {
  for (const watcher of session.watchers.splice(0)) watcher.dispose();
  session.watcherKey = '';
}

function replaceDependencyWatchers(
  session: ActiveSession,
  dependencies: PreviewServiceResponse['dependencies'],
  entry: vscode.TextDocument,
): boolean {
  const roots = allowedRoots(entry).map((uri) => canonicalPath(vscode.Uri.parse(uri).fsPath));
  const paths = [...new Set(dependencies.map(({ documentUri }) =>
    resolve(vscode.Uri.parse(documentUri).fsPath)))].filter((path) => roots.some((root) => path === root || path.startsWith(`${root}${sep}`)));
  const bases = new Set<string>();
  for (const path of paths) {
    let directory = dirname(path);
    while (true) {
      try {
        if (statSync(directory).isDirectory()) {
          const canonical = canonicalPath(directory);
          if (roots.some((root) => canonical === root || canonical.startsWith(`${root}${sep}`))) bases.add(canonical);
          break;
        }
      } catch {
        // Walk upward to the nearest existing directory so missing chains remain watchable.
      }
      const parent = dirname(directory);
      if (parent === directory) break;
      directory = parent;
    }
  }
  const key = JSON.stringify({ paths: paths.sort(), bases: [...bases].sort() });
  if (key === session.watcherKey) return false;

  const candidates: vscode.Disposable[] = [];
  try {
    for (const base of bases) {
      const watcher = vscode.workspace.createFileSystemWatcher(new vscode.RelativePattern(vscode.Uri.file(base), '**/*'));
      const changed = (uri: vscode.Uri) => {
        const eventPath = resolve(uri.fsPath);
        if (paths.some((path) => path === eventPath || path.startsWith(`${eventPath}${sep}`))) {
          session.session.refresh();
        }
      };
      candidates.push(watcher, watcher.onDidCreate(changed), watcher.onDidChange(changed), watcher.onDidDelete(changed));
    }
  } catch {
    for (const watcher of candidates) watcher.dispose();
    return false;
  }
  const previous = session.watchers;
  session.watchers = candidates;
  session.watcherKey = key;
  for (const watcher of previous) watcher.dispose();
  return true;
}

function toWebviewMessage(message: PreviewSessionMessage): unknown {
  if (message.type === 'result') return { type: message.type, revision: message.revision, result: message.result };
  return message;
}

async function closeSession(session: ActiveSession, closePanel: boolean): Promise<void> {
  if (activeSession === session) activeSession = undefined;
  disposeWatchers(session);
  for (const subscription of session.subscriptions.splice(0)) subscription.dispose();
  const stopping = session.session.dispose();
  if (closePanel) session.panel.dispose();
  await stopping;
}

function isReadyMessage(value: unknown): boolean {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    && Object.keys(value).length === 1 && (value as { type?: unknown }).type === 'ready';
}

function sourceDocument(document: vscode.TextDocument): SourceMappingDocument {
  return {
    documentUri: canonicalPath(document.uri.fsPath),
    lineCount: document.lineCount,
    lineAt: (line) => document.lineAt(line),
    offsetAt: ({ line, character }) => document.offsetAt(new vscode.Position(line, character)),
  };
}

function createSourceMap(
  revision: number,
  view: ResolvedViewDto,
  response: Extract<PreviewSessionMessage, { type: 'result' }>,
  document: vscode.TextDocument,
): NonNullable<ActiveSession['sourceMap']> {
  const uriByPath = new Map<string, string>();
  for (const dependency of response.dependencies) {
    if (dependency.state === 'loaded') {
      uriByPath.set(canonicalPath(vscode.Uri.parse(dependency.documentUri).fsPath), dependency.documentUri);
    }
  }
  const snapshotByPath = new Map(response.documents.map(({ documentUri, text }) => [
    canonicalPath(vscode.Uri.parse(documentUri).fsPath), text,
  ]));
  const openDocuments = [...vscode.workspace.textDocuments, document];
  const targets = new Map<string, { location: LocationDto; uri: string; snapshot?: string }>();
  for (const target of [...view.elements, ...view.boundaries]) {
    const location = target.source;
    if (!location) continue;
    const uri = uriByPath.get(canonicalPath(location.file));
    if (!uri) continue;
    const path = canonicalPath(location.file);
    const snapshot = snapshotByPath.get(path);
    targets.set(target.id, { location, uri, snapshot });
    const source = openDocuments.find((candidate) => canonicalPath(candidate.uri.fsPath) === path);
    if (snapshot !== undefined && source?.getText() !== snapshot) targets.delete(target.id);
  }
  return { revision, view, targets };
}

function createArchitectureSourceMap(
  revision: number,
  result: Extract<ExpandedPreviewResult, { status: 'ok' }>,
  response: Extract<PreviewSessionMessage, { type: 'result' }>,
  document: vscode.TextDocument,
): NonNullable<ActiveSession['sourceMap']> {
  const uriByPath = new Map<string, string>();
  for (const dependency of response.dependencies) if (dependency.state === 'loaded') {
    uriByPath.set(canonicalPath(vscode.Uri.parse(dependency.documentUri).fsPath), dependency.documentUri);
  }
  const snapshotByPath = new Map(response.documents.map(({ documentUri, text }) => [canonicalPath(vscode.Uri.parse(documentUri).fsPath), text]));
  const openDocuments = [...vscode.workspace.textDocuments, document];
  const targets = new Map<string, { location: LocationDto; uri: string; snapshot?: string }>();
  const add = (id: string, location: LocationDto | null) => {
    if (!location) return;
    const path = canonicalPath(location.file);
    const uri = uriByPath.get(path);
    if (!uri) return;
    const snapshot = snapshotByPath.get(path);
    if (snapshot !== undefined && openDocuments.find((source) => canonicalPath(source.uri.fsPath) === path)?.getText() !== snapshot) return;
    targets.set(id, { location, uri, snapshot });
  };
  for (const element of result.projection.elements) {
    add(element.id, element.source);
    add(definitionTargetId(element.id), element.definitionSource);
    add(definitionReferenceTargetId(element.id), element.definitionReference);
  }
  for (const boundary of result.projection.boundaries) add(boundary.id, boundary.assertionSource ?? boundary.source);
  for (const group of result.projection.correlationGroups) {
    add(group.id, group.assertionSource);
    for (const member of group.members) add(member.id, member.source);
  }
  for (const [relationshipIndex, relationship] of result.projection.relationships.entries()) {
    relationship.evidence.forEach((location, evidenceIndex) => add(
      relationshipEvidenceTargetId(relationshipIndex, evidenceIndex), location,
    ));
  }
  for (const claim of result.claims.correlations) {
    const addEvidence = (field: string, evidence: { sourceId: string; location: LocationDto }[], variantIndex: number) => {
      evidence.forEach((entry, evidenceIndex) => add(
        claimEvidenceTargetId(claim.id, field, variantIndex, evidenceIndex), entry.location,
      ));
    };
    for (const field of ['name', 'description'] as const) claim[field].variants.forEach((variant, variantIndex) =>
      addEvidence(field, variant.evidence, variantIndex));
    claim.responsibilities.forEach((responsibility, index) => addEvidence(
      `responsibility-${index}`, responsibility.evidence, 0,
    ));
    for (const field of ['stages', 'tags'] as const) claim[field].forEach((entry, index) =>
      entry.evidence.forEach((location, evidenceIndex) => add(
        claimEvidenceTargetId(claim.id, `${field}-${index}`, 0, evidenceIndex), location,
      )));
  }
  return { revision, targets };
}

function findArchitectureSourceId(
  targets: ReadonlyMap<string, { location: LocationDto; uri: string }>,
  position: vscode.Position,
  document: SourceMappingDocument,
): string | null {
  let best: { id: string; length: number } | undefined;
  for (const [id, target] of targets) {
    if (target.uri !== document.documentUri) continue;
    const range = sourceRange(target.location, document);
    if (!range || position.isBefore(new vscode.Position(range.start.line, range.start.character))
      || !position.isBefore(new vscode.Position(range.end.line, range.end.character))) continue;
    const length = document.offsetAt(range.end) - document.offsetAt(range.start);
    if (!best || length < best.length) best = { id, length };
  }
  return best?.id ?? null;
}

function parseViewSelectionMessage(value: unknown): { viewKey: string; parameters: Record<string, string> } | undefined {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return;
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== Object.prototype && prototype !== null) return;
  const message = value as Record<string, unknown>;
  if (Object.keys(message).length !== 2 || message.type !== 'select-view' || typeof message.selection !== 'object' || message.selection === null || Array.isArray(message.selection)) return;
  const selection = message.selection as Record<string, unknown>;
  const selectionPrototype = Object.getPrototypeOf(selection);
  if (selectionPrototype !== Object.prototype && selectionPrototype !== null) return;
  if (Object.keys(selection).length !== 2 || typeof selection.viewKey !== 'string' || !selection.viewKey
    || typeof selection.parameters !== 'object' || selection.parameters === null || Array.isArray(selection.parameters)) return;
  const parameters = selection.parameters as Record<string, unknown>;
  const parametersPrototype = Object.getPrototypeOf(parameters);
  if (parametersPrototype !== Object.prototype && parametersPrototype !== null) return;
  if (Object.entries(parameters).some(([key, parameter]) => !['environment', 'stage'].includes(key) || typeof parameter !== 'string')) return;
  return { viewKey: selection.viewKey, parameters: parameters as Record<string, string> };
}

function boundEditor(session: ActiveSession): vscode.TextEditor | undefined {
  return vscode.window.visibleTextEditors.find(
    (editor) => editor.document.uri.toString() === session.document.uri.toString(),
  );
}

function postEditorSelection(
  session: ActiveSession,
  document: vscode.TextDocument,
  position?: vscode.Position,
): void {
  const sourceMap = session.sourceMap;
  if (!sourceMap) return;
  const id = position
    ? sourceMap.view
      ? findSourceElementId(sourceMap.view, position, sourceDocument(document)) ?? null
      : findArchitectureSourceId(sourceMap.targets, position, sourceDocument(document))
    : null;
  const message: EditorSelectionMessage = { type: 'editor-selection', revision: sourceMap.revision, id };
  session.latestSelection = message;
  if (session.ready) void session.panel.webview.postMessage(message);
}

async function navigateToSource(
  session: ActiveSession,
  revision: number,
  target: { location: LocationDto; uri: string; snapshot?: string },
): Promise<void> {
  const existing = vscode.workspace.textDocuments.find((document) =>
    document.uri.scheme === 'file' && canonicalPath(document.uri.fsPath) === canonicalPath(target.location.file));
  const uri = vscode.Uri.parse(target.uri);
  const wasOpen = existing !== undefined;
  session.navigatingUri = target.uri;
  let editor: vscode.TextEditor;
  try {
    const document = existing ?? await vscode.workspace.openTextDocument(uri);
    editor = await vscode.window.showTextDocument(document, {
      viewColumn: vscode.ViewColumn.One,
      preserveFocus: false,
    });
  } finally {
    session.navigatingUri = undefined;
  }
  if (activeSession !== session || session.sourceMap?.revision !== revision) return;
  if (canonicalPath(editor.document.uri.fsPath) !== canonicalPath(target.location.file)
    || (target.snapshot !== undefined && editor.document.getText() !== target.snapshot)) return;
  const range = sourceRange(target.location, sourceDocument(editor.document));
  if (!range) return;
  const start = new vscode.Position(range.start.line, range.start.character);
  const end = new vscode.Position(range.end.line, range.end.character);
  const selection = new vscode.Range(start, end);
  editor.selection = new vscode.Selection(start, end);
  editor.revealRange(selection, vscode.TextEditorRevealType.InCenter);
  if (!wasOpen) session.session.documentAvailabilityChanged(canonicalUri(editor.document));
}

function canonicalPath(file: string): string {
  try {
    return realpathSync(file);
  } catch {
    return file;
  }
}

function canonicalUri(document: vscode.TextDocument): string {
  return vscode.Uri.file(canonicalPath(document.uri.fsPath)).toString();
}

function webviewHtml(webview: vscode.Webview, extensionUri: vscode.Uri, documentUri: string): string {
  const script = webview.asWebviewUri(vscode.Uri.joinPath(extensionUri, 'media', 'webview.js'));
  const style = webview.asWebviewUri(vscode.Uri.joinPath(extensionUri, 'media', 'preview.css'));
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <meta name="kontur-document-uri" content="${escapeHtmlAttribute(documentUri)}">
  <meta name="kontur-build-stamp" content="${escapeHtmlAttribute(__BUILD_STAMP__)}">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src ${webview.cspSource} data:; style-src ${webview.cspSource} 'unsafe-inline'; font-src ${webview.cspSource}; script-src ${webview.cspSource};">
  <link rel="stylesheet" href="${style}">
  <title>Kontur Preview</title>
</head>
<body>
  <div id="app"></div>
  <script type="module" src="${script}"></script>
</body>
</html>`;
}

function escapeHtmlAttribute(value: string): string {
  return value.replace(/[&<>"']/g, (character) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
  })[character]!);
}
