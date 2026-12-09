export type LocationDto = { file: string; line: number; column: number; endLine: number; endColumn: number };
export type ElementDto = {
  id: string; kind: 'person' | 'container'; name: string; description: string | null;
  technology: string | null; tags: string[]; parentId: string | null; source: LocationDto | null;
};
export type BoundaryDto = { id: string; name: string; description: string | null; source: LocationDto | null };
export type RelationshipDto = {
  id: string; sourceId: string; targetId: string; label: string;
  technology: string | null; source: LocationDto | null;
};
export type ResolvedViewDto = {
  key: string; scopeId: string; elements: ElementDto[]; boundaries: BoundaryDto[];
  relationships: RelationshipDto[]; layoutDirection: 'lr' | null;
};
export type ComposedViewDto = Omit<ResolvedViewDto, 'elements' | 'boundaries' | 'relationships'> & {
  elements: (ElementDto & { workspaceId: string })[];
  boundaries: (BoundaryDto & { workspaceId: string })[];
  relationships: (RelationshipDto & { workspaceId: string })[];
};
export type WorkspaceDto = { id: string; name: string };
export type WorkspaceImportDto = { workspaceId: string; alias: string };
export type ExpandedViewDescriptorDto = {
  key: string; kind: string; scopeId: string | null;
  environmentChoices: { id: string; name: string }[]; stageChoices: string[]; source: LocationDto | null;
};
export type ArchitectureProjectionDto = {
  key: string;
  kind: string;
  scopeId: string | null;
  environmentId: string | null;
  stage: string | null;
  elements: {
    workspaceId: string; id: string; kind: string; name: string;
    parentId: string | null; definitionId: string | null; definitionSource: LocationDto | null;
    definitionReference: LocationDto | null; source: LocationDto | null;
    nameSource: LocationDto | null; properties: { name: string; values: { value: string; kind: string; source: LocationDto | null }[] }[];
  }[];
  boundaries: { workspaceId: string; id: string; sourceId: string; members: string[]; name: string; source: LocationDto | null; assertionSource: LocationDto | null }[];
  relationships: {
    workspaceId: string | null; id: string | null; sourceId: string; targetId: string;
    originalSourceId: string; originalTargetId: string; kind: string; description: string | null;
    derived: boolean; evidence: LocationDto[]; source: LocationDto | null;
  }[];
  correlationGroups: { id: string; members: { id: string; source: LocationDto | null }[]; assertionSource: LocationDto | null }[];
};
export type ClaimEvidenceDto = { sourceId: string; location: LocationDto };
export type SingularClaimDto = {
  status: 'agreement' | 'conflict';
  variants: { value: string; evidence: ClaimEvidenceDto[] }[];
};
export type ReconciledCorrelationDto = {
  id: string; label: string; members: string[];
  name: SingularClaimDto; description: SingularClaimDto;
  responsibilities: { role: string; assigneeId: string; evidence: ClaimEvidenceDto[] }[];
  stages: { value: string; evidence: LocationDto[] }[];
  tags: { value: string; evidence: LocationDto[] }[];
};

export const claimEvidenceTargetId = (
  groupId: string,
  field: string,
  variantIndex: number,
  evidenceIndex: number,
): string => `claim-evidence:${groupId}:${field}:${variantIndex}:${evidenceIndex}`;
export const relationshipEvidenceTargetId = (relationshipIndex: number, evidenceIndex: number): string =>
  `relationship-evidence:${relationshipIndex}:${evidenceIndex}`;
export const definitionTargetId = (elementId: string): string => `definition:${elementId}`;
export const definitionReferenceTargetId = (elementId: string): string => `definition-reference:${elementId}`;
type ExpandedResultBase = {
  schemaVersion: 5; views: ExpandedViewDescriptorDto[];
  selection: { viewKey: string; parameters: { environment: string | null; stage: string | null } };
  mainWorkspaceId: string;
  workspaces: WorkspaceDto[]; imports: WorkspaceImportDto[];
};
export type ExpandedPreviewResult =
  | (ExpandedResultBase & { status: 'ok'; projection: ArchitectureProjectionDto; claims: { correlations: ReconciledCorrelationDto[] }; diagnostics: null })
  | (ExpandedResultBase & { status: 'error'; projection: null; claims: null; diagnostics: DiagnosticDto[] });
