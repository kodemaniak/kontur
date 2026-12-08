import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { beforeAll, describe, expect, it } from 'vitest';
import { parsePreviewJson, type PreviewResult } from '../src/contract';
import { parsePreviewResponse } from '../src/serviceContract';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../../..');
const actualSourceUri = pathToFileURL(resolve(root, 'examples/orders-payments/workspace.dsl')).toString();
const actualDependencies = [{ documentUri: actualSourceUri, state: 'loaded' as const, sourceId: 'workspace.dsl' }];
let actualRustOutput = '';
let actual!: Extract<PreviewResult, { schemaVersion: 1 }>;

beforeAll(() => {
  const dsl = resolve(root, 'examples/orders-payments/workspace.dsl');
  actualRustOutput = execFileSync('cargo', [
    'run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'view', dsl, '--view', 'orders-payments',
  ], { cwd: root, encoding: 'utf8' });
  actual = parsePreviewJson(actualRustOutput) as Extract<PreviewResult, { schemaVersion: 1 }>;
});

function mutateView(change: (view: Record<string, unknown>) => void): string {
  const value = JSON.parse(actualRustOutput) as { view: Record<string, unknown> };
  change(value.view);
  return JSON.stringify(value);
}

describe('Rust CLI transport contract', () => {
  it('accepts actual Rust output and preserves the projected view', () => {
    expect(actual.status).toBe('ok');
    if (actual.status !== 'ok') throw new Error('expected a successful view');
    expect(actual.schemaVersion).toBe(1);
    expect(actual.view.elements).toHaveLength(7);
    expect(actual.view.boundaries).toHaveLength(3);
    expect(actual.view.relationships).toHaveLength(9);
    expect(actual.view.elements.filter((element) => element.kind === 'container' && element.tags.includes('Database'))).toHaveLength(2);
  });

  it('accepts the actual Rust preview-service envelope and preserves identities and source locations', () => {
    const dslPath = resolve(root, 'examples/orders-payments/workspace.dsl');
    const documentUri = pathToFileURL(dslPath).toString();
    const request = {
      schemaVersion: 3, revision: 17, entryUri: documentUri,
      documents: [{ documentUri, text: readFileSync(dslPath, 'utf8') }], allowedRoots: [], selection: null,
    };
    const output = execFileSync('cargo', [
      'run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service',
    ], { cwd: root, encoding: 'utf8', input: `${JSON.stringify(request)}\n` });
    const response = parsePreviewResponse(output, { revision: request.revision, entryUri: documentUri });

    expect(response.revision).toBe(17);
    expect(response.entryUri).toBe(documentUri);
    expect(response.result.status).toBe('ok');
    if (response.result.schemaVersion === 5 || response.result.status !== 'ok' || actual.status !== 'ok') throw new Error('expected a successful view');
    expect(response.result.view.elements.map(({ id }) => id)).toEqual(actual.view.elements.map(({ id }) => id));
    expect(response.result.view.relationships.map(({ id }) => id)).toEqual(actual.view.relationships.map(({ id }) => id));
    expect(response.result.view.relationships[0].source?.file).toBe(dslPath);
    expect(response.result.view.relationships[0].source?.line).toBe(26);
  });

  it('accepts actual Rust composed ownership and rejects unknown workspace ownership', () => {
    const entry = resolve(root, 'examples/external-workspaces/company/company.dsl');
    const bookshop = resolve(root, 'examples/external-workspaces/bookshop');
    const entryUri = pathToFileURL(entry).toString();
    const request = {
      schemaVersion: 3, revision: 23, entryUri,
      documents: [{ documentUri: entryUri, text: readFileSync(entry, 'utf8') }],
      allowedRoots: [pathToFileURL(bookshop).toString()], selection: null,
    };
    const output = execFileSync('cargo', [
      'run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service',
    ], { cwd: root, encoding: 'utf8', input: `${JSON.stringify(request)}\n` });
    const response = parsePreviewResponse(output, { revision: request.revision, entryUri });
    expect(response.result.schemaVersion).toBe(4);
    expect(response.result.status).toBe('ok');
    if (response.result.schemaVersion !== 4 || response.result.status !== 'ok') throw new Error('expected composed result');
    expect(response.result.workspaces.length).toBeGreaterThan(1);
    expect(response.result.imports).toEqual([
      { workspaceId: '../bookshop/bookshop.dsl', alias: 'bs' },
      { workspaceId: '../bookshop/platform.dsl', alias: 'platform' },
    ]);
    const orders = response.result.view.elements.find((element) => element.id === '../bookshop/bookshop.dsl#orders');
    expect(orders?.source?.file).toBe(resolve(root, 'examples/external-workspaces/bookshop/bookshop.dsl'));
    expect(orders?.source?.line).toBe(8);
    expect(response.dependencies.some(({ state, sourceId }) => state === 'loaded' && sourceId !== null)).toBe(true);

    const invalid = JSON.parse(output) as { result: { view: { elements: { workspaceId: string }[] } } };
    invalid.result.view.elements[0].workspaceId = 'not-a-workspace';
    expect(() => parsePreviewResponse(JSON.stringify(invalid), { revision: request.revision, entryUri })).toThrow(/workspace/i);

    const invalidAlias = JSON.parse(output) as { result: { imports: { workspaceId: string; alias: string }[] } };
    invalidAlias.result.imports[0].alias = '';
    expect(() => parsePreviewResponse(JSON.stringify(invalidAlias), { revision: request.revision, entryUri })).toThrow(/alias/i);

    const missingAliasTarget = JSON.parse(output) as { result: { imports: { workspaceId: string; alias: string }[] } };
    missingAliasTarget.result.imports[0].workspaceId = 'not-a-workspace';
    expect(() => parsePreviewResponse(JSON.stringify(missingAliasTarget), { revision: request.revision, entryUri })).toThrow(/workspace/i);

    const oldSchema = JSON.parse(output) as { result: Record<string, unknown> };
    oldSchema.result.schemaVersion = 3;
    expect(() => parsePreviewResponse(JSON.stringify(oldSchema), { revision: request.revision, entryUri })).toThrow(/version/i);
  });

  it('validates expanded identities, selection, correlations, and claim evidence from Rust', () => {
    const entry = resolve(root, 'examples/migration/company.kontur');
    const fixtureRoot = resolve(root, 'examples/migration');
    const entryUri = pathToFileURL(entry).toString();
    const request = {
      schemaVersion: 3, revision: 31, entryUri, documents: [],
      allowedRoots: [pathToFileURL(fixtureRoot).toString()], selection: null,
    };
    const output = execFileSync('cargo', [
      'run', '--locked', '--quiet', '-p', 'kontur-cli', '--', 'preview-service',
    ], { cwd: root, encoding: 'utf8', input: `${JSON.stringify(request)}\n` });
    const response = parsePreviewResponse(output, { revision: request.revision, entryUri });
    expect(response.result.schemaVersion).toBe(5);
    if (response.result.schemaVersion !== 5 || response.result.status !== 'ok') throw new Error('expected expanded result');
    expect(response.result.selection.viewKey).toBe('Company landscape');
    expect(() => parsePreviewResponse(output, {
      revision: 31, entryUri, selection: { viewKey: 'Ownership', parameters: {} },
    })).toThrow(/selection/i);
    const raw = JSON.parse(output) as Record<string, any>;
    const invalidIdentity = structuredClone(raw);
    invalidIdentity.result.projection.correlationGroups[0].members[0].id = 'forged#system';
    expect(() => parsePreviewResponse(JSON.stringify(invalidIdentity), { revision: 31, entryUri })).toThrow(/identity/i);
    const invalidEvidence = structuredClone(raw);
    invalidEvidence.result.claims.correlations[0].description.variants[0].evidence[0].location = null;
    expect(() => parsePreviewResponse(JSON.stringify(invalidEvidence), { revision: 31, entryUri })).toThrow(/evidence|location/i);
    const invalidSelection = structuredClone(raw);
    invalidSelection.result.selection.parameters.environment = 'unknown#environment';
    expect(() => parsePreviewResponse(JSON.stringify(invalidSelection), { revision: 31, entryUri })).toThrow(/identity/i);
    const invalidProjection = structuredClone(raw);
    invalidProjection.result.projection.relationships[0].targetId = 'forged#target';
    expect(() => parsePreviewResponse(JSON.stringify(invalidProjection), { revision: 31, entryUri })).toThrow(/identity|endpoint/i);
  });

  it('rejects malformed JSON, incompatible versions, and mixed success/error fields', () => {
    expect(() => parsePreviewJson('{')).toThrow(/JSON/i);
    expect(() => parsePreviewJson(JSON.stringify({ ...actual, schemaVersion: 2 }))).toThrow(/version/i);
    expect(() => parsePreviewJson(JSON.stringify({ ...actual, diagnostics: [] }))).toThrow(/shape/i);
  });

  it('rejects duplicate IDs, missing boundaries, and relationships with omitted endpoints', () => {
    const duplicate = mutateView((view) => {
      const elements = view.elements as { id: string }[];
      elements[1].id = elements[0].id;
    });
    expect(() => parsePreviewJson(duplicate)).toThrow(/duplicate.*id/i);

    const missingBoundary = mutateView((view) => {
      const elements = view.elements as { kind: string; parentId: string | null }[];
      const container = elements.find((element) => element.kind === 'container')!;
      container.parentId = 'absent-system';
    });
    expect(() => parsePreviewJson(missingBoundary)).toThrow(/parent|boundary/i);

    const missingEndpoint = mutateView((view) => {
      const relationships = view.relationships as { sourceId: string }[];
      relationships[0].sourceId = 'omitted-element';
    });
    expect(() => parsePreviewJson(missingEndpoint)).toThrow(/endpoint/i);
  });

  it('accepts a well-shaped diagnostic result without a partial view', () => {
    const error = { schemaVersion: 1, status: 'error', diagnostics: [{
      code: 'syntax', severity: 'error', message: 'Unexpected token', location: {
        file: 'x.dsl', line: 1, column: 1, endLine: 1, endColumn: 2,
      },
    }] };
    expect(parsePreviewJson(JSON.stringify(error))).toEqual(error);
  });

  it('accepts a correlated service response and rejects a mismatched revision', () => {
    const expected = { revision: 7, entryUri: 'file:///workspace.dsl' };
    const response = { schemaVersion: 3, ...expected, result: actual, dependencies: actualDependencies };
    expect(parsePreviewResponse(JSON.stringify(response), expected)).toEqual(response);
    expect(() => parsePreviewResponse(
      JSON.stringify({ ...response, revision: 8 }), expected,
    )).toThrow(/revision|correlat/i);
  });

  it('rejects a service response for a different document URI', () => {
    const expected = { revision: 7, entryUri: 'file:///workspace.dsl' };
    const response = { schemaVersion: 3, ...expected, result: actual, dependencies: actualDependencies };
    expect(() => parsePreviewResponse(
      JSON.stringify({ ...response, entryUri: 'file:///other.dsl' }), expected,
    )).toThrow(/URI|document|correlat/i);
  });

  it('rejects a corrupted nested preview result', () => {
    const expected = { revision: 7, entryUri: 'file:///workspace.dsl' };
    const response = { schemaVersion: 3, ...expected, result: actual, dependencies: actualDependencies };
    expect(() => parsePreviewResponse(
      JSON.stringify({ ...response, result: { schemaVersion: 1, status: 'ok', view: {} } }), expected,
    )).toThrow(/result|view|shape/i);
  });
});
