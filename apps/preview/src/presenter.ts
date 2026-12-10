import mermaid from 'mermaid';
import {
  claimEvidenceTargetId,
  definitionTargetId,
  definitionReferenceTargetId,
  relationshipEvidenceTargetId,
  type ArchitectureProjectionDto,
  type ComposedViewDto,
  type DiagnosticDto,
  type ExpandedPreviewResult,
  type ExpandedViewDescriptorDto,
  type PreviewResult,
  type ResolvedViewDto,
} from './contract';
import { buildArchitectureMermaidDefinition, buildMermaidDefinition } from './mermaid';

export type DiagramRenderer = (id: string, definition: string) => Promise<{ svg: string }>;
export type PreviewPresenter = {
  markPending(revision: number, selection?: { viewKey: string; parameters: Record<string, string> } | null): void;
  applyResult(revision: number, result: PreviewResult): Promise<void>;
  showHostError(revision: number, message: string): void;
  setSourceSelection(revision: number, id: string | null): void;
  restore(state: PreviewPresenterState): Promise<void>;
  getState(): PreviewPresenterState | undefined;
  dispose(): void;
};

export type PreviewViewport = { x: number; y: number; width: number; height: number };
export type PreviewPresenterState = {
  revision: number;
  result: Extract<PreviewResult, { status: 'ok' }>;
  viewport: PreviewViewport;
};
type Box = PreviewViewport;
type BoundaryStrokeSnapshot = { property: string; value: string; priority: string }[];

mermaid.initialize({
  startOnLoad: false,
  securityLevel: 'strict',
  theme: 'base',
  flowchart: {
    htmlLabels: true,
    curve: 'linear',
    nodeSpacing: 48,
    rankSpacing: 72,
    minNodeWidth: 180,
    wrappingWidth: 230,
    padding: 10,
    useMaxWidth: false,
  },
  themeVariables: {
    fontFamily: 'system-ui, sans-serif',
    primaryColor: '#fff',
    primaryBorderColor: '#465977',
    primaryTextColor: '#172033',
    lineColor: '#596b86',
    edgeLabelBackground: '#fff',
    clusterBkg: '#edf2fb',
    clusterBorder: '#7587a8',
  },
});

const renderMermaid: DiagramRenderer = (id, definition) => mermaid.render(id, definition);