export type DiagnosticDto = {
  code: string; severity: 'error' | 'warning'; message: string;
  location: LocationDto | null; related?: { message: string; location: LocationDto | null }[];
};
export type PreviewResult =
  | { schemaVersion: 1; status: 'ok'; view: ResolvedViewDto }
  | { schemaVersion: 1; status: 'error'; diagnostics: DiagnosticDto[] }
  | { schemaVersion: 4; status: 'ok'; mainWorkspaceId: string; workspaces: WorkspaceDto[]; imports: WorkspaceImportDto[]; view: ComposedViewDto }
  | { schemaVersion: 4; status: 'error'; diagnostics: DiagnosticDto[] }
  | ExpandedPreviewResult;

const diagnosticCodes = new Set([
  'syntax', 'unsupported-feature', 'duplicate-identifier', 'unknown-reference',
  'semantic', 'view-not-found', 'composition', 'host', 'transport',
]);

export function parsePreviewJson(text: string): PreviewResult {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    throw new TypeError(`Invalid JSON: ${error instanceof Error ? error.message : String(error)}`);
  }
  return validateResult(value);
}

function validateResult(value: unknown): PreviewResult {
  const result = record(value, 'result');
  assertInteger(result.schemaVersion, 'schemaVersion');
  if (result.schemaVersion !== 1 && result.schemaVersion !== 4 && result.schemaVersion !== 5) throw new TypeError('Unsupported preview schema version.');

  if (result.schemaVersion === 5) {
    validateExpandedResult(result);
    return result as PreviewResult;
  }

  if (result.status === 'error') {
    exactKeys(result, ['schemaVersion', 'status', 'diagnostics']);
    if (!Array.isArray(result.diagnostics) || result.diagnostics.length === 0) {
      throw new TypeError('Error result must contain diagnostics and no view.');
    }
    result.diagnostics.forEach(validateDiagnostic);
    return result as PreviewResult;
  }
  if (result.status !== 'ok') throw new TypeError('Result status must be "ok" or "error".');
  if (result.schemaVersion === 1) {
    exactKeys(result, ['schemaVersion', 'status', 'view']);
    validateView(result.view, false);
  } else {
    exactKeys(result, ['schemaVersion', 'status', 'mainWorkspaceId', 'workspaces', 'imports', 'view']);
    const mainId = assertString(result.mainWorkspaceId, 'mainWorkspaceId');
    if (!Array.isArray(result.workspaces) || result.workspaces.length === 0) throw new TypeError('Composed result must include workspaces.');
    const workspaceIds = new Set<string>();
    for (const value of result.workspaces) {
      const workspace = record(value, 'workspace');
      exactKeys(workspace, ['id', 'name']);
      const id = assertString(workspace.id, 'workspace.id');
      assertString(workspace.name, 'workspace.name');
      if (workspaceIds.has(id)) throw new TypeError(`Duplicate workspace ID: ${id}`);
      workspaceIds.add(id);
    }
    if (!workspaceIds.has(mainId)) throw new TypeError('mainWorkspaceId is absent from workspaces.');
    if (!Array.isArray(result.imports)) throw new TypeError('Composed result must include imports.');
    const aliases = new Set<string>();
    for (const value of result.imports) {
      const imported = record(value, 'import');
      exactKeys(imported, ['workspaceId', 'alias']);
      validateWorkspaceId(imported.workspaceId, workspaceIds);
      const alias = assertString(imported.alias, 'import.alias');
      if (aliases.has(alias)) throw new TypeError(`Duplicate import alias: ${alias}`);
      aliases.add(alias);
    }
    validateView(result.view, true, workspaceIds);
  }
  return result as PreviewResult;
}

export function expandedResultLocations(result: PreviewResult): LocationDto[] {
  if (result.schemaVersion !== 5) return result.status === 'ok'
    ? [...result.view.elements, ...result.view.boundaries, ...result.view.relationships].map((item) => item.source).filter(isLocation)
    : result.diagnostics.flatMap((diagnostic) => [diagnostic.location, ...(diagnostic.related ?? []).map((related) => related.location)]).filter(isLocation);
  const locations: LocationDto[] = [];
  const visit = (value: unknown): void => {
    if (Array.isArray(value)) { value.forEach(visit); return; }
    if (typeof value !== 'object' || value === null) return;
    const item = value as Record<string, unknown>;
    if (['file', 'line', 'column', 'endLine', 'endColumn'].every((key) => key in item)) {
      locations.push(item as unknown as LocationDto);
      return;
    }
    Object.values(item).forEach(visit);
  };
  visit(result);
  return locations;
}

