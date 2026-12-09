import type { ArchitectureProjectionDto, ComposedViewDto, ResolvedViewDto, WorkspaceImportDto } from './contract';

export function buildMermaidDefinition(
  view: ResolvedViewDto | ComposedViewDto,
  provenance?: { mainWorkspaceId: string; imports: WorkspaceImportDto[] },
): string {
  const aliases = new Map<string, string[]>();
  for (const { workspaceId, alias } of provenance?.imports ?? []) {
    const workspaceAliases = aliases.get(workspaceId);
    if (workspaceAliases) workspaceAliases.push(alias);
    else aliases.set(workspaceId, [alias]);
  }
  const badges = (item: { id: string; workspaceId?: string }) => {
    const items = item.workspaceId && item.workspaceId !== provenance?.mainWorkspaceId
      ? aliases.get(item.workspaceId) ?? []
      : [];
    return items.map((alias) => `<span class="kontur-external-workspace-badge">${escapeHtml(alias)}</span>`).join(' ');
  };
  const elementIds = new Map(view.elements.map((element, index) => [element.id, `n${index}`]));
  const boundaryIds = new Map(view.boundaries.map((boundary, index) => [boundary.id, `s${index}`]));
  const definitions = ['flowchart LR'];
  const classes: Record<string, string[]> = { person: [], container: [], database: [] };

  for (const boundary of view.boundaries) {
    const boundaryToken = boundaryIds.get(boundary.id)!;
    const boundaryBadges = badges(boundary);
    definitions.push(
      `subgraph ${boundaryToken}["${escapeHtml(boundary.name)}${boundaryBadges ? `<br/>${boundaryBadges}` : ''}"]`,
      'direction LR',
    );
    for (const element of view.elements.filter((candidate) => candidate.parentId === boundary.id)) {
      const id = elementIds.get(element.id)!;
      definitions.push(`  ${id}["${elementLabel(element.kind, element.name, element.description, element.technology, badges(element))}"]`);
      classes.container.push(id);
      if (element.tags.includes('Database')) classes.database.push(id);
    }
    definitions.push('end', `style ${boundaryToken} fill:#edf2fb,stroke:#7587a8,stroke-width:1.5px,stroke-dasharray:7 4`);
  }

  for (const element of view.elements.filter((candidate) => candidate.kind === 'person')) {
    const id = elementIds.get(element.id)!;
    definitions.push(`${id}["${elementLabel('person', element.name, element.description, element.technology, badges(element))}"]`);
    classes.person.push(id);
  }

  for (const relationship of view.relationships) {
    const label = escapeHtml([relationship.label, relationship.technology].filter(Boolean).join(' · '));
    definitions.push(`${elementIds.get(relationship.sourceId)} -->|"${label}"| ${elementIds.get(relationship.targetId)}`);
  }

  for (const [kind, ids] of Object.entries(classes)) {
    if (ids.length) definitions.push(`class ${ids.join(',')} ${kind}`);
  }
  definitions.push(
    'classDef person fill:#fff8e8,stroke:#a56d18,color:#172033',
    'classDef container fill:#fff,stroke:#465977,color:#172033',
    'classDef database fill:#eef8f3,stroke:#328060,color:#172033',
  );
  return definitions.join('\n');
}

export function buildArchitectureMermaidDefinition(projection: ArchitectureProjectionDto): string {
  const elements = projection.elements;
  const elementIds = new Map(elements.map((element, index) => [element.id, `a${index}`]));
  const boundaries = new Map(projection.boundaries.map((boundary, index) => [boundary.id, `b${index}`]));
  const correlationByMember = new Map<string, string>();
  for (const group of projection.correlationGroups) for (const member of group.members) correlationByMember.set(member.id, group.id);
  const correlationIds = new Map(projection.correlationGroups.map((group, index) => [group.id, `c${index}`]));
  const skipped = new Set(correlationByMember.keys());
  const definitions = ['flowchart LR'];
  const classes = new Map<string, string[]>();
  const emitElement = (element: ArchitectureProjectionDto['elements'][number], indent = '') => {
    const id = elementIds.get(element.id)!;
    const description = element.properties.find((property) => property.name === 'description')?.values[0]?.value;
    const technology = element.properties.find((property) => property.name === 'technology')?.values[0]?.value;
    const tag = element.properties.find((property) => property.name === 'tags')?.values.map((entry) => entry.value).join(', ');
    const label = [element.kind.toUpperCase(), element.name, description, technology, tag]
      .filter((line): line is string => Boolean(line)).map(escapeHtml).join('<br/>');
    definitions.push(`${indent}${id}["${label}"]`);
    const style = element.kind === 'person' || element.kind === 'actor' ? 'person'
      : element.kind === 'datastore' ? 'database' : 'architecture';
    classes.set(style, [...(classes.get(style) ?? []), id]);
  };
  for (const boundary of projection.boundaries) {
    if (correlationIds.has(boundary.id)) continue;
    const token = boundaries.get(boundary.id)!;
    definitions.push(`subgraph ${token}["${escapeHtml(boundary.name)}"]`, 'direction LR');
    for (const element of elements) {
      if (!skipped.has(element.id) && (element.parentId === boundary.sourceId || element.parentId === boundary.id)) emitElement(element, '  ');
    }
    definitions.push('end', `style ${token} fill:#edf2fb,stroke:#7587a8,stroke-width:1.5px,stroke-dasharray:7 4`);
  }
  for (const element of elements) {
    if (!skipped.has(element.id) && !projection.boundaries.some((boundary) => boundary.sourceId === element.parentId || boundary.id === element.parentId)) emitElement(element);
  }
  for (const group of projection.correlationGroups) {
    const id = correlationIds.get(group.id)!;
    const boundary = projection.boundaries.find((candidate) => candidate.id === group.id);
    const name = boundary?.name ?? group.id.split('#').at(-1) ?? 'Correlated system';
    definitions.push(`${id}["CORRELATED SYSTEM<br/>${escapeHtml(name)}"]`);
    classes.set('correlated', [...(classes.get('correlated') ?? []), id]);
  }
  const nodeFor = (id: string): string | undefined => elementIds.get(id) ?? correlationIds.get(id) ?? boundaries.get(id)
    ?? correlationIds.get(correlationByMember.get(id) ?? '');
  for (const relationship of projection.relationships) {
    const source = nodeFor(relationship.sourceId);
    const target = nodeFor(relationship.targetId);
    if (!source || !target) continue;
    const label = escapeHtml(relationship.description ?? relationship.kind);
    definitions.push(`${source} -->|"${label}"| ${target}`);
  }
  for (const [style, ids] of classes) if (ids.length) definitions.push(`class ${ids.join(',')} ${style}`);
  definitions.push(
    'classDef person fill:#fff8e8,stroke:#a56d18,color:#172033',
    'classDef architecture fill:#fff,stroke:#465977,color:#172033',
    'classDef database fill:#eef8f3,stroke:#328060,color:#172033',
    'classDef correlated fill:#f4edff,stroke:#6841a5,color:#172033,stroke-dasharray:5 3',
  );
  return definitions.join('\n');
}

function elementLabel(kind: string, name: string, description: string | null, technology: string | null, badges: string): string {
  const label = [kind.toUpperCase(), name, description, technology]
    .filter((line): line is string => typeof line === 'string' && line.length > 0)
    .map(escapeHtml)
    .join('<br/>');
  return badges ? `${label}<br/>${badges}` : label;
}

function escapeHtml(text: string): string {
  return text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;').replaceAll("'", '&#39;').replaceAll('|', '&#124;')
    .replaceAll('\r', '&#13;').replaceAll('\n', '&#10;');
}