export function mountPreview(
  root: HTMLElement,
  render: DiagramRenderer = renderMermaid,
  options: {
    onReload?: () => void; onStateChange?: () => void;
    onNavigate?: (id: string, revision: number) => void;
    onSelectView?: (selection: { viewKey: string; parameters: Record<string, string> }) => void;
  } = {},
): PreviewPresenter {
  root.innerHTML = `
    <header>
      <div class="brand"><strong>kontur</strong><span>local architecture preview</span><span id="build-stamp"></span></div>
      <div class="actions">
        <label for="view-select">View</label><select id="view-select" aria-label="Architecture view"></select>
        <label id="environment-label" for="environment-select" hidden>Environment</label><select id="environment-select" aria-label="Deployment environment" hidden></select>
        <label id="stage-label" for="stage-select" hidden>Stage</label><select id="stage-select" aria-label="Application stage" hidden></select>
        <button id="reload" type="button">Reload</button>
        <span class="divider" aria-hidden="true"></span>
        <button id="zoom-out" type="button" aria-label="Zoom out">−</button>
        <button id="fit" type="button">Fit</button>
        <button id="zoom-in" type="button" aria-label="Zoom in">+</button>
      </div>
    </header>
    <main>
      <section class="workspace" aria-label="Architecture view">
          <div class="canvas-toolbar"><span id="view-title">Architecture view</span><span>Scroll to zoom · drag to pan</span></div>
        <div id="diagram" aria-label="Architecture diagram"></div>
        <output id="status" role="status" aria-live="polite" data-stale="false">Loading…</output>
      </section>
      <aside id="diagnostics" aria-label="Diagnostics" aria-live="polite"></aside>
      <aside id="details" aria-label="Architecture details" aria-live="polite"></aside>
    </main>
  `;
  root.querySelector<HTMLElement>('#build-stamp')!.textContent = document.querySelector<HTMLMetaElement>('meta[name="kontur-build-stamp"]')?.content ?? '';

  const controller = new AbortController();
  const { signal } = controller;
  const diagram = root.querySelector<HTMLElement>('#diagram')!;
  const status = root.querySelector<HTMLOutputElement>('#status')!;
  const diagnostics = root.querySelector<HTMLElement>('#diagnostics')!;
  const details = root.querySelector<HTMLElement>('#details')!;
  const viewSelect = root.querySelector<HTMLSelectElement>('#view-select')!;
  const environmentSelect = root.querySelector<HTMLSelectElement>('#environment-select')!;
  const stageSelect = root.querySelector<HTMLSelectElement>('#stage-select')!;
  const environmentLabel = root.querySelector<HTMLLabelElement>('#environment-label')!;
  const stageLabel = root.querySelector<HTMLLabelElement>('#stage-label')!;
  const viewTitle = root.querySelector<HTMLElement>('#view-title')!;
  const reloadButton = root.querySelector<HTMLButtonElement>('#reload')!;
  reloadButton.hidden = !options.onReload;

  let fittedBox: Box | undefined;
  let currentBox: Box | undefined;
  let activePointer: { id: number; x: number; y: number; box: Box; moved: boolean } | undefined;
  let latestRevision = 0;
  let renderVersion = 0;
  let mermaidId = 0;
  let hasValidPreview = false;
  let lastValidResult: Extract<PreviewResult, { status: 'ok' }> | undefined;
  let lastValidRevision = 0;
  let sourceSelection: { revision: number; id: string | null } | undefined;
  let disposed = false;
  const boundaryStrokeSnapshots = new WeakMap<SVGElement, BoundaryStrokeSnapshot>();
  let controlsReady = false;

  function selectViewFromControls(): void {
    if (!controlsReady || !lastValidResult || lastValidResult.schemaVersion !== 5) return;
    const parameters: Record<string, string> = {};
    if (!environmentSelect.hidden && environmentSelect.value) parameters.environment = environmentSelect.value;
    if (!stageSelect.hidden && stageSelect.value) parameters.stage = stageSelect.value;
    options.onSelectView?.({ viewKey: viewSelect.value, parameters });
  }

  function updateViewControls(result: {
    views: ExpandedViewDescriptorDto[];
    selection: ExpandedPreviewResult['selection'];
  }, updateTitle = true): void {
    const selected = result.selection;
    viewSelect.replaceChildren(...result.views.map((view) => {
      const option = root.ownerDocument.createElement('option');
      option.value = view.key;
      option.textContent = `${view.key} · ${view.kind}`;
      return option;
    }));
    viewSelect.value = selected.viewKey;
    const descriptor = result.views.find((view) => view.key === selected.viewKey);
    const hasEnvironment = descriptor?.environmentChoices.length;
    environmentSelect.hidden = environmentLabel.hidden = !hasEnvironment;
    environmentSelect.replaceChildren(...(descriptor?.environmentChoices ?? []).map(({ id, name }) => {
      const option = root.ownerDocument.createElement('option'); option.value = id; option.textContent = name; return option;
    }));
    environmentSelect.value = selected.parameters.environment ?? '';
    const hasStage = descriptor?.stageChoices.length;
    stageSelect.hidden = stageLabel.hidden = !hasStage;
    stageSelect.replaceChildren(...(descriptor?.stageChoices ?? []).map((stage) => {
      const option = root.ownerDocument.createElement('option'); option.value = stage; option.textContent = stage; return option;
    }));
    stageSelect.value = selected.parameters.stage ?? '';
    if (updateTitle) viewTitle.textContent = `${selected.viewKey} · ${descriptor?.kind ?? 'architecture'}`;
    controlsReady = true;
  }

  function renderClaimDetails(result: Extract<ExpandedPreviewResult, { status: 'ok' }>): void {
    details.replaceChildren();
    if (!result.claims.correlations.length) return;
    const heading = root.ownerDocument.createElement('h2'); heading.textContent = 'Correlated claims';
    const list = root.ownerDocument.createElement('ul');
    for (const group of result.claims.correlations) {
      const item = root.ownerDocument.createElement('li');
      const title = root.ownerDocument.createElement('strong'); title.textContent = group.label;
      item.append(title);
      for (const member of group.members) {
        const button = root.ownerDocument.createElement('button');
        button.type = 'button'; button.textContent = `Open member ${member}`;
        button.addEventListener('click', () => options.onNavigate?.(member, lastValidRevision), { signal });
        item.append(button);
      }
      for (const field of ['name', 'description'] as const) {
        const claim = group[field];
        for (const [variantIndex, variant] of claim.variants.entries()) {
          const line = root.ownerDocument.createElement('p');
          line.textContent = `${field}${claim.status === 'conflict' ? ' conflict' : ''}: ${variant.value}`;
          item.append(line);
          for (const [evidenceIndex, evidence] of variant.evidence.entries()) {
            const button = root.ownerDocument.createElement('button');
            button.type = 'button';
            button.textContent = `Open ${field} evidence ${evidence.sourceId}:${evidence.location.line}:${evidence.location.column}`;
            button.addEventListener('click', () => options.onNavigate?.(
              claimEvidenceTargetId(group.id, field, variantIndex, evidenceIndex), lastValidRevision,
            ), { signal });
            item.append(button);
          }
        }
      }
      for (const [index, responsibility] of group.responsibilities.entries()) {
        const line = root.ownerDocument.createElement('p');
        line.textContent = `Responsibility: ${responsibility.role} → ${responsibility.assigneeId}`;
        item.append(line);
        responsibility.evidence.forEach((evidence, evidenceIndex) => appendEvidenceButton(
          item, `Open responsibility evidence ${evidence.sourceId}:${evidence.location.line}:${evidence.location.column}`,
          claimEvidenceTargetId(group.id, `responsibility-${index}`, 0, evidenceIndex),
        ));
      }
      for (const field of ['stages', 'tags'] as const) {
        for (const [claimIndex, claim] of group[field].entries()) {
          const line = root.ownerDocument.createElement('p'); line.textContent = `${field}: ${claim.value}`; item.append(line);
          claim.evidence.forEach((location, evidenceIndex) => appendEvidenceButton(
            item, `Open ${field} evidence ${location.file}:${location.line}:${location.column}`,
            claimEvidenceTargetId(group.id, `${field}-${claimIndex}`, 0, evidenceIndex),
          ));
        }
      }
      const assertion = root.ownerDocument.createElement('button');
      assertion.type = 'button'; assertion.textContent = 'Open consumer assertion';
      assertion.addEventListener('click', () => options.onNavigate?.(group.id, lastValidRevision), { signal });
      item.append(assertion); list.append(item);
    }
    details.append(heading, list);
  }

  function appendEvidenceButton(parent: HTMLElement, label: string, targetId: string): void {
    const button = root.ownerDocument.createElement('button');
    button.type = 'button'; button.textContent = label;
    button.addEventListener('click', () => options.onNavigate?.(targetId, lastValidRevision), { signal });
    parent.append(button);
  }

  function showEndpointDetails(id: string): void {
    if (lastValidResult?.schemaVersion !== 5) return;
    details.querySelector('[data-endpoint-details]')?.remove();
    const projection = lastValidResult.projection;
    const element = projection.elements.find((candidate) => candidate.id === id);
    const endpointDetails = root.ownerDocument.createElement('section');
    endpointDetails.dataset.endpointDetails = 'true';
    let hasDetails = false;
    if (element?.definitionId) {
      const heading = root.ownerDocument.createElement('h2'); heading.textContent = `Definition: ${element.definitionId}`;
      endpointDetails.append(heading);
      const button = root.ownerDocument.createElement('button'); button.type = 'button';
      button.textContent = 'Open element definition';
      button.addEventListener('click', () => options.onNavigate?.(definitionTargetId(element.id), lastValidRevision), { signal });
      endpointDetails.append(button);
      const reference = root.ownerDocument.createElement('button'); reference.type = 'button';
      reference.textContent = 'Open definition reference';
      reference.addEventListener('click', () => options.onNavigate?.(definitionReferenceTargetId(element.id), lastValidRevision), { signal });
      endpointDetails.append(reference);
      hasDetails = true;
    }
    const endpointIds = new Set([id]);
    const correlation = projection.correlationGroups.find((group) => group.id === id);
    if (correlation) correlation.members.forEach((member) => endpointIds.add(member.id));
    const related = projection.relationships
      .map((relationship, index) => ({ relationship, index }))
      .filter(({ relationship }) => endpointIds.has(relationship.sourceId) || endpointIds.has(relationship.targetId)
        || endpointIds.has(relationship.originalSourceId) || endpointIds.has(relationship.originalTargetId));
    if (!related.length) {
      if (hasDetails) details.append(endpointDetails);
      return;
    }
    hasDetails = true;
    const heading = root.ownerDocument.createElement('h2'); heading.textContent = 'Endpoint relationships';
    const list = root.ownerDocument.createElement('ul');
    for (const { relationship, index } of related) {
      const item = root.ownerDocument.createElement('li');
      const label = root.ownerDocument.createElement('p');
      label.textContent = `${relationship.derived ? 'Derived' : 'Declared'}: ${relationship.kind}${relationship.description ? ` · ${relationship.description}` : ''}`;
      item.append(label);
      relationship.evidence.forEach((location, evidenceIndex) => appendEvidenceButton(
        item,
        `Open relationship evidence ${location.file}:${location.line}:${location.column}`,
        relationshipEvidenceTargetId(index, evidenceIndex),
      ));
      list.append(item);
    }
    endpointDetails.append(heading, list);
    details.append(endpointDetails);
  }

  function showDiagnostics(items: DiagnosticDto[]): void {
    diagnostics.replaceChildren();
    if (items.length === 0) return;
    const heading = root.ownerDocument.createElement('h2');
    heading.textContent = `${items.length} diagnostic${items.length === 1 ? '' : 's'}`;
    const list = root.ownerDocument.createElement('ul');
    for (const item of items) {
      const entry = root.ownerDocument.createElement('li');
      const code = root.ownerDocument.createElement('code');
      code.textContent = item.code;
      const message = root.ownerDocument.createElement('span');
      const location = item.location ? `${item.location.file}:${item.location.line}:${item.location.column}: ` : '';
      message.textContent = `${location}${item.message}`;
      entry.append(code, message);
      list.append(entry);
    }
    diagnostics.append(heading, list);
  }

  function showHostDiagnostic(message: string): void {
    showDiagnostics([{ code: 'transport', severity: 'error', message, location: null }]);
  }

  function clearSourceHighlight(): void {
    for (const target of diagram.querySelectorAll<SVGGElement>('[data-element-id].kontur-source-highlight')) {
      target.classList.remove('kontur-source-highlight');
      updateBoundaryStroke(target);
    }
  }

  function applySourceHighlight(): void {
    clearSourceHighlight();
    if (!sourceSelection || sourceSelection.revision !== lastValidRevision || status.dataset.stale === 'true') return;
    for (const target of diagram.querySelectorAll<SVGGElement>('[data-element-id]')) {
      if (target.dataset.elementId === sourceSelection.id) {
        target.classList.add('kontur-source-highlight');
        updateBoundaryStroke(target);
      }
    }
  }

  function updateBoundaryStroke(target: SVGGElement): void {
    if (!target.matches('g.cluster')) return;
    const sourceHighlight = target.classList.contains('kontur-source-highlight');
    const clickSelection = target.classList.contains('kontur-selected');
    for (const shape of target.querySelectorAll<SVGElement>(':scope > rect')) {
      if (!sourceHighlight && !clickSelection) {
        const original = boundaryStrokeSnapshots.get(shape);
        if (!original) continue;
        for (const { property, value, priority } of original) {
          if (value) shape.style.setProperty(property, value, priority);
          else shape.style.removeProperty(property);
        }
        boundaryStrokeSnapshots.delete(shape);
        continue;
      }

      if (!boundaryStrokeSnapshots.has(shape)) {
        boundaryStrokeSnapshots.set(shape, ['stroke', 'stroke-width', 'stroke-dasharray'].map((property) => ({
          property,
          value: shape.style.getPropertyValue(property),
          priority: shape.style.getPropertyPriority(property),
        })));
      }
      const [stroke, width, dash] = sourceHighlight
        ? ['#a23b00', '3px', '6 3']
        : ['#164e9d', '4px', 'none'];
      shape.style.setProperty('stroke', stroke, 'important');
      shape.style.setProperty('stroke-width', width, 'important');
      shape.style.setProperty('stroke-dasharray', dash, 'important');
    }
  }

  function currentElement(target: EventTarget | null): SVGGElement | undefined {
    if (!(target instanceof Element)) return undefined;
    const group = target.closest<SVGGElement>('[data-element-id]');
    return group && diagram.contains(group) ? group : undefined;
  }

  function clearDiagramSelection(): void {
    for (const selected of diagram.querySelectorAll<SVGGElement>('.kontur-selected')) {
      selected.classList.remove('kontur-selected');
      selected.setAttribute('aria-pressed', 'false');
      updateBoundaryStroke(selected);
    }
  }

  function selectElement(target: SVGGElement): void {
    clearDiagramSelection();
    target.classList.add('kontur-selected');
    target.setAttribute('aria-pressed', 'true');
    updateBoundaryStroke(target);
    showEndpointDetails(target.dataset.elementId!);
  }

  function retainPreviewAsStale(message: string): void {
    status.value = hasValidPreview ? `Stale preview · ${message}` : `No valid preview · ${message}`;
    status.dataset.stale = String(hasValidPreview);
    details.inert = hasValidPreview;
  }

  function setViewBox(svg: SVGSVGElement, box: Box): void {
    currentBox = box;
    svg.setAttribute('viewBox', `${box.x} ${box.y} ${box.width} ${box.height}`);
    if (hasValidPreview) options.onStateChange?.();
  }

  function fit(): void {
    const svg = diagram.querySelector<SVGSVGElement>('svg');
    if (svg && fittedBox) setViewBox(svg, { ...fittedBox });
  }

  function zoom(factor: number, clientX?: number, clientY?: number): void {
    const svg = diagram.querySelector<SVGSVGElement>('svg');
    if (!svg || !currentBox) return;
    const rect = svg.getBoundingClientRect();
    const anchorX = clientX ?? rect.left + rect.width / 2;
    const anchorY = clientY ?? rect.top + rect.height / 2;
    const screenScale = Math.min(rect.width / currentBox.width, rect.height / currentBox.height);
    const x = currentBox.x + (anchorX - rect.left - (rect.width - currentBox.width * screenScale) / 2) / screenScale;
    const y = currentBox.y + (anchorY - rect.top - (rect.height - currentBox.height * screenScale) / 2) / screenScale;
    const width = Math.max(120, Math.min(30_000, currentBox.width * factor));
    const height = currentBox.height * width / currentBox.width;
    setViewBox(svg, {
      x: x - (x - currentBox.x) * (width / currentBox.width),
      y: y - (y - currentBox.y) * (height / currentBox.height),
      width,
      height,
    });
  }

  function viewportAfterReload(nextBox: Box): Box {
    if (!fittedBox || !currentBox) return { ...nextBox };
    if (nextBox.x === fittedBox.x && nextBox.y === fittedBox.y
      && nextBox.width === fittedBox.width && nextBox.height === fittedBox.height) return { ...currentBox };
    const zoomRatio = currentBox.width / fittedBox.width;
    const centerX = (currentBox.x + currentBox.width / 2 - fittedBox.x) / fittedBox.width;
    const centerY = (currentBox.y + currentBox.height / 2 - fittedBox.y) / fittedBox.height;
    const width = nextBox.width * zoomRatio;
    const height = nextBox.height * zoomRatio;
    return {
      x: nextBox.x + centerX * nextBox.width - width / 2,
      y: nextBox.y + centerY * nextBox.height - height / 2,
      width,
      height,
    };
  }

  function acceptRevision(revision: number): boolean {
    if (disposed || revision < latestRevision) return false;
    latestRevision = revision;
    return true;
  }

  async function applyResult(revision: number, result: PreviewResult): Promise<void> {
    return renderResult(revision, result);
  }

  async function restore(state: PreviewPresenterState): Promise<void> {
    await renderResult(0, state.result, state.viewport, state.revision);
  }

  async function renderResult(
    revision: number,
    result: PreviewResult,
    restoredViewport?: Box,
    stateRevision = revision,
  ): Promise<void> {
    if (!acceptRevision(revision)) return;
    const ticket = ++renderVersion;
    if (result.schemaVersion === 5 && result.status === 'error') {
      sourceSelection = undefined;
      clearSourceHighlight();
      updateViewControls(result);
      showDiagnostics(result.diagnostics);
      retainPreviewAsStale(`${result.diagnostics.length} diagnostic${result.diagnostics.length === 1 ? '' : 's'}`);
      return;
    }
    if (result.status === 'error') {
      sourceSelection = undefined;
      clearSourceHighlight();
      showDiagnostics(result.diagnostics);
      retainPreviewAsStale(`${result.diagnostics.length} diagnostic${result.diagnostics.length === 1 ? '' : 's'}`);
      return;
    }

    try {
      const previousSelection = lastValidResult && (lastValidResult.schemaVersion === 5
        ? JSON.stringify(lastValidResult.selection)
        : JSON.stringify({ viewKey: lastValidResult.view.key, parameters: {} }));
      const nextSelection = result.schemaVersion === 5
        ? JSON.stringify(result.selection)
        : JSON.stringify({ viewKey: result.view.key, parameters: {} });
      const selectionChanged = previousSelection !== undefined && nextSelection !== undefined && previousSelection !== nextSelection;
      const provenance = result.schemaVersion === 4
        ? { mainWorkspaceId: result.mainWorkspaceId, imports: result.imports }
        : undefined;
      const definition = result.schemaVersion === 5
        ? buildArchitectureMermaidDefinition(result.projection)
        : buildMermaidDefinition(result.view, provenance);
      const rendered = await render(`kontur-preview-${++mermaidId}`, definition);
      if (disposed || ticket !== renderVersion || revision !== latestRevision) return;
      const parsed = new DOMParser().parseFromString(rendered.svg, 'text/html');
      const svg = parsed.querySelector('svg');
      if (!svg || svg.localName !== 'svg' || svg.namespaceURI !== 'http://www.w3.org/2000/svg') {
        throw new Error('Mermaid did not return a valid SVG diagram.');
      }

      const viewBox = svg.getAttribute('viewBox')?.trim().split(/[\s,]+/).map(Number);
      if (!viewBox || viewBox.length !== 4 || !viewBox.every(Number.isFinite) || viewBox[2] <= 0 || viewBox[3] <= 0) {
        throw new Error('Mermaid returned a diagram without a usable view box.');
      }
      const nextFit = { x: viewBox[0], y: viewBox[1], width: viewBox[2], height: viewBox[3] };
      const nextView = restoredViewport ?? (selectionChanged ? nextFit : viewportAfterReload(nextFit));
      const imported = root.ownerDocument.importNode(svg, true);
      imported.setAttribute('role', 'group');
      const viewKey = result.schemaVersion === 5 ? result.selection.viewKey : result.view.key;
      const elements = result.schemaVersion === 5 ? result.projection.elements : result.view.elements;
      const relationships = result.schemaVersion === 5 ? result.projection.relationships : result.view.relationships;
      imported.setAttribute('aria-label', `Architecture diagram for ${viewKey}`);
      imported.setAttribute('preserveAspectRatio', 'xMidYMid meet');
      imported.dataset.elementCount = String(elements.length);
      imported.dataset.relationshipCount = String(relationships.length);
      styleAliasBadges(imported);
      if (result.schemaVersion === 5) {
        associateArchitectureElements(imported, result.projection);
        updateViewControls(result);
        renderClaimDetails(result);
      } else {
        associateDiagramElements(imported, result.view, provenance);
        viewTitle.textContent = 'Container view';
        viewSelect.replaceChildren();
        details.replaceChildren();
      }
      imported.setAttribute('viewBox', `${nextView.x} ${nextView.y} ${nextView.width} ${nextView.height}`);
      diagram.replaceChildren(imported);

      fittedBox = nextFit;
      currentBox = nextView;
      hasValidPreview = true;
      lastValidResult = result;
      lastValidRevision = stateRevision;
      details.inert = false;
      status.value = `${elements.length} elements · ${relationships.length} relationships`;
      status.dataset.stale = 'false';
      applySourceHighlight();
      showDiagnostics([]);
      options.onStateChange?.();
    } catch (error) {
      if (disposed || ticket !== renderVersion || revision !== latestRevision) return;
      sourceSelection = undefined;
      clearSourceHighlight();
      showHostDiagnostic(error instanceof Error ? error.message : String(error));
      retainPreviewAsStale('render failed');
    }
  }

  function markPending(revision: number, selection?: { viewKey: string; parameters: Record<string, string> } | null): void {
    if (!acceptRevision(revision)) return;
    renderVersion++;
    sourceSelection = undefined;
    clearSourceHighlight();
    status.value = hasValidPreview ? 'Reloading · showing last valid preview' : 'Loading preview…';
    status.dataset.stale = String(hasValidPreview);
    details.inert = hasValidPreview;
    diagnostics.replaceChildren();
    if (selection && lastValidResult?.schemaVersion === 5) {
      updateViewControls({ views: lastValidResult.views, selection: {
        viewKey: selection.viewKey,
        parameters: {
          environment: selection.parameters.environment ?? null,
          stage: selection.parameters.stage ?? null,
        },
      } }, false);
    }
  }

  function showHostError(revision: number, message: string): void {
    if (!acceptRevision(revision)) return;
    renderVersion++;
    sourceSelection = undefined;
    clearSourceHighlight();
    showHostDiagnostic(message);
    retainPreviewAsStale('reload failed');
  }

  reloadButton.addEventListener('click', () => options.onReload?.(), { signal });
  viewSelect.addEventListener('change', selectViewFromControls, { signal });
  environmentSelect.addEventListener('change', selectViewFromControls, { signal });
  stageSelect.addEventListener('change', selectViewFromControls, { signal });
  root.querySelector<HTMLButtonElement>('#fit')!.addEventListener('click', fit, { signal });
  root.querySelector<HTMLButtonElement>('#zoom-in')!.addEventListener('click', () => zoom(0.8), { signal });
  root.querySelector<HTMLButtonElement>('#zoom-out')!.addEventListener('click', () => zoom(1.25), { signal });
  diagram.addEventListener('wheel', (event: WheelEvent) => {
    event.preventDefault();
    zoom(event.deltaY < 0 ? 0.88 : 1 / 0.88, event.clientX, event.clientY);
  }, { passive: false, signal });
  diagram.addEventListener('pointerdown', (event: PointerEvent) => {
    const svg = diagram.querySelector<SVGSVGElement>('svg');
    if (!svg || !currentBox || event.button !== 0) return;
    activePointer = { id: event.pointerId, x: event.clientX, y: event.clientY, box: { ...currentBox }, moved: false };
  }, { signal });
  diagram.addEventListener('pointermove', (event: PointerEvent) => {
    const svg = diagram.querySelector<SVGSVGElement>('svg');
    if (!activePointer || !svg || !currentBox || activePointer.id !== event.pointerId) return;
    const deltaX = event.clientX - activePointer.x;
    const deltaY = event.clientY - activePointer.y;
    if (!activePointer.moved && Math.hypot(deltaX, deltaY) < 4) return;
    if (!activePointer.moved) {
      activePointer.moved = true;
      diagram.setPointerCapture(event.pointerId);
      diagram.classList.add('is-panning');
    }
    const rect = svg.getBoundingClientRect();
    const scale = Math.min(rect.width / activePointer.box.width, rect.height / activePointer.box.height);
    setViewBox(svg, {
      ...activePointer.box,
      x: activePointer.box.x - deltaX / scale,
      y: activePointer.box.y - deltaY / scale,
    });
  }, { signal });
  const stopPan = (event: PointerEvent): void => {
    if (activePointer?.id !== event.pointerId) return;
    activePointer = undefined;
    diagram.classList.remove('is-panning');
  };
  diagram.addEventListener('pointerup', stopPan, { signal });
  diagram.addEventListener('pointercancel', stopPan, { signal });
  diagram.addEventListener('click', (event: MouseEvent) => {
    const target = currentElement(event.target);
    if (target) selectElement(target);
  }, { signal });
  diagram.addEventListener('dblclick', (event: MouseEvent) => {
    const target = currentElement(event.target);
    if (!target) return;
    selectElement(target);
    if (status.dataset.stale !== 'true' && lastValidRevision === latestRevision) {
      options.onNavigate?.(target.dataset.elementId!, lastValidRevision);
    }
  }, { signal });
  diagram.addEventListener('keydown', (event: KeyboardEvent) => {
    if (event.key !== 'Enter') return;
    const target = currentElement(event.target);
    if (!target) return;
    event.preventDefault();
    selectElement(target);
    if (status.dataset.stale !== 'true' && lastValidRevision === latestRevision) {
      options.onNavigate?.(target.dataset.elementId!, lastValidRevision);
    }
  }, { signal });

  return {
    markPending,
    applyResult,
    showHostError,
    setSourceSelection(revision, id) {
      if (disposed || revision !== latestRevision) return;
      clearDiagramSelection();
      sourceSelection = { revision, id };
      applySourceHighlight();
    },
    restore,
    getState() {
      if (!lastValidResult || !currentBox) return undefined;
      return { revision: lastValidRevision, result: lastValidResult, viewport: { ...currentBox } };
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      renderVersion++;
      controller.abort();
      root.replaceChildren();
    },
  };
}

