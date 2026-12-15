/** Web-only DOM projections for semantics the pinned runtime does not encode. */
type WebAttributeStyle = {
  display?: string;
  wordBreak?: string;
  overflowWrap?: string;
};

type WebAttributeElement = {
  tagName?: string;
  parentElement?: WebAttributeElement | null;
  style?: WebAttributeStyle;
  getAttribute(name: string): string | null;
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
  closest(selector: string): WebAttributeElement | null;
  querySelector?(selector: string): WebAttributeElement | null;
  contains?(node: object): boolean;
  addEventListener?(type: string, listener: (event: { target?: WebAttributeElement }) => void, capture?: boolean): void;
  click?(): void;
  dispatchEvent?(event: object): boolean;
};

type WebAttributeDocument = {
  documentElement?: WebAttributeElement & {
    setAttribute?(name: string, value: string): void;
  };
  head?: { appendChild?(node: object): void } | null;
  querySelector(selector: string): WebAttributeElement | null;
  querySelectorAll(selector: string): ArrayLike<WebAttributeElement>;
  createElement?(tag: string): WebAttributeElement;
  defaultView?: { MouseEvent?: new (type: string, init?: Record<string, unknown>) => object } | null;
};

type WebAttributeGlobal = {
  document?: WebAttributeDocument;
  frameElement?: { ownerDocument?: WebAttributeDocument } | null;
  MutationObserver?: new (callback: () => void) => {
    observe(target: object, options: Record<string, unknown>): void;
    disconnect?(): void;
  };
};

const ATTRIBUTE_STYLE_ID = "astryx-web-attributes-style";

let webAttributesInstalled = false;
let webAttributeObserver: unknown = null;

function setAttributeIfChanged(el: WebAttributeElement, name: string, value: string | null): void {
  if (value === null) {
    if (el.getAttribute(name) !== null) el.removeAttribute(name);
    return;
  }
  if (el.getAttribute(name) !== value) el.setAttribute(name, value);
}

function installWebAttributeStyle(doc: WebAttributeDocument): void {
  if (!doc.head || typeof doc.createElement !== "function") return;
  if (doc.querySelector(`#${ATTRIBUTE_STYLE_ID}`)) return;
  const style = doc.createElement("style");
  style.setAttribute("id", ATTRIBUTE_STYLE_ID);
  (style as unknown as { textContent?: string }).textContent =
    ".astryx-word-break-word{word-break:normal;overflow-wrap:break-word}" +
    ".astryx-word-break-all{word-break:break-all;overflow-wrap:break-word}" +
    "[role='table'] [role='rowgroup']>:last-child [role='cell']>.nsh-border{border-bottom-width:0 !important}" +
    "[role='table'] [role='row']>:last-child [role='cell']>.nsh-border," +
    "[role='table'] [role='row']>:last-child [role='columnheader']>.nsh-border{border-right-width:0 !important;border-left-width:0 !important}" +
    "li:has([data-testid='astryx-list-item-marker']) [data-testid='astryx-list-fallback-marker']{display:none !important}";
  doc.head.appendChild?.(style);
}

