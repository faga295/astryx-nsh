// NSH's shared declarations also serve native apps, where DOM globals are absent.
type MarkedElement = object;
interface Observer {
  observe(node: MarkedElement): void;
  disconnect(): void;
}
interface HostDocument {
  querySelector(selector: string): MarkedElement | null;
  defaultView: {
    IntersectionObserver?: new (
      notify: (entries: { target: MarkedElement; isIntersecting: boolean }[]) => void,
      options: { root: MarkedElement | null },
    ) => Observer;
    setTimeout(callback: () => void, ms: number): number;
    clearTimeout(task?: number): void;
    requestAnimationFrame(callback: () => void): number;
    cancelAnimationFrame(frame: number): void;
  } | null;
}
declare const document: HostDocument | undefined;
declare const frameElement: { ownerDocument: HostDocument } | null;

/** NSH Web renders in the player's document and runs the app in its own realm.
 * Resolve only the two markers owned by this plugin. IntersectionObserver
 * accounts for clipping by every scroll container between them.
 */
export function observeTableEnd(marker: string, bounded: boolean, load: () => void, diagnose: (message: string) => void): () => void {
  if (typeof document === "undefined") return () => {};
  const doc = frameElement?.ownerDocument ?? document;
  const host = doc.defaultView;
  if (!host?.IntersectionObserver) {
    diagnose("IntersectionObserver is unavailable. Use the Load more button.");
    return () => {};
  }
  const find = (id: string) => doc.querySelector('[data-testid="' + id + '"]');
  let active = true;
  let task: number | undefined;
  let observer: Observer | undefined;
  const ObserverType = host.IntersectionObserver;
  // NSH delivers onLayout before its Web host applies that commit's DOM changes.
  const frame = host.requestAnimationFrame(() => {
    if (!active) return;
    const node = find(marker);
    const root = bounded ? find(marker + "-viewport") : null;
    if (!node || (bounded && !root)) return;
    observer = new ObserverType(entries => {
      for (const entry of entries) {
        if (!active || entry.target !== node) continue;
        host.clearTimeout(task);
        if (entry.isIntersecting) task = host.setTimeout(() => { if (active) load(); }, 0);
      }
    }, { root });
    observer.observe(node);
  });
  return () => {
    active = false;
    host.cancelAnimationFrame(frame);
    host.clearTimeout(task);
    observer?.disconnect();
  };
}