function associateDiagramElements(
  svg: SVGSVGElement,
  view: ResolvedViewDto | ComposedViewDto,
  provenance?: { mainWorkspaceId: string; imports: { workspaceId: string; alias: string }[] },
): void {
  const workspaceAliases = new Map<string, string[]>();
  for (const { workspaceId, alias } of provenance?.imports ?? []) {
    const aliases = workspaceAliases.get(workspaceId);
    if (aliases) aliases.push(alias);
    else workspaceAliases.set(workspaceId, [alias]);
  }
  const workspaceHint = (item: { id: string; workspaceId?: string }) => {
    const aliases = item.workspaceId && item.workspaceId !== provenance?.mainWorkspaceId
      ? workspaceAliases.get(item.workspaceId)
      : undefined;
    return aliases?.length ? ` (imported as ${aliases.join(', ')})` : '';
  };
  const nodes = [...svg.querySelectorAll<SVGGElement>('g.node[id]')];
  for (const [index, element] of view.elements.entries()) {
    const token = `flowchart-n${index}-`;
    const group = nodes.find((node) => node.id.startsWith(`${svg.id}-${token}`));
    if (!group) continue;
    group.dataset.elementId = element.id;
    group.setAttribute('role', 'button');
    group.setAttribute('tabindex', '0');
    group.setAttribute('aria-label', `${element.kind}: ${element.name}${workspaceHint(element)}`);
    group.setAttribute('aria-pressed', 'false');
  }
  for (const [index, boundary] of view.boundaries.entries()) {
    const group = svg.querySelector<SVGGElement>(`g.cluster[id="${svg.id}-s${index}"]`);
    if (!group) continue;
    group.dataset.elementId = boundary.id;
    group.setAttribute('role', 'button');
    group.setAttribute('tabindex', '0');
    group.setAttribute('aria-label', `Software system: ${boundary.name}${workspaceHint(boundary)}`);
    group.setAttribute('aria-pressed', 'false');
  }
}