/** Project semantic web attributes from data-testid markers; native ignores them. */
export function installWebAttributes(): void {
  if (webAttributesInstalled) return;
  const g = globalThis as unknown as WebAttributeGlobal;
  const doc = g.frameElement?.ownerDocument ?? g.document;
  if (!doc || typeof doc.querySelectorAll !== "function") return;
  webAttributesInstalled = true;
  installWebAttributeStyle(doc);
  const sync = () => {
    const nodes = doc.querySelectorAll("[data-testid]");
    for (let i = 0; i < nodes.length; i++) {
      const el = nodes[i];
      const id = el.getAttribute("data-testid") || "";
      if (id.startsWith("astryx-datetime:")) {
        const value = id.slice("astryx-datetime:".length);
        const target = el.closest("time") || el;
        setAttributeIfChanged(target, "datetime", value || null);
      } else if (id.startsWith("astryx-sort:")) {
        const state = id.slice("astryx-sort:".length);
        const header = el.closest("[role='columnheader']") || el.closest("th");
        if (!header) continue;
        setAttributeIfChanged(
          header,
          "aria-sort",
          state === "ascending" || state === "descending" ? state : null,
        );
      } else if (id.startsWith("astryx-link-target:")) {
        const value = id.slice("astryx-link-target:".length);
        const anchor = el.closest("a,[role='link']");
        if (!anchor) continue;
        setAttributeIfChanged(anchor, "target", value || null);
      } else if (id.startsWith("astryx-link-rel:")) {
        const value = id.slice("astryx-link-rel:".length);
        const anchor = el.closest("a,[role='link']");
        if (!anchor) continue;
        setAttributeIfChanged(anchor, "rel", value || null);
      } else if (id.startsWith("astryx-link-disabled:")) {
        const disabled = id.slice("astryx-link-disabled:".length) === "true";
        const link = el.closest("a,[role='link'],[role='button']");
        if (!link) continue;
        setAttributeIfChanged(link, "aria-disabled", disabled ? "true" : null);
      } else if (id.startsWith("astryx-tree-item:")) {
        const rest = id.slice("astryx-tree-item:".length);
        const [pos, size] = rest.split(":");
        const item = el.closest("[role='treeitem']");
        if (!item) continue;
        setAttributeIfChanged(item, "aria-posinset", pos || null);
        setAttributeIfChanged(item, "aria-setsize", size || null);
      } else if (id === "astryx-item-delegate") {
        const root = el.parentElement;
        if (!root || root.getAttribute("data-astryx-delegate-bound") === "true") continue;
        root.setAttribute("data-astryx-delegate-bound", "true");
        root.addEventListener?.("click", (event) => {
          const target = event.target;
          const interactiveSelector =
            "input,button,a,[role='checkbox'],[role='switch'],[role='button'],[role='link']";
          const direct = target?.closest?.(interactiveSelector) ?? null;
          if (direct && direct !== root && root.contains?.(direct)) return;
          const control = root.querySelector?.(interactiveSelector) ?? null;
          if (!control || control === root) return;
          if (typeof control.click === "function") {
            control.click();
            return;
          }
          const MouseEventCtor = doc.defaultView?.MouseEvent;
          if (control.dispatchEvent && MouseEventCtor) {
            for (const type of ["pointerdown", "pointerup", "click"]) {
              control.dispatchEvent(new MouseEventCtor(type, { bubbles: true, cancelable: true }));
            }
          }
        });
      } else if (id.startsWith("astryx-tag:")) {
        const tag = id.slice("astryx-tag:".length);
        if (!tag || el.parentElement?.tagName === tag.toUpperCase()) continue;
        const parent = el.parentElement;
        const wrapper = doc.createElement?.(tag);
        if (!parent || !wrapper) continue;
        if (wrapper.style) wrapper.style.display = "contents";
        (parent as unknown as { insertBefore?(node: object, before: object): void }).insertBefore?.(wrapper, el);
        (wrapper as unknown as { appendChild?(node: object): void }).appendChild?.(el);
      } else if (id.startsWith("astryx-word-break:")) {
        const value = id.slice("astryx-word-break:".length);
        const root = el.parentElement;
        if (!root) continue;
        const host = root.closest?.("[data-testid]") ?? root;
        for (const target of host && host !== root ? [root, host] : [root]) {
          if (!target.style) continue;
          target.style.wordBreak = value === "break-all" ? "break-all" : "normal";
          target.style.overflowWrap = "break-word";
        }
      } else if (id === "astryx-text-label") {
        const root = el.parentElement;
        if (!root || root.parentElement?.tagName === "LABEL") continue;
        const parent = root.parentElement as unknown as {
          insertBefore?(node: object, before: object): void;
        } | null;
        const label = doc.createElement?.("label");
        if (!parent?.insertBefore || !label) continue;
        label.setAttribute("data-astryx-text-label", "");
        if (label.style) label.style.display = "contents";
        parent.insertBefore(label, root);
        (label as unknown as { appendChild?(node: object): void }).appendChild?.(root);
      }
    }
  };
  sync();
  const Observer = g.MutationObserver;
  if (typeof Observer === "function" && doc.documentElement) {
    const observer = new Observer(sync);
    observer.observe(doc.documentElement, {
      subtree: true,
      childList: true,
      attributes: true,
      attributeFilter: ["data-testid"],
    });
    webAttributeObserver = observer;
  }
}

installWebAttributes();