function validateExpandedResult(result: Record<string, unknown>): void {
  exactKeys(result, ['schemaVersion', 'status', 'views', 'selection', 'projection', 'claims', 'diagnostics', 'mainWorkspaceId', 'workspaces', 'imports']);
  if (result.status !== 'ok' && result.status !== 'error') throw new TypeError('Invalid expanded result status.');
  const mainWorkspaceId = result.mainWorkspaceId;
  if (typeof mainWorkspaceId !== 'string') throw new TypeError('mainWorkspaceId must be a string.');
  if (!Array.isArray(result.workspaces) || !Array.isArray(result.imports) || !Array.isArray(result.views)) throw new TypeError('Expanded result requires views, workspaces, and imports.');
  const workspaceIds = new Set<string>();
  for (const value of result.workspaces) {
    const workspace = record(value, 'workspace'); exactKeys(workspace, ['id', 'name']);
    const id = assertString(workspace.id, 'workspace.id'); assertString(workspace.name, 'workspace.name');
    if (workspaceIds.has(id)) throw new TypeError('Duplicate workspace identity.'); workspaceIds.add(id);
  }
  if (result.status === 'ok' && (!mainWorkspaceId || !workspaceIds.has(mainWorkspaceId))) throw new TypeError('Main workspace identity is not declared.');
  const identity = (value: unknown, label: string): string => {
    const id = assertString(value, label); const split = id.indexOf('#');
    if (split < 1 || split === id.length - 1 || !workspaceIds.has(id.slice(0, split))) throw new TypeError(`${label} is not a qualified workspace identity.`);
    return id;
  };
  const location = (value: unknown, label: string): void => validateNullableLocation(value, label);
  for (const value of result.imports) {
    const item = record(value, 'import'); exactKeys(item, ['workspaceId', 'alias']);
    if (!workspaceIds.has(assertString(item.workspaceId, 'import.workspaceId'))) throw new TypeError('Import targets an unknown workspace.');
    assertString(item.alias, 'import.alias');
  }
  const viewKinds = new Set(['landscape', 'containers', 'components', 'apis', 'ownership', 'deployment', 'platformCapabilities', 'technicalDependencies']);
  const viewKeys = new Set<string>();
  for (const value of result.views) {
    const view = record(value, 'view descriptor'); exactKeys(view, ['key', 'kind', 'scopeId', 'environmentChoices', 'stageChoices', 'source']);
    const key = assertString(view.key, 'view.key'); if (viewKeys.has(key)) throw new TypeError('Duplicate view selection key.'); viewKeys.add(key);
    if (!viewKinds.has(assertString(view.kind, 'view.kind'))) throw new TypeError('Unknown architecture view kind.');
    if (view.scopeId !== null) identity(view.scopeId, 'view.scopeId');
    if (!Array.isArray(view.environmentChoices) || !Array.isArray(view.stageChoices)) throw new TypeError('Invalid view parameter choices.');
    view.environmentChoices.forEach((choice) => { const item = record(choice, 'environment choice'); exactKeys(item, ['id', 'name']); identity(item.id, 'environment.id'); assertString(item.name, 'environment.name'); });
    view.stageChoices.forEach((stage) => assertString(stage, 'stage choice'));
    location(view.source, 'view.source');
  }
  const selection = record(result.selection, 'selection'); exactKeys(selection, ['viewKey', 'parameters']);
  const selectedKey = result.status === 'error' && selection.viewKey === '' ? '' : assertString(selection.viewKey, 'selection.viewKey');
  const params = record(selection.parameters, 'selection.parameters'); exactKeys(params, ['environment', 'stage']);
  if (params.environment !== null) identity(params.environment, 'selection.environment');
  assertNullableString(params.stage, 'selection.stage');
  if (result.status === 'error') {
    if (result.projection !== null || result.claims !== null || !Array.isArray(result.diagnostics) || result.diagnostics.length === 0) throw new TypeError('Expanded error result must contain diagnostics only.');
    result.diagnostics.forEach(validateDiagnostic);
    return;
  }
  if (!viewKeys.has(selectedKey) || result.diagnostics !== null || result.projection === null || result.claims === null) throw new TypeError('Expanded success result has inconsistent selection or result fields.');
  const projection = record(result.projection, 'projection');
  exactKeys(projection, ['key', 'kind', 'scopeId', 'environmentId', 'stage', 'elements', 'boundaries', 'relationships', 'correlationGroups']);
  if (projection.key !== selectedKey || !viewKinds.has(assertString(projection.kind, 'projection.kind'))) throw new TypeError('Projection does not match the selected view.');
  for (const name of ['scopeId', 'environmentId']) if (projection[name] !== null) identity(projection[name], `projection.${name}`);
  assertNullableString(projection.stage, 'projection.stage');
  if (!Array.isArray(projection.elements) || !Array.isArray(projection.boundaries) || !Array.isArray(projection.relationships) || !Array.isArray(projection.correlationGroups)) throw new TypeError('Projection collections must be arrays.');
  const elementIds = new Set<string>();
  for (const value of projection.elements) {
    const item = record(value, 'projected element'); exactKeys(item, ['workspaceId', 'id', 'kind', 'name', 'parentId', 'definitionId', 'definitionSource', 'definitionReference', 'source', 'nameSource', 'properties']);
    if (!workspaceIds.has(assertString(item.workspaceId, 'element.workspaceId'))) throw new TypeError('Element has an unknown workspace identity.');
    const id = identity(item.id, 'element.id'); if (id.slice(0, id.indexOf('#')) !== item.workspaceId) throw new TypeError('Element identity does not belong to its workspace.');
    if (elementIds.has(id)) throw new TypeError('Duplicate projected element identity.'); elementIds.add(id);
    const kinds = new Set(['softwareSystem', 'organization', 'team', 'person', 'actor', 'platform', 'container', 'service', 'datastore', 'component', 'api', 'businessProcess', 'deploymentEnvironment', 'deploymentNode', 'infrastructureNode', 'containerInstance', 'softwareSystemInstance', 'capability', 'environment', 'topic']);
    if (!kinds.has(assertString(item.kind, 'element.kind'))) throw new TypeError('Unknown projected element kind.');
    assertString(item.name, 'element.name');
    for (const key of ['parentId', 'definitionId']) if (item[key] !== null) identity(item[key], `element.${key}`);
    location(item.definitionSource, 'element.definitionSource'); location(item.source, 'element.source'); location(item.nameSource, 'element.nameSource');
    location(item.definitionReference, 'element.definitionReference');
    if (item.definitionId === null
      ? item.definitionSource !== null || item.definitionReference !== null
      : item.definitionSource === null || item.definitionReference === null) {
      throw new TypeError('Definition identity and both source locations must be supplied together.');
    }
    if (!Array.isArray(item.properties)) throw new TypeError('Element properties must be an array.');
    for (const propertyValue of item.properties) {
      const property = record(propertyValue, 'property'); exactKeys(property, ['name', 'values']); assertString(property.name, 'property.name');
      if (!Array.isArray(property.values)) throw new TypeError('Property values must be an array.');
      for (const valueRecord of property.values) { const entry = record(valueRecord, 'property value'); exactKeys(entry, ['value', 'kind', 'source']); assertString(entry.value, 'property.value'); if (entry.kind !== 'string' && entry.kind !== 'identifier') throw new TypeError('Invalid metadata value kind.'); location(entry.source, 'property.source'); }
    }
  }
  const correlations = new Set<string>();
  for (const value of projection.correlationGroups) {
    const group = record(value, 'correlation'); exactKeys(group, ['id', 'members', 'assertionSource']); const id = identity(group.id, 'correlation.id');
    if (correlations.has(id)) throw new TypeError('Duplicate correlation identity.'); correlations.add(id);
    if (!Array.isArray(group.members) || group.members.length < 2) throw new TypeError('Correlation requires multiple members.');
    for (const memberValue of group.members) { const member = record(memberValue, 'correlation member'); exactKeys(member, ['id', 'source']); identity(member.id, 'correlation member.id'); location(member.source, 'correlation member.source'); }
    location(group.assertionSource, 'correlation.assertionSource');
  }
  for (const value of projection.boundaries) {
    const boundary = record(value, 'boundary'); exactKeys(boundary, ['workspaceId', 'id', 'sourceId', 'members', 'name', 'source', 'assertionSource']);
    if (!workspaceIds.has(assertString(boundary.workspaceId, 'boundary.workspaceId'))) throw new TypeError('Boundary has an unknown workspace.');
    const id = identity(boundary.id, 'boundary.id'); identity(boundary.sourceId, 'boundary.sourceId'); assertString(boundary.name, 'boundary.name');
    if (!Array.isArray(boundary.members)) throw new TypeError('Boundary members must be an array.'); boundary.members.forEach((member) => identity(member, 'boundary.member'));
    if (!elementIds.has(boundary.sourceId as string) && !correlations.has(id)
      && !boundary.members.includes(boundary.sourceId as string)) throw new TypeError('Boundary source has no selected or declared identity.');
    location(boundary.source, 'boundary.source'); location(boundary.assertionSource, 'boundary.assertionSource');
  }
  const relationshipKinds = new Set(['partOf', 'developedBy', 'operatedBy', 'providedBy', 'customer', 'basedOn', 'supportedBy', 'provides', 'consumes', 'publishes', 'subscribes', 'dependsOn', 'usesCapability', 'runsIn', 'flow']);
  for (const value of projection.relationships) {
    const edge = record(value, 'projected relationship'); exactKeys(edge, ['workspaceId', 'id', 'sourceId', 'targetId', 'originalSourceId', 'originalTargetId', 'kind', 'description', 'derived', 'evidence', 'source']);
    if (edge.workspaceId !== null && !workspaceIds.has(assertString(edge.workspaceId, 'relationship.workspaceId'))) throw new TypeError('Relationship has an unknown workspace.');
    if (edge.id !== null) identity(edge.id, 'relationship.id');
    const sourceId = identity(edge.sourceId, 'relationship.sourceId'); const targetId = identity(edge.targetId, 'relationship.targetId');
    identity(edge.originalSourceId, 'relationship.originalSourceId'); identity(edge.originalTargetId, 'relationship.originalTargetId');
    if ((!elementIds.has(sourceId) && !correlations.has(sourceId)) || (!elementIds.has(targetId) && !correlations.has(targetId))) throw new TypeError('Relationship endpoint is not projected.');
    if (!relationshipKinds.has(assertString(edge.kind, 'relationship.kind')) || typeof edge.derived !== 'boolean') throw new TypeError('Invalid projected relationship kind or provenance.');
    assertNullableString(edge.description, 'relationship.description');
    if (!Array.isArray(edge.evidence)) throw new TypeError('Relationship evidence must be an array.'); edge.evidence.forEach((entry) => location(entry, 'relationship.evidence')); location(edge.source, 'relationship.source');
  }
  const claims = record(result.claims, 'claims'); exactKeys(claims, ['correlations']); if (!Array.isArray(claims.correlations)) throw new TypeError('Claim correlations must be an array.');
  for (const value of claims.correlations) {
    const group = record(value, 'claim group'); exactKeys(group, ['id', 'label', 'members', 'name', 'description', 'responsibilities', 'stages', 'tags']);
    identity(group.id, 'claim.id'); assertString(group.label, 'claim.label');
    if (!Array.isArray(group.members) || !Array.isArray(group.responsibilities) || !Array.isArray(group.stages) || !Array.isArray(group.tags)) throw new TypeError('Claim collections must be arrays.');
    group.members.forEach((member) => identity(member, 'claim.member'));
    for (const field of ['name', 'description']) {
      const claim = record(group[field], `claim.${field}`); exactKeys(claim, ['status', 'variants']);
      if (claim.status !== 'agreement' && claim.status !== 'conflict' || !Array.isArray(claim.variants)) throw new TypeError('Invalid singular claim.');
      if ((claim.status === 'conflict') !== (claim.variants.length > 1)) throw new TypeError('Singular claim status does not match variants.');
      for (const variantValue of claim.variants) { const variant = record(variantValue, 'claim variant'); exactKeys(variant, ['value', 'evidence']); assertString(variant.value, 'claim.value'); if (!Array.isArray(variant.evidence) || variant.evidence.length === 0) throw new TypeError('Claim evidence must be retained.'); variant.evidence.forEach((entry) => validateClaimEvidence(entry, workspaceIds)); }
    }
    for (const field of ['responsibilities', 'stages', 'tags']) for (const entryValue of group[field] as unknown[]) {
      const entry = record(entryValue, `claim.${field}`);
      if (field === 'responsibilities') { exactKeys(entry, ['role', 'assigneeId', 'evidence']); assertString(entry.role, 'responsibility.role'); identity(entry.assigneeId, 'responsibility.assigneeId'); }
      else { exactKeys(entry, ['value', 'evidence']); assertString(entry.value, `claim.${field}.value`); }
      if (!Array.isArray(entry.evidence) || entry.evidence.length === 0) throw new TypeError('Additive claim evidence must not be empty.');
      entry.evidence.forEach((evidence) => field === 'responsibilities' ? validateClaimEvidence(evidence, workspaceIds) : location(evidence, `claim.${field}.evidence`));
    }
  }
}