function associateArchitectureElements(svg: SVGSVGElement, projection: ArchitectureProjectionDto): void {
  const nodes = [...svg.querySelectorAll<SVGGElement>('g.node[id]')];
  for (const [index, element] of projection.elements.entries()) {
    const node = nodes.find((candidate) => candidate.id.startsWith(`${svg.id}-flowchart-a${index}-`));
    if (!node) continue;
    node.dataset.elementId = element.id;
    node.setAttribute('role', 'button');
    node.setAttribute('tabindex', '0');
    node.setAttribute('aria-label', `${element.kind}: ${element.name}`);
    node.setAttribute('aria-pressed', 'false');
  }
  for (const [index, boundary] of projection.boundaries.entries()) {
    if (projection.correlationGroups.some((group) => group.id === boundary.id)) continue;
    const cluster = svg.querySelector<SVGGElement>(`g.cluster[id="${svg.id}-b${index}"]`);
    if (!cluster) continue;
    cluster.dataset.elementId = boundary.id;
    cluster.setAttribute('role', 'button');
    cluster.setAttribute('tabindex', '0');
    cluster.setAttribute('aria-label', `Architecture boundary: ${boundary.name}`);
    cluster.setAttribute('aria-pressed', 'false');
  }
  for (const [index, group] of projection.correlationGroups.entries()) {
    const node = nodes.find((candidate) => candidate.id.startsWith(`${svg.id}-flowchart-c${index}-`));
    if (!node) continue;
    node.dataset.elementId = group.id;
    node.setAttribute('role', 'button');
    node.setAttribute('tabindex', '0');
    node.setAttribute('aria-label', `Correlated system: ${group.id.split('#').at(-1)}`);
    node.setAttribute('aria-pressed', 'false');
  }
}

function styleAliasBadges(svg: SVGSVGElement): void {
  for (const badge of svg.querySelectorAll<HTMLSpanElement>('.kontur-external-workspace-badge')) {
    badge.style.cssText = 'background:#e8eef8;border:1px solid #bac7d9;border-radius:4px;padding:1px 4px;color:#43536b;font-size:0.8em';
  }
}
