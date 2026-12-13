import assert from 'node:assert/strict';
import { chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { PreviewSession, type PreviewSessionMessage, type PreviewServiceClient } from '../previewSession';
import { isSupportedHost } from '../platform';
import { PreviewService } from '../serviceProcess';
import { findSourceElementId, parseNavigationRequest, sourceRange, type SourceMappingDocument } from '../sourceMapping';
import type { LocationDto, ResolvedViewDto } from '../../../preview/src/contract';

const validRequest = (revision: number) => ({
  schemaVersion: 3 as const,
  revision,
  entryUri: 'file:///service%20test.dsl',
  documents: [{ documentUri: 'file:///service%20test.dsl', text: 'unsaved source' }],
  allowedRoots: [],
  selection: null,
});

const fakeCliSource = String.raw`#!/usr/bin/env node
const fs = require('node:fs');
const mode = process.env.KONTUR_TEST_MODE || 'echo';
if (process.env.KONTUR_TEST_PID_FILE) fs.appendFileSync(process.env.KONTUR_TEST_PID_FILE, String(process.pid) + '\n');
if (mode === 'stderr') process.stderr.write('x'.repeat(100000));
if (mode === 'crash') { process.stderr.write('mock service failure'); process.exit(42); }
process.stdin.setEncoding('utf8');
let input = '';
process.stdin.on('data', (chunk) => {
  input += chunk;
  for (;;) {
    const newline = input.indexOf('\n');
    if (newline < 0) break;
    const request = JSON.parse(input.slice(0, newline));
    input = input.slice(newline + 1);
    if (mode === 'timeout') continue;
    if (mode === 'malformed') { process.stdout.write('not-json\n'); continue; }
    if (mode === 'oversized') { process.stdout.write('x'.repeat(128 * 1024 * 1024 + 1) + '\n'); continue; }
    process.stdout.write(JSON.stringify({
      schemaVersion: 3,
      revision: request.revision,
      entryUri: request.entryUri,
      dependencies: [],
      result: { schemaVersion: 1, status: 'error', diagnostics: [
        { code: 'syntax', severity: 'error', message: request.documents[0].text, location: null }
      ] },
    }) + '\n');
  }
});
process.stdin.on('end', () => process.exit(0));
`;

describe('supported extension host', () => {
  it('accepts Linux and macOS on x64 and arm64', () => {
    assert.equal(isSupportedHost('linux', 'x64'), true);
    assert.equal(isSupportedHost('linux', 'arm64'), true);
    assert.equal(isSupportedHost('darwin', 'x64'), true);
    assert.equal(isSupportedHost('darwin', 'arm64'), true);
    assert.equal(isSupportedHost('win32', 'x64'), false);
    assert.equal(isSupportedHost('linux', 'ia32'), false);
  });
});

describe('source location mapping', () => {
  it('converts Unicode-scalar columns to UTF-16 editor positions', () => {
    const document = mappingDocument(['x😀Y']);
    assert.deepEqual(sourceRange(location(1, 3, 1, 4), document), {
      start: { line: 0, character: 3 },
      end: { line: 0, character: 4 },
    });
  });

  it('converts multiline locations and rejects unrepresentable ranges', () => {
    const document = mappingDocument(['ab', 'cd'], 2);
    assert.deepEqual(sourceRange(location(1, 2, 2, 2), document), {
      start: { line: 0, character: 1 },
      end: { line: 1, character: 1 },
    });
    assert.equal(sourceRange(location(1, 4, 1, 5), document), undefined);
    assert.equal(sourceRange(location(3, 1, 3, 1), document), undefined);
    assert.equal(sourceRange(location(2, 2, 1, 2), document), undefined);
    assert.equal(sourceRange({ ...location(1, 1, 1, 2), file: 'file:///other.dsl' }, document), undefined);
  });

  it('matches the narrowest visible source range and ignores invalid candidates', () => {
    const document = mappingDocument(['system {', '  container {', '  }', '}']);
    const view = {
      elements: [{ id: 'container', source: location(2, 3, 3, 4) }],
      boundaries: [{ id: 'system', name: 'System', description: null, source: location(1, 1, 4, 2) }],
    } as unknown as ResolvedViewDto;
    assert.equal(findSourceElementId(view, { line: 1, character: 3 }, document), 'container');
    assert.equal(findSourceElementId(view, { line: 0, character: 0 }, document), 'system');
    assert.equal(findSourceElementId(view, { line: 3, character: 1 }, document), undefined);
  });
});

describe('preview navigation message validation', () => {
  const visibleIds = new Set(['order_api']);

  it('accepts a current visible ID and rejects malformed, stale, unknown, or path-bearing requests', () => {
    assert.equal(parseNavigationRequest({ type: 'navigate-to-source', revision: 4, id: 'order_api' }, 4, visibleIds), 'order_api');
    assert.equal(parseNavigationRequest({ type: 'navigate-to-source', revision: 3, id: 'order_api' }, 4, visibleIds), undefined);
    assert.equal(parseNavigationRequest({ type: 'navigate-to-source', revision: 4, id: 'other' }, 4, visibleIds), undefined);
    assert.equal(parseNavigationRequest({ type: 'navigate-to-source', revision: 4, id: 'order_api', path: '/etc/passwd' }, 4, visibleIds), undefined);
    assert.equal(parseNavigationRequest(Object.assign(Object.create({ path: '/etc/passwd' }), {
      type: 'navigate-to-source', revision: 4, id: 'order_api',
    }), 4, visibleIds), undefined);
    assert.equal(parseNavigationRequest({ type: 'open-file', revision: 4, id: 'order_api' }, 4, visibleIds), undefined);
  });
});

function location(line: number, column: number, endLine: number, endColumn: number): LocationDto {
  return { file: 'file:///bound.dsl', line, column, endLine, endColumn };
}

function mappingDocument(lines: string[], lineBreakLength = 1): SourceMappingDocument {
  return {
    documentUri: 'file:///bound.dsl',
    lineCount: lines.length,
    lineAt: (line) => ({ text: lines[line] }),
    offsetAt: ({ line, character }) => lines.slice(0, line).reduce(
      (length, text) => length + text.length + lineBreakLength, 0,
    ) + character,
  };
}

function fakeCli(mode = 'echo') {
  const directory = mkdtempSync(join(tmpdir(), 'kontur service fake-'));
  const executable = join(directory, 'kontur fake');
  writeFileSync(executable, fakeCliSource.replace(
    "const mode = process.env.KONTUR_TEST_MODE || 'echo';",
    `const mode = ${JSON.stringify(mode)};`,
  ));
  chmodSync(executable, 0o755);
  return { directory, executable, mode };
}

describe('preview service child process', () => {
  it('sends snapshots as framed JSON to one persistent process and correlates responses', async () => {
    const fake = fakeCli();
    const pidFile = join(fake.directory, 'pids');
    const previous = process.env.KONTUR_TEST_PID_FILE;
    process.env.KONTUR_TEST_PID_FILE = pidFile;
    const service = new PreviewService(fake.executable);
    try {
      const first = await service.request(validRequest(1));
      const second = await service.request(validRequest(2));
      assert.equal(first.revision, 1);
      assert.equal(second.revision, 2);
      assert.equal(second.result.status, 'error');
      assert.equal(new Set(readFileSync(pidFile, 'utf8').trim().split('\n')).size, 1);
    } finally {
      await service.dispose();
      if (previous === undefined) delete process.env.KONTUR_TEST_PID_FILE;
      else process.env.KONTUR_TEST_PID_FILE = previous;
      rmSync(fake.directory, { recursive: true, force: true });
    }
  });

  it('accepts a valid encoded request and response larger than the former 5 MiB frame limit', async () => {
    const fake = fakeCli();
    const service = new PreviewService(fake.executable);
    const text = 'x\n'.repeat(1_800_000);
    try {
      const response = await service.request({
        ...validRequest(1),
        documents: [{ documentUri: validRequest(1).entryUri, text }],
      });
      assert.equal(response.result.status, 'error');
      if (response.result.schemaVersion !== 1 || response.result.status !== 'error') throw new Error('expected diagnostic response');
      assert.equal(response.result.diagnostics[0].message, text);
    } finally {
      await service.dispose();
      rmSync(fake.directory, { recursive: true, force: true });
    }
  });

  it('reports spawn and unexpected child-exit failures', async () => {
    const missing = new PreviewService('/no/such/kontur');
    await assert.rejects(missing.request(validRequest(1)), /spawn|could not start/i);
    await missing.dispose();

    const fake = fakeCli('crash');
    const crashed = new PreviewService(fake.executable);
    try {
      await assert.rejects(crashed.request(validRequest(1)), /exited unexpectedly \(42\): mock service failure/i);
    } finally {
      await crashed.dispose();
      rmSync(fake.directory, { recursive: true, force: true });
    }
  });

  it('fails closed on malformed and oversized output and bounds captured stderr', async () => {
    for (const mode of ['malformed', 'oversized', 'stderr']) {
      const fake = fakeCli(mode);
      const service = new PreviewService(fake.executable);
      try {
        if (mode === 'stderr') {
          const response = await service.request(validRequest(1));
          assert.equal(response.revision, 1);
          assert.ok(Buffer.byteLength(service.stderr) <= 64 * 1024);
        } else {
          await assert.rejects(service.request(validRequest(1)), /protocol|JSON|frame|response/i);
        }
      } finally {
        await service.dispose();
        rmSync(fake.directory, { recursive: true, force: true });
      }
    }
  });

  it('times out and terminates a service that does not answer', async () => {
    const fake = fakeCli('timeout');
    const service = new PreviewService(fake.executable, { responseTimeoutMs: 50 });
    try {
      await assert.rejects(service.request(validRequest(1)), /timed out|timeout/i);
    } finally {
      await service.dispose();
      rmSync(fake.directory, { recursive: true, force: true });
    }
  });

  it('closes stdin and waits for graceful child shutdown', async () => {
    const fake = fakeCli();
    const service = new PreviewService(fake.executable);
    await service.request(validRequest(1));
    await service.dispose();
    await service.dispose();
    rmSync(fake.directory, { recursive: true, force: true });
  });
});

describe('preview session snapshots', () => {
  it('ignores unrelated documents and marks bound dirty edits pending immediately before the fixed debounce', async () => {
    const uri = 'file:///bound.dsl';
    const requests: string[] = [];
    const messages: PreviewSessionMessage[] = [];
    const clock = new FakeClock();
    const service: PreviewServiceClient = {
      async request(request) {
        requests.push(request.documents[0].text);
        return {
          schemaVersion: 3,
          revision: request.revision,
          entryUri: request.entryUri,
          dependencies: [{ documentUri: request.entryUri, state: 'loaded' as const, sourceId: 'main.dsl' }],
          result: {
            schemaVersion: 1,
            status: 'error',
              diagnostics: [{ code: 'syntax', severity: 'error', message: request.documents[0].text, location: null }],
          },
        };
      },
      async dispose() {},
    };
    let text = 'initial';
    const session = new PreviewSession({
      documentUri: uri,
      readDocuments: () => [{ documentUri: uri, text }],
      allowedRoots: () => [],
      createService: () => service,
      post: (message) => messages.push(message),
      clock,
    });

    session.start();
    await settle();
    assert.deepEqual(requests, ['initial']);
    session.documentChanged('file:///unrelated.dsl');
    clock.advance(500);
    await settle();
    assert.deepEqual(requests, ['initial']);

    text = 'unsaved buffer';
    session.documentChanged(uri);
    assert.deepEqual(messages.at(-1), { type: 'pending', revision: 2, selection: null });
    clock.advance(199);
    await settle();
    assert.deepEqual(requests, ['initial']);
    clock.advance(1);
    await settle();
    assert.deepEqual(requests, ['initial', 'unsaved buffer']);
    assert.equal(messages.at(-1)?.type, 'result');
    session.dispose();
  });

  it('discards a superseded response that arrives before the next debounced request', async () => {
    const clock = new FakeClock();
    const posts: PreviewSessionMessage[] = [];
    const calls = deferredClient();
    let text = 'latest';
    const session = new PreviewSession({
      documentUri: 'file:///bound.dsl',
      readDocuments: () => [{ documentUri: 'file:///bound.dsl', text }],
      allowedRoots: () => [],
      createService: () => calls.client,
      post: (message) => posts.push(message),
      clock,
    });

    session.start();
    text = 'new buffer';
    session.documentChanged('file:///bound.dsl');
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();
    assert.equal(posts.some((message) => message.type === 'result'), false);
    assert.equal(calls.requests.length, 1);

    clock.advance(200);
    assert.equal(calls.requests[1].request.documents[0].text, 'new buffer');
    calls.requests[1].resolve(responseFor(calls.requests[1].request));
    await settle();
    assert.deepEqual(posts.filter((message) => message.type === 'result').map(({ revision }) => revision), [2]);
    await session.dispose();
  });

  it('correlates view selections with the exact source revision and preserves the selection through edits', async () => {
    const clock = new FakeClock();
    const posts: PreviewSessionMessage[] = [];
    const calls = deferredClient();
    let text = 'initial';
    const session = new PreviewSession({
      documentUri: 'file:///bound.kontur',
      readDocuments: () => [{ documentUri: 'file:///bound.kontur', text }],
      allowedRoots: () => [],
      createService: () => calls.client,
      post: (message) => posts.push(message),
      clock,
    });

    session.start();
    session.selectView({ viewKey: 'Production deployment', parameters: { stage: 'dev' } });
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();
    assert.equal(posts.some((message) => message.type === 'result'), false, 'initial selection result is stale');
    assert.deepEqual(calls.requests[1].request.selection, {
      viewKey: 'Production deployment', parameters: { stage: 'dev' },
    });

    text = 'edited source';
    session.documentChanged('file:///bound.kontur');
    calls.requests[1].resolve(responseFor(calls.requests[1].request));
    await settle();
    clock.advance(200);
    assert.deepEqual(calls.requests[2].request.selection, {
      viewKey: 'Production deployment', parameters: { stage: 'dev' },
    });
    assert.equal(calls.requests[2].request.documents[0].text, 'edited source');
    calls.requests[2].resolve(responseFor(calls.requests[2].request));
    await settle();
    assert.deepEqual(posts.filter((message) => message.type === 'result').map(({ revision }) => revision), [3]);
    await session.dispose();
  });

  it('does not pin the unselected sentinel when discovery fails before returning choices', async () => {
    const calls = deferredClient();
    const clock = new FakeClock();
    const session = new PreviewSession({
      documentUri: 'file:///bound.kontur',
      readDocuments: () => [{ documentUri: 'file:///bound.kontur', text: 'source' }],
      allowedRoots: () => [],
      createService: () => calls.client,
      post() {},
      clock,
    });
    session.start();
    calls.requests[0].resolve({
      schemaVersion: 3,
      revision: 1,
      entryUri: 'file:///bound.kontur',
      dependencies: [{ documentUri: 'file:///bound.kontur', state: 'loaded', sourceId: 'bound.kontur' }],
      result: {
        schemaVersion: 5, status: 'error', views: [],
        selection: { viewKey: 'unselected', parameters: { environment: null, stage: null } },
        projection: null, claims: null,
        diagnostics: [{ code: 'syntax', severity: 'error', message: 'invalid', location: null }],
        mainWorkspaceId: '', workspaces: [], imports: [],
      },
    });
    await settle();
    session.documentChanged('file:///bound.kontur');
    clock.advance(200);
    await settle();
    assert.equal(calls.requests[1].request.selection, null);
    await session.dispose();
  });

  it('allows one in-flight request and sends only the newest pending snapshot', async () => {
    const clock = new FakeClock();
    const posts: PreviewSessionMessage[] = [];
    const calls = deferredClient();
    let text = 'initial';
    const session = new PreviewSession({
      documentUri: 'file:///bound.dsl',
      readDocuments: () => [{ documentUri: 'file:///bound.dsl', text }],
      allowedRoots: () => [],
      createService: () => calls.client,
      post: (message) => posts.push(message),
      clock,
    });

    session.start();
    text = 'middle edit';
    session.documentChanged('file:///bound.dsl');
    clock.advance(200);
    assert.equal(calls.requests.length, 1, 'a second request must wait for the in-flight response');
    text = 'newest edit';
    session.documentChanged('file:///bound.dsl');
    clock.advance(200);
    assert.equal(calls.requests.length, 1, 'edits must not create parallel requests');
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();
    assert.equal(calls.requests.length, 2);
    assert.equal(calls.requests[1].request.documents[0].text, 'newest edit');
    calls.requests[1].resolve(responseFor(calls.requests[1].request));
    await settle();
    assert.deepEqual(posts.filter((message) => message.type === 'result').map(({ revision }) => revision), [3]);
    await session.dispose();
  });

  it('captures immutable complete open-document snapshots and allowed roots per revision', async () => {
    const clock = new FakeClock();
    const calls = deferredClient();
    let documents = [
      { documentUri: 'file:///company/main.kontur', text: 'entry v1' },
      { documentUri: 'file:///bookshop/bookshop.dsl', text: 'dependency v1' },
    ];
    let roots = ['file:///company', 'file:///bookshop'];
    const session = new PreviewSession({
      documentUri: 'file:///company/main.kontur',
      readDocuments: () => documents,
      allowedRoots: () => roots,
      createService: () => calls.client,
      post: () => {},
      clock,
    });

    session.start();
    documents = [documents[0], { ...documents[1], text: 'dependency v2' }];
    roots = ['file:///company'];
    session.documentChanged('file:///bookshop/bookshop.dsl');
    assert.equal(calls.requests[0].request.documents[1].text, 'dependency v1');
    assert.deepEqual(calls.requests[0].request.allowedRoots, ['file:///company', 'file:///bookshop']);
    clock.advance(200);
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();
    assert.equal(calls.requests[1].request.documents[1].text, 'dependency v2');
    assert.deepEqual(calls.requests[1].request.allowedRoots, ['file:///company']);
    await session.dispose();
  });

  it('recompiles on trusted-root removal and addition without a document edit', async () => {
    const calls = deferredClient();
    let roots = ['file:///company', 'file:///bookshop'];
    const session = new PreviewSession({
      documentUri: 'file:///company/main.dsl',
      readDocuments: () => [{ documentUri: 'file:///company/main.dsl', text: 'unchanged entry' }],
      allowedRoots: () => roots,
      createService: () => calls.client,
      post: () => {},
    });

    session.start();
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();
    roots = ['file:///company'];
    session.refresh();
    assert.deepEqual(calls.requests[1].request.allowedRoots, roots);
    calls.requests[1].resolve(responseFor(calls.requests[1].request));
    await settle();
    roots = ['file:///company', 'file:///bookshop'];
    session.refresh();
    assert.deepEqual(calls.requests[2].request.allowedRoots, roots);
    await session.dispose();
  });

  it('rechecks a newly opened dependency while its import is being discovered', async () => {
    const clock = new FakeClock();
    const calls = deferredClient();
    const entryUri = 'file:///company/main.dsl';
    const dependencyUri = 'file:///bookshop/bookshop.dsl';
    let documents = [{ documentUri: entryUri, text: 'entry v1' }];
    const session = new PreviewSession({
      documentUri: entryUri,
      readDocuments: () => documents,
      allowedRoots: () => ['file:///company', 'file:///bookshop'],
      createService: () => calls.client,
      post: () => {},
      clock,
    });

    session.start();
    calls.requests[0].resolve(responseFor(calls.requests[0].request));
    await settle();

    documents = [{ documentUri: entryUri, text: 'entry imports Bookshop' }];
    session.documentChanged(entryUri);
    clock.advance(200);
    documents = [...documents, { documentUri: dependencyUri, text: 'unsaved Bookshop' }];
    session.documentAvailabilityChanged(dependencyUri);
    calls.requests[1].resolve(responseFor(calls.requests[1].request));
    await settle();
    clock.advance(200);

    assert.equal(calls.requests.length, 3, 'opening a newly discovered file must supersede the in-flight snapshot');
    assert.deepEqual(calls.requests[2].request.documents, documents);
    await session.dispose();
  });

  it('ignores a stale failure and suppresses callbacks after disposal', async () => {
    const clock = new FakeClock();
    const posts: PreviewSessionMessage[] = [];
    const calls = deferredClient();
    const session = new PreviewSession({
      documentUri: 'file:///bound.dsl',
      readDocuments: () => [{ documentUri: 'file:///bound.dsl', text: 'latest' }],
      allowedRoots: () => [],
      createService: () => calls.client,
      post: (message) => posts.push(message),
      clock,
    });
    session.start();
    session.documentChanged('file:///bound.dsl');
    calls.requests[0].reject(new Error('old child failure'));
    await settle();
    assert.equal(posts.some((message) => message.type === 'host-error'), false);

    const disposedCalls = deferredClient();
    const disposedPosts: PreviewSessionMessage[] = [];
    const disposedSession = new PreviewSession({
      documentUri: 'file:///disposed.dsl',
      readDocuments: () => [{ documentUri: 'file:///disposed.dsl', text: 'source' }],
      allowedRoots: () => [],
      createService: () => disposedCalls.client,
      post: (message) => disposedPosts.push(message),
      clock: new FakeClock(),
    });
    disposedSession.start();
    await disposedSession.dispose();
    disposedCalls.requests[0].resolve(responseFor(disposedCalls.requests[0].request));
    await settle();
    assert.equal(disposedPosts.some((message) => message.type === 'result' || message.type === 'host-error'), false);
    await session.dispose();
  });

  it('restarts the failed service only after an explicit retry and compiles the current text', async () => {
    const posts: PreviewSessionMessage[] = [];
    const failed = deferredClient();
    const replacement = deferredClient();
    let text = 'initial';
    let serviceNumber = 0;
    const session = new PreviewSession({
      documentUri: 'file:///bound.dsl',
      readDocuments: () => [{ documentUri: 'file:///bound.dsl', text }],
      allowedRoots: () => [],
      createService: () => (++serviceNumber === 1 ? failed.client : replacement.client),
      post: (message) => posts.push(message),
      clock: new FakeClock(),
    });
    session.start();
    failed.requests[0].reject(new Error('service stopped'));
    await settle();
    assert.equal(posts.at(-1)?.type, 'host-error');
    text = 'latest unsaved text';
    session.retry();
    assert.equal(replacement.requests[0].request.documents[0].text, 'latest unsaved text');
    assert.equal(replacement.requests[0].request.revision, 2);
    replacement.requests[0].resolve(responseFor(replacement.requests[0].request));
    await settle();
    assert.equal(posts.at(-1)?.type, 'result');
    await session.dispose();
  });
});

class FakeClock {
  private now = 0;
  private nextId = 0;
  private readonly timers = new Map<number, { at: number; callback: () => void }>();

  setTimeout = (callback: () => void, delay: number): number => {
    const id = ++this.nextId;
    this.timers.set(id, { at: this.now + delay, callback });
    return id;
  };

  clearTimeout = (handle: unknown): void => { this.timers.delete(handle as number); };

  advance(milliseconds: number): void {
    this.now += milliseconds;
    for (const [id, timer] of [...this.timers]) {
      if (timer.at > this.now) continue;
      this.timers.delete(id);
      timer.callback();
    }
  }
}

async function settle(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<T>((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return { promise, resolve, reject };
}

function deferredClient() {
  const requests: { request: import('../serviceProcess').PreviewRequest;
    resolve(response: import('../../../preview/src/serviceContract').PreviewServiceResponse): void;
    reject(error: Error): void }[] = [];
  const client: PreviewServiceClient = {
    request(request) {
      const operation = deferred<import('../../../preview/src/serviceContract').PreviewServiceResponse>();
      requests.push({ request, resolve: operation.resolve, reject: operation.reject });
      return operation.promise;
    },
    async dispose() {},
  };
  return { client, requests };
}

function responseFor(request: import('../serviceProcess').PreviewRequest) {
  return {
    schemaVersion: 3 as const,
    revision: request.revision,
    entryUri: request.entryUri,
    dependencies: [{ documentUri: request.entryUri, state: 'loaded' as const, sourceId: 'main.dsl' }],
    result: {
      schemaVersion: 1 as const,
      status: 'error' as const,
      diagnostics: [{ code: 'syntax', severity: 'error' as const, message: request.documents[0].text, location: null }],
    },
  };
}
