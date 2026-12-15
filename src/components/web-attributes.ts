/** Web-only DOM projections for semantics the pinned runtime does not encode. */
type WebAttributeStyle = {
  [name: string]: string | undefined;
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
  querySelectorAll?(selector: string): ArrayLike<WebAttributeElement>;
  children?: ArrayLike<WebAttributeElement>;
  appendChild?(node: object): void;
  contains?(node: object): boolean;
  addEventListener?(type: string, listener: (event: { target?: WebAttributeElement }) => void, capture?: boolean): void;
  click?(): void;
  remove?(): void;
  firstChild?: object | null;
  dispatchEvent?(event: object): boolean;
};

type WebAttributeDocument = {
  documentElement?: WebAttributeElement & {
    setAttribute?(name: string, value: string): void;
  };
  head?: { appendChild?(node: object): void } | null;
  body?: { appendChild?(node: object): void; removeChild?(node: object): void } | null;
  querySelector(selector: string): WebAttributeElement | null;
  querySelectorAll(selector: string): ArrayLike<WebAttributeElement>;
  createElement?(tag: string): WebAttributeElement;
  createRange?(): {
    setStart(node: object, offset: number): void;
    setEnd(node: object, offset: number): void;
    getBoundingClientRect(): { top: number; left: number; width: number; height: number };
  };
  defaultView?: {
    MouseEvent?: new (type: string, init?: Record<string, unknown>) => object;
    getComputedStyle?(el: object): { [name: string]: string };
  } | null;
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
    "[role='table'] [role='row']>:last-child [role='cell']>.nsh-border," +
    "[role='table'] [role='row']>:last-child [role='columnheader']>.nsh-border{border-right-width:0 !important;border-left-width:0 !important}" +
    "li:has([data-testid='astryx-list-item-marker']) [data-testid='astryx-list-fallback-marker']{display:none !important}";
  doc.head.appendChild?.(style);
}