function validateClaimEvidence(value: unknown, workspaceIds: ReadonlySet<string>): void {
  const evidence = record(value, 'claim evidence'); exactKeys(evidence, ['sourceId', 'location']);
  if (!workspaceIds.has(assertString(evidence.sourceId, 'evidence.sourceId'))) throw new TypeError('Claim evidence names an unknown source identity.');
  validateNullableLocation(evidence.location, 'evidence.location');
  if (evidence.location === null) throw new TypeError('Claim evidence must have a source location.');
}

function isLocation(value: LocationDto | null): value is LocationDto { return value !== null; }

function validateView(value: unknown, composed: boolean, workspaceIds?: ReadonlySet<string>): void {
  const view = record(value, 'view');
  exactKeys(view, ['key', 'scopeId', 'elements', 'boundaries', 'relationships', 'layoutDirection']);
  assertString(view.key, 'view.key');
  assertString(view.scopeId, 'view.scopeId');
  if (view.layoutDirection !== null && view.layoutDirection !== 'lr') {
    throw new TypeError('view.layoutDirection must be null or "lr".');
  }
  if (!Array.isArray(view.elements) || !Array.isArray(view.boundaries) || !Array.isArray(view.relationships)) {
    throw new TypeError('View elements, boundaries, and relationships must be arrays.');
  }

  const ids = new Set<string>();
  const selected = new Set<string>();
  const parents = new Map<string, string>();
  for (const value of view.elements) {
    const element = record(value, 'element');
    exactKeys(element, ['id', 'kind', 'name', 'description', 'technology', 'tags', 'parentId', 'source'], composed ? ['workspaceId'] : []);
    if (composed) validateWorkspaceId(element.workspaceId, workspaceIds);
    addUnique(ids, element.id, 'element');
    selected.add(element.id as string);
    assertString(element.name, 'element.name');
    if (element.kind !== 'person' && element.kind !== 'container') throw new TypeError('Element kind must be person or container.');
    assertNullableString(element.description, 'element.description');
    assertNullableString(element.technology, 'element.technology');
    if (!Array.isArray(element.tags) || !element.tags.every((tag) => typeof tag === 'string')) {
      throw new TypeError('element.tags must be an array of strings.');
    }
    assertNullableString(element.parentId, 'element.parentId');
    if (element.kind === 'person' && element.parentId !== null) throw new TypeError('A person cannot have a container parent.');
    if (element.kind === 'container') {
      if (typeof element.parentId !== 'string' || element.parentId.length === 0) throw new TypeError('A container must reference its system parent.');
      parents.set(element.id as string, element.parentId);
    }
    validateNullableLocation(element.source, 'element.source');
  }

  const boundaryIds = new Set<string>();
  for (const value of view.boundaries) {
    const boundary = record(value, 'boundary');
    exactKeys(boundary, ['id', 'name', 'description', 'source'], composed ? ['workspaceId'] : []);
    if (composed) validateWorkspaceId(boundary.workspaceId, workspaceIds);
    addUnique(ids, boundary.id, 'boundary');
    boundaryIds.add(boundary.id as string);
    assertString(boundary.name, 'boundary.name');
    assertNullableString(boundary.description, 'boundary.description');
    validateNullableLocation(boundary.source, 'boundary.source');
  }
  for (const parent of parents.values()) {
    if (!boundaryIds.has(parent)) throw new TypeError('Container parent is missing from the view boundaries.');
  }

  for (const value of view.relationships) {
    const relationship = record(value, 'relationship');
    exactKeys(relationship, ['id', 'sourceId', 'targetId', 'label', 'technology', 'source'], composed ? ['workspaceId'] : []);
    if (composed) validateWorkspaceId(relationship.workspaceId, workspaceIds);
    addUnique(ids, relationship.id, 'relationship');
    assertString(relationship.label, 'relationship.label');
    assertNullableString(relationship.technology, 'relationship.technology');
    if (!selected.has(assertString(relationship.sourceId, 'relationship.sourceId'))
      || !selected.has(assertString(relationship.targetId, 'relationship.targetId'))) {
      throw new TypeError('Relationship endpoint is not a selected element.');
    }
    validateNullableLocation(relationship.source, 'relationship.source');
  }
}

