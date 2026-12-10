import { mountPreview, type DiagramRenderer, type PreviewPresenter } from '../src/presenter';

declare global {
  interface Window {
    createKonturPreview: (render?: DiagramRenderer) => PreviewPresenter;
    onKonturViewSelection?: (selection: { viewKey: string; parameters: Record<string, string> }) => void;
    onKonturNavigate?: (id: string, revision: number) => void;
  }
}

const root = document.querySelector<HTMLElement>('#app');
if (!root) throw new Error('Presenter test root is missing.');
window.createKonturPreview = (render) => mountPreview(root, render, {
  onSelectView: (selection) => window.onKonturViewSelection?.(selection),
  onNavigate: (id, revision) => window.onKonturNavigate?.(id, revision),
});
