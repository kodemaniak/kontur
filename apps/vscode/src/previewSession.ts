import type { PreviewResult } from '../../preview/src/contract';
import type { PreviewServiceResponse } from '../../preview/src/serviceContract';
import type { PreviewRequest } from './serviceProcess';

export type PreviewSessionMessage =
  | { type: 'pending'; revision: number; selection: PreviewRequest['selection'] }
  | {
    type: 'result'; revision: number; result: PreviewResult;
    dependencies: PreviewServiceResponse['dependencies']; documents: PreviewRequest['documents'];
  }
  | { type: 'host-error'; revision: number; message: string };

export type PreviewServiceClient = {
  request(request: PreviewRequest): Promise<PreviewServiceResponse>;
  dispose(): Promise<void>;
};

export type PreviewSessionOptions = {
  documentUri: string;
  readDocuments(): PreviewRequest['documents'];
  allowedRoots(): string[];
  createService(): PreviewServiceClient;
  post(message: PreviewSessionMessage): void;
  clock?: { setTimeout(callback: () => void, delay: number): unknown; clearTimeout(handle: unknown): void };
};

export class PreviewSession {
  private readonly clock: NonNullable<PreviewSessionOptions['clock']>;
  private service: PreviewServiceClient;
  private revision = 0;
  private pending?: {
    revision: number;
    documents: PreviewRequest['documents'];
    allowedRoots: string[];
    selection: PreviewRequest['selection'];
  };
  private selection: PreviewRequest['selection'] = null;
  private dependencies?: Set<string>;
  private discoveryUnsettled = true;
  private timer?: unknown;
  private debounceElapsed = false;
  private inFlight = false;
  private failed = false;
  private started = false;
  private disposed = false;

  constructor(private readonly options: PreviewSessionOptions) {
    this.clock = options.clock ?? {
      setTimeout: (callback, delay) => setTimeout(callback, delay),
      clearTimeout: (timer) => clearTimeout(timer as ReturnType<typeof setTimeout>),
    };
    this.service = options.createService();
  }

  start(): void {
    if (this.started || this.disposed) return;
    this.started = true;
    this.queueSnapshot(false);
  }

  documentChanged(documentUri: string): void {
    if (this.disposed || (!this.discoveryUnsettled && this.dependencies && !this.dependencies.has(documentUri))) return;
    this.queueSnapshot(true);
  }

  documentAvailabilityChanged(documentUri: string): void {
    this.documentChanged(documentUri);
  }

  refresh(): void {
    if (!this.disposed) this.queueSnapshot(false);
  }

  selectView(selection: NonNullable<PreviewRequest['selection']>): void {
    if (this.disposed) return;
    this.selection = {
      viewKey: selection.viewKey,
      parameters: { ...selection.parameters },
    };
    this.queueSnapshot(false);
  }

  retry(): void {
    if (this.disposed || !this.failed) return;
    const oldService = this.service;
    void oldService.dispose();
    try {
      this.service = this.options.createService();
    } catch (error) {
      this.post({ type: 'host-error', revision: this.revision, message: this.errorMessage(error) });
      return;
    }
    this.failed = false;
    this.clearTimer();
    this.pending = undefined;
    this.queueSnapshot(false);
  }

  async dispose(): Promise<void> {
    if (this.disposed) return;
    this.disposed = true;
    this.clearTimer();
    this.pending = undefined;
    await this.service.dispose();
  }

  private queueSnapshot(debounce: boolean): void {
    const revision = ++this.revision;
    this.discoveryUnsettled = true;
    this.pending = {
      revision,
      documents: this.options.readDocuments().map(({ documentUri, text }) => ({ documentUri, text })),
      allowedRoots: [...this.options.allowedRoots()],
      selection: this.selection && {
        viewKey: this.selection.viewKey,
        parameters: { ...this.selection.parameters },
      },
    };
    this.debounceElapsed = !debounce;
    this.post({ type: 'pending', revision, selection: this.pending.selection });
    this.clearTimer();
    if (debounce) {
      this.timer = this.clock.setTimeout(() => {
        this.timer = undefined;
        this.debounceElapsed = true;
        void this.dispatch();
      }, 200);
    } else {
      void this.dispatch();
    }
  }

  private async dispatch(): Promise<void> {
    if (this.disposed || this.failed || this.inFlight || !this.pending || !this.debounceElapsed) return;
    const snapshot = this.pending;
    this.pending = undefined;
    this.debounceElapsed = false;
    this.inFlight = true;
    try {
      const response = await this.service.request({
        schemaVersion: 3,
        revision: snapshot.revision,
        entryUri: this.options.documentUri,
        documents: snapshot.documents,
        allowedRoots: snapshot.allowedRoots,
        selection: snapshot.selection,
      });
      if (!this.disposed && snapshot.revision === this.revision) {
        const result = response.result;
        if (result.schemaVersion === 5) {
          const selectedKey = result.selection.viewKey;
          if (result.views.some((view) => view.key === selectedKey)) {
            this.selection = {
              viewKey: selectedKey,
              parameters: Object.fromEntries(Object.entries(result.selection.parameters)
                .filter((entry): entry is [string, string] => entry[1] !== null)),
            };
          }
        }
        this.dependencies = new Set(response.dependencies.map(({ documentUri }) => documentUri));
        this.discoveryUnsettled = false;
        this.post({
          type: 'result', revision: snapshot.revision, result: response.result,
          dependencies: response.dependencies, documents: snapshot.documents,
        });
      }
    } catch (error) {
      if (!this.disposed) {
        this.failed = true;
        if (snapshot.revision === this.revision) {
          this.post({ type: 'host-error', revision: snapshot.revision, message: this.errorMessage(error) });
        }
        void this.service.dispose();
      }
    } finally {
      this.inFlight = false;
      if (this.pending && this.debounceElapsed) void this.dispatch();
    }
  }

  private post(message: PreviewSessionMessage): void {
    if (!this.disposed) this.options.post(message);
  }

  private clearTimer(): void {
    if (this.timer === undefined) return;
    this.clock.clearTimeout(this.timer);
    this.timer = undefined;
  }

  private errorMessage(error: unknown): string {
    return error instanceof Error ? error.message : String(error);
  }
}
