import { expandedResultLocations, parsePreviewJson, type PreviewResult } from './contract';

export type PreviewServiceResponse = {
  schemaVersion: 3;
  revision: number;
  entryUri: string;
  result: PreviewResult;
  dependencies: { documentUri: string; state: 'loaded' | 'missing' | 'unreadable'; sourceId: string | null }[];
};

export function parsePreviewResponse(
  text: string,
  expected: {
    revision: number;
    entryUri: string;
    selection?: { viewKey: string; parameters: Record<string, string> } | null;
  },
): PreviewServiceResponse {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    throw new TypeError(`Invalid service response JSON: ${error instanceof Error ? error.message : String(error)}`);
  }
  if (typeof value !== 'object' || value === null || Array.isArray(value)) {
    throw new TypeError('Service response must be an object.');
  }

  const envelope = value as Record<string, unknown>;
  const keys = ['schemaVersion', 'revision', 'entryUri', 'result', 'dependencies'];
  if (Object.keys(envelope).length !== keys.length || keys.some((key) => !(key in envelope))) {
    throw new TypeError('Invalid service response shape.');
  }
  if (envelope.schemaVersion !== 3) throw new TypeError('Unsupported service protocol version.');
  if (typeof envelope.revision !== 'number' || !Number.isSafeInteger(envelope.revision) || envelope.revision < 1) {
    throw new TypeError('Service response revision must be a positive safe integer.');
  }
  if (typeof envelope.entryUri !== 'string' || envelope.entryUri.length === 0 || envelope.entryUri.length > 16 * 1024) {
    throw new TypeError('Service response entry URI must be nonempty.');
  }
  localFileUriPath(envelope.entryUri);
  if (envelope.revision !== expected.revision) {
    throw new TypeError('Service response revision does not match the request.');
  }
  if (envelope.entryUri !== expected.entryUri) {
    throw new TypeError('Service response entry URI does not match the request.');
  }
  if (!Array.isArray(envelope.dependencies) || envelope.dependencies.length > 256) throw new TypeError('Invalid dependency list.');
  const seen = new Set<string>();
  const sourceIds = new Set<string>();
  const loadedPaths = new Set<string>();
  for (const value of envelope.dependencies) {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) throw new TypeError('Dependency must be an object.');
    const dependency = value as Record<string, unknown>;
    if (Object.keys(dependency).length !== 3 || !['documentUri', 'state', 'sourceId'].every((key) => key in dependency)) {
      throw new TypeError('Invalid dependency shape.');
    }
    if (typeof dependency.documentUri !== 'string' || dependency.documentUri.length > 16 * 1024
      || seen.has(dependency.documentUri)) {
      throw new TypeError('Invalid or duplicate dependency URI.');
    }
    const filePath = localFileUriPath(dependency.documentUri);
    if (!['loaded', 'missing', 'unreadable'].includes(String(dependency.state))) throw new TypeError('Invalid dependency state.');
    if (dependency.state === 'loaded'
      ? typeof dependency.sourceId !== 'string' || dependency.sourceId.length === 0 || sourceIds.has(dependency.sourceId)
      : dependency.sourceId !== null) {
      throw new TypeError('Dependency sourceId does not match its state.');
    }
    if (dependency.state === 'loaded') {
      sourceIds.add(dependency.sourceId as string);
      if (loadedPaths.has(filePath)) throw new TypeError('Duplicate loaded dependency path.');
      loadedPaths.add(filePath);
    }
    seen.add(dependency.documentUri);
  }

  const result = parsePreviewJson(JSON.stringify(envelope.result));
  if (expected.selection && result.schemaVersion === 5
    && (result.selection.viewKey !== expected.selection.viewKey
      || Object.entries(expected.selection.parameters).some(([key, parameter]) =>
        result.selection.parameters[key as 'environment' | 'stage'] !== parameter))) {
    throw new TypeError('Service response selection does not match the request.');
  }
  const locations = expandedResultLocations(result);
  for (const location of locations) {
    if (location && !loadedPaths.has(location.file)) {
      throw new TypeError('Preview source location has no loaded dependency mapping.');
    }
  }

  return {
    schemaVersion: 3,
    revision: envelope.revision,
    entryUri: envelope.entryUri,
    result,
    dependencies: envelope.dependencies as PreviewServiceResponse['dependencies'],
  };
}

function localFileUriPath(uri: string): string {
  if (!uri.startsWith('file://') || uri.includes('?') || uri.includes('#')) {
    throw new TypeError('Dependency URI must be a local file URI without query or fragment.');
  }
  let url: URL;
  try {
    url = new URL(uri);
  } catch {
    throw new TypeError('Invalid dependency URI.');
  }
  if (url.protocol !== 'file:' || (url.hostname !== '' && url.hostname !== 'localhost') || !url.pathname.startsWith('/')) {
    throw new TypeError('Dependency URI must identify a local absolute path.');
  }
  try {
    return decodeURIComponent(url.pathname);
  } catch {
    throw new TypeError('Dependency URI has invalid escaping.');
  }
}