function validateWorkspaceId(value: unknown, workspaceIds?: ReadonlySet<string>): void {
  const id = assertString(value, 'item.workspaceId');
  if (!workspaceIds?.has(id)) throw new TypeError('Item workspaceId is absent from the workspace table.');
}

function validateDiagnostic(value: unknown): void {
  const diagnostic = record(value, 'diagnostic');
  exactKeys(diagnostic, ['code', 'severity', 'message', 'location'], ['related']);
  if (typeof diagnostic.code !== 'string' || !diagnosticCodes.has(diagnostic.code)) throw new TypeError('Unknown diagnostic code.');
  if (diagnostic.severity !== 'error' && diagnostic.severity !== 'warning') throw new TypeError('Invalid diagnostic severity.');
  assertString(diagnostic.message, 'diagnostic.message');
  validateNullableLocation(diagnostic.location, 'diagnostic.location');
  if (diagnostic.related !== undefined) {
    if (!Array.isArray(diagnostic.related)) throw new TypeError('diagnostic.related must be an array.');
    diagnostic.related.forEach((value) => {
      const related = record(value, 'related diagnostic');
      exactKeys(related, ['message', 'location']);
      assertString(related.message, 'related.message');
      validateNullableLocation(related.location, 'related.location');
    });
  }
}