function reflowBreakAll(
  doc: WebAttributeDocument,
  root: WebAttributeElement,
  textElement: WebAttributeElement,
  runs: WebAttributeElement[],
): void {
  if (!runs.length) return;
  const view = doc.defaultView;
  if (!view?.getComputedStyle || typeof doc.createRange !== "function") return;
  const first = runs[0] as unknown as {
    className?: string;
    style?: WebAttributeStyle;
    getBoundingClientRect?(): { width: number; height: number };
  };
  const textElementAny = textElement as unknown as {
    _textLabel?: string;
    _astryxBreakAllKey?: string;
    style?: WebAttributeStyle;
    getBoundingClientRect?(): { width: number };
  };
  const rawText = textElement.getAttribute("aria-label") || textElementAny._textLabel || "";
  const text = rawText.replace(/\u200b/g, "");
  if (!text) return;
  const computed = view.getComputedStyle(runs[0]);
  const lineHeight =
    parseFloat(first.style?.lineHeight || "") ||
    parseFloat(computed.lineHeight || "") ||
    parseFloat(computed.fontSize || "14") * 1.2;
  const width =
    parseFloat(textElementAny.style?.width || "") ||
    textElementAny.getBoundingClientRect?.().width ||
    0;
  if (width <= 0) return;
  const key = `${text}|${Math.round(width * 100)}|${Math.round(lineHeight * 100)}`;
  if (textElementAny._astryxBreakAllKey === key) return;
  const measure = doc.createElement?.("div");
  const body = doc.body;
  if (!measure || !body?.appendChild) return;
  const style = measure.style;
  if (!style) return;
  const fontKeys = [
    "fontFamily",
    "fontSize",
    "fontWeight",
    "fontStyle",
    "letterSpacing",
    "fontVariantNumeric",
    "direction",
  ];
  for (const name of fontKeys) {
    const value = computed[name];
    if (value) (style as Record<string, string | undefined>)[name] = value;
  }
  style.whiteSpace = "normal";
  style.wordBreak = "break-all";
  style.overflowWrap = "break-word";
  style.width = `${width}px`;
  style.position = "absolute";
  style.visibility = "hidden";
  style.left = "-9999px";
  style.top = "0px";
  const measureAny = measure as unknown as { textContent?: string };
  body.appendChild(measure);
  measureAny.textContent = text;
  const node = measure.firstChild;
  const range = doc.createRange();
  if (!node || !range) {
    body.removeChild?.(measure);
    return;
  }
  const lines: Array<{ top: number; text: string }> = [];
  let current: { top: number | null; text: string } = { top: null, text: "" };
  for (let index = 0; index < text.length; ) {
    const code = text.codePointAt(index) ?? 0;
    const length = code > 0xffff ? 2 : 1;
    range.setStart(node, index);
    range.setEnd(node, index + length);
    const rect = range.getBoundingClientRect();
    if (current.top === null) {
      current.top = rect.top;
    } else if (rect.top > current.top + Math.max(1, lineHeight * 0.5)) {
      if (current.text) lines.push({ top: current.top, text: current.text });
      current = { top: rect.top, text: "" };
    }
    current.text += text.slice(index, index + length);
    index += length;
  }
  if (current.text && current.top !== null) lines.push({ top: current.top, text: current.text });
  body.removeChild?.(measure);
  if (!lines.length) return;
  textElementAny._astryxBreakAllKey = key;
  for (const run of runs) run.remove?.();
  const className = first.className || "nsh-run";
  const lineTop = first.style?.lineHeight
    ? parseFloat(first.style.lineHeight) || lineHeight
    : lineHeight;
  const templateTop = parseFloat(first.style?.top || "0") || 0;
  const baseLineTop = lines[0].top;
  for (const line of lines) {
    const span = doc.createElement?.("span");
    if (!span) continue;
    span.setAttribute("class", className);
    if (span.style) {
      span.style.position = "absolute";
      span.style.left = first.style?.left || "0px";
      span.style.lineHeight = first.style?.lineHeight || `${lineHeight}px`;
      span.style.top = `${templateTop + line.top - baseLineTop}px`;
    }
    (span as unknown as { textContent?: string }).textContent = line.text;
    textElement.appendChild?.(span);
  }
  const totalHeight = lines.length * lineHeight;
  if (textElement.style) textElement.style.height = `${totalHeight}px`;
  if (root.style) root.style.height = `${totalHeight}px`;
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
          const targetMarker = root.querySelector?.("[data-testid^='astryx-item-delegate-target:']") ?? null;
          const raw = targetMarker?.getAttribute("data-testid") ?? "";
          const parts = raw.slice("astryx-item-delegate-target:".length).split(":");
          const targetId = Number(parts[0] || "0");
          const disabled = parts[1] === "1";
          if (disabled || !Number.isFinite(targetId) || targetId < 0) return;
          if (root.getAttribute("aria-disabled") === "true") return;
          const eventTarget = event.target;
          const interactiveSelector =
            "input,button,a,[role='checkbox'],[role='radio'],[role='switch'],[role='button'],[role='link']";
          const direct = eventTarget?.closest?.(interactiveSelector) ?? null;
          if (direct && direct !== root && root.contains?.(direct)) return;
          let control: WebAttributeElement | null = null;
          if (targetId > 0) {
            const nodes = doc.querySelectorAll("*");
            for (let n = 0; n < nodes.length; n++) {
              if ((nodes[n] as unknown as { _id?: number })._id === targetId) {
                control = nodes[n];
                break;
              }
            }
          } else {
            control = root.querySelector?.(interactiveSelector) ?? null;
          }
          if (!control || control === root || !root.contains?.(control)) return;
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
        const tagUpper = tag.toUpperCase();
        if (!tag) continue;
        if (el.tagName === tagUpper) continue;
        const kids = el.children;
        if (!kids) continue;
        let wrapper: WebAttributeElement | null = null;
        for (let k = 0; k < kids.length; k++) {
          if (kids[k].tagName === tagUpper && kids[k].getAttribute("data-astryx-tag-wrapper") === tag) {
            wrapper = kids[k];
            break;
          }
        }
        if (!wrapper) {
          wrapper = doc.createElement?.(tag) ?? null;
          if (!wrapper) continue;
          wrapper.setAttribute("data-astryx-tag-wrapper", tag);
          if (wrapper.style) wrapper.style.display = "contents";
          el.appendChild?.(wrapper);
        }
        const snapshot: WebAttributeElement[] = [];
        for (let k = 0; k < kids.length; k++) {
          if (kids[k] !== wrapper) snapshot.push(kids[k]);
        }
        for (const kid of snapshot) wrapper.appendChild?.(kid);
      } else if (id.startsWith("astryx-word-break:")) {
        const value = id.slice("astryx-word-break:".length);
        const root = el.parentElement;
        if (!root?.style) continue;
        root.style.wordBreak = value === "break-all" ? "break-all" : "normal";
        root.style.overflowWrap = "break-word";
        if (value === "break-all") {
          const textElement = root.querySelector?.(".nsh-autoselect, .nsh-selectable") ?? root;
          const runs: WebAttributeElement[] = [];
          const found = textElement.querySelectorAll?.(".nsh-run");
          if (found) {
            for (let r = 0; r < found.length; r++) runs.push(found[r]);
          }
          reflowBreakAll(doc, root, textElement, runs);
        }
      } else if (id === "astryx-text-label") {
        const root = el.parentElement;
        if (!root) continue;
        const kids = root.children;
        if (!kids) continue;
        let label: WebAttributeElement | null = null;
        for (let k = 0; k < kids.length; k++) {
          if (kids[k].tagName === "LABEL" && kids[k].getAttribute("data-astryx-text-label") === "") {
            label = kids[k];
            break;
          }
        }
        if (!label) {
          label = doc.createElement?.("label") ?? null;
          if (!label) continue;
          label.setAttribute("data-astryx-text-label", "");
          if (label.style) label.style.display = "contents";
          root.appendChild?.(label);
        }
        const snapshot: WebAttributeElement[] = [];
        for (let k = 0; k < kids.length; k++) {
          const kid = kids[k];
          if (kid === label || kid === el) continue;
          if (kid.getAttribute("data-testid")) continue;
          snapshot.push(kid);
        }
        for (const kid of snapshot) label.appendChild?.(kid);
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