function validateNullableLocation(value: unknown, label: string): void {
  if (value === null) return;
  const location = record(value, label);
  exactKeys(location, ['file', 'line', 'column', 'endLine', 'endColumn']);
  assertString(location.file, `${label}.file`);
  const line = assertInteger(location.line, `${label}.line`);
  const column = assertInteger(location.column, `${label}.column`);
  const endLine = assertInteger(location.endLine, `${label}.endLine`);
  const endColumn = assertInteger(location.endColumn, `${label}.endColumn`);
  if (line < 1 || column < 1 || endLine < line || endColumn < 1 || (endLine === line && endColumn < column)) {
    throw new TypeError(`${label} has an invalid range.`);
  }
}

function record(value: unknown, label: string): Record<string, unknown> {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) throw new TypeError(`${label} must be an object.`);
  return value as Record<string, unknown>;
}

function exactKeys(value: Record<string, unknown>, required: string[], optional: string[] = []): void {
  const allowed = new Set([...required, ...optional]);
  if (required.some((key) => !(key in value)) || Object.keys(value).some((key) => !allowed.has(key))) {
    throw new TypeError('Invalid result shape: missing or unexpected fields.');
  }
}

function assertString(value: unknown, label: string): string {
  if (typeof value !== 'string' || value.length === 0) throw new TypeError(`${label} must be a nonempty string.`);
  return value;
}

function assertNullableString(value: unknown, label: string): void {
  if (value !== null && typeof value !== 'string') throw new TypeError(`${label} must be a string or null.`);
}

function assertInteger(value: unknown, label: string): number {
  if (typeof value !== 'number' || !Number.isInteger(value)) throw new TypeError(`${label} must be an integer.`);
  return value;
}

function addUnique(ids: Set<string>, value: unknown, label: string): void {
  const id = assertString(value, `${label}.id`);
  if (ids.has(id)) throw new TypeError(`Duplicate ${label} ID: ${id}`);
  ids.add(id);
}
