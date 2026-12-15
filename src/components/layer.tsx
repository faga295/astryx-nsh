import { cleanup, context, effect, signal, type JSX, type ViewRef } from "nsh";
import { ToastViewport } from "astryx-nsh/Toast";
import {
  LayerProvider as NativeLayerProvider,
  NativeLayerSurface,
  type AccessibilityRole,
  type LayerAlignment,
  type LayerInset as NativeLayerInset,
  type LayerPlacement,
  type LayerToastConfig,
  type LayerTouchTrigger,
} from "astryx-nsh/native";

export type {
  LayerAlignment,
  LayerPlacement,
  LayerToastConfig,
  LayerTouchTrigger,
};

export interface LayerInset {
  blockStart?: number | string;
  blockEnd?: number | string;
  inlineStart?: number | string;
  inlineEnd?: number | string;
}

export interface LayerContextValue {
  /** Toast configuration from the root LayerProvider. */
  toastConfig: LayerToastConfig;
  /** Viewport edge insets declared for persistent chrome bars. */
  inset: LayerInset | undefined;
  /** Distinguishes a real LayerProvider from the absent fallback. */
  isProvider: true;
}

export interface LayerProviderProps {
  children?: JSX.Element;
  /** Toast configuration. Ignored by nested providers so the root owns toasts. */
  toast?: LayerToastConfig;
  /** Persistent viewport edge insets cleared by anchored layers and toasts. */
  inset?: LayerInset;
}

export const LayerContext = context<LayerContextValue | null>(null);

/** Read the nearest LayerProvider context, or null when no provider is mounted. */
export function useLayerContext(): LayerContextValue | null {
  return LayerContext();
}

const DEFAULT_TOAST_CONFIG: LayerToastConfig = {};

function parseInsetLength(value: number | string | undefined): number | `${number}%` | undefined {
  if (value === undefined || value === null || value === "") return undefined;
  if (typeof value === "number") {
    return Number.isFinite(value) ? value : undefined;
  }
  const trimmed = value.trim().toLowerCase();
  if (trimmed.endsWith("%")) {
    const numeric = Number.parseFloat(trimmed);
    return Number.isFinite(numeric) ? (`${numeric}%` as `${number}%`) : undefined;
  }
  const match = trimmed.match(/^(-?[\d.]+)\s*(px|rem|em|pt)?$/);
  if (!match) return undefined;
  const numeric = Number.parseFloat(match[1]);
  if (!Number.isFinite(numeric)) return undefined;
  const unit = match[2];
  if (unit === "rem" || unit === "em") return numeric * 16;
  return numeric;
}

function normalizeLayerInset(inset: LayerInset | undefined): NativeLayerInset | undefined {
  if (!inset) return undefined;
  const normalized: Record<string, number | string> = {};
  const blockStart = parseInsetLength(inset.blockStart);
  const blockEnd = parseInsetLength(inset.blockEnd);
  const inlineStart = parseInsetLength(inset.inlineStart);
  const inlineEnd = parseInsetLength(inset.inlineEnd);
  if (blockStart !== undefined) normalized.blockStart = blockStart;
  if (blockEnd !== undefined) normalized.blockEnd = blockEnd;
  if (inlineStart !== undefined) normalized.inlineStart = inlineStart;
  if (inlineEnd !== undefined) normalized.inlineEnd = inlineEnd;
  return normalized as unknown as NativeLayerInset;
}

export function LayerProvider(props: LayerProviderProps): JSX.Element {
  const existing = useLayerContext();

  if (existing) {
    if (props.inset == null) {
      return <>{props.children}</>;
    }
    const nestedValue: LayerContextValue = {
      get toastConfig() {
        return existing.toastConfig;
      },
      get inset() {
        return props.inset;
      },
      isProvider: true,
    };
    return (
      <LayerContext.Provider value={nestedValue}>
        <NativeLayerProvider inset={normalizeLayerInset(props.inset)}>
          {props.children}
        </NativeLayerProvider>
      </LayerContext.Provider>
    );
  }

  const rootValue: LayerContextValue = {
    get toastConfig() {
      return props.toast ?? DEFAULT_TOAST_CONFIG;
    },
    get inset() {
      return props.inset;
    },
    isProvider: true,
  };

  return (
    <LayerContext.Provider value={rootValue}>
      <NativeLayerProvider
        toast={props.toast}
        inset={normalizeLayerInset(props.inset)}
      >
        <ToastViewport>{props.children}</ToastViewport>
      </NativeLayerProvider>
    </LayerContext.Provider>
  );
}

const LayerDepthContext = context<number>(0);

/** Increment overlay nesting depth for descendant layers. */
export function LayerDepthProvider(props: {
  children?: JSX.Element;
}): JSX.Element {
  const depth = LayerDepthContext();
  return (
    <LayerDepthContext.Provider value={depth + 1}>
      {props.children}
    </LayerDepthContext.Provider>
  );
}

export type LayerEscapeBehavior = "close" | "block";

export interface UseLayerDismissalOptions {
  isActive: boolean;
  onDismiss: () => void;
  escapeBehavior?: LayerEscapeBehavior;
  getContainer?: () => unknown;
  isPresent?: () => boolean;
  isEnabled?: boolean;
}

export interface UseLayerDismissalReturn {
  shouldDismissOnCloseRequest: () => boolean;
}

interface RegisteredDismissal {
  token: object;
  depth: number;
  order: number;
  behavior: LayerEscapeBehavior;
  isPresent: () => boolean;
  dismiss: () => void;
}

let dismissalOrder = 0;
const dismissalStack: RegisteredDismissal[] = [];
let keyListenerAttached = false;

function topmostEntry(): RegisteredDismissal | null {
  let best: RegisteredDismissal | null = null;
  for (const entry of dismissalStack) {
    if (!entry.isPresent()) continue;
    if (
      !best ||
      entry.depth > best.depth ||
      (entry.depth === best.depth && entry.order > best.order)
    ) {
      best = entry;
    }
  }
  return best;
}

function handleDocumentEscape(event: { key?: string; defaultPrevented?: boolean }) {
  if (event.defaultPrevented || event.key !== "Escape") return;
  const top = topmostEntry();
  if (!top) return;
  if (top.behavior === "close") {
    top.dismiss();
  }
}

function syncDocumentListener() {
  const doc = (globalThis as { document?: { addEventListener?: Function; removeEventListener?: Function } }).document;
  if (!doc || typeof doc.addEventListener !== "function") return;
  if (dismissalStack.length > 0 && !keyListenerAttached) {
    doc.addEventListener("keydown", handleDocumentEscape);
    keyListenerAttached = true;
  } else if (dismissalStack.length === 0 && keyListenerAttached) {
    doc.removeEventListener?.("keydown", handleDocumentEscape);
    keyListenerAttached = false;
  }
}

/** Register an overlay in the shared depth-ordered Escape dismissal stack. */
export function useLayerDismissal(
  options: UseLayerDismissalOptions,
): UseLayerDismissalReturn {
  const depth = LayerDepthContext();
  let currentToken: object | null = null;

  const unregister = () => {
    if (!currentToken) return;
    const idx = dismissalStack.findIndex((e) => e.token === currentToken);
    if (idx !== -1) {
      dismissalStack.splice(idx, 1);
      syncDocumentListener();
    }
    currentToken = null;
  };

  effect(() => {
    const active = options.isActive && (options.isEnabled ?? true);
    if (!active) {
      unregister();
      return;
    }
    const token = {};
    currentToken = token;
    dismissalStack.push({
      token,
      depth,
      order: ++dismissalOrder,
      behavior: options.escapeBehavior ?? "close",
      isPresent: () => options.isPresent?.() ?? true,
      dismiss: () => options.onDismiss(),
    });
    syncDocumentListener();
    return unregister;
  });

  cleanup(unregister);

  return {
    shouldDismissOnCloseRequest: () => {
      if (!currentToken) return false;
      const top = topmostEntry();
      return top !== null && top.token === currentToken;
    },
  };
}

export interface ContextRenderProps {
  positioning?: "anchor" | "custom";
  placement?: LayerPlacement;
  alignment?: LayerAlignment;
  offset?: number | string;
  role?: string;
  "aria-label"?: string;
  className?: string;
  style?: Record<string, unknown>;
  as?: "div" | "span";
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
}

export interface FixedRenderProps {
  x: number;
  y: number;
  role?: string;
  "aria-label"?: string;
  className?: string;
  style?: Record<string, unknown>;
}

interface BaseLayerOptions {
  onShow?: () => void;
  onHide?: () => void;
  lightDismiss?: boolean;
}

export interface ContextLayerOptions extends BaseLayerOptions {
  mode: "context";
  lazyMount?: boolean;
}

export interface FixedLayerOptions extends BaseLayerOptions {
  mode: "fixed";
}

export interface ContextLayerReturn {
  ref: (node: ViewRef | null | undefined) => void;
  anchorId: string;
  show: () => void;
  hide: () => void;
  readonly isOpen: boolean;
  id: string;
  render: (children: JSX.Element, props?: ContextRenderProps) => JSX.Element;
}

export interface FixedLayerReturn {
  ref: undefined;
  show: () => void;
  hide: () => void;
  readonly isOpen: boolean;
  id: string;
  render: (children: JSX.Element, props: FixedRenderProps) => JSX.Element;
}

let nextLayerId = 0;

function parseOffset(offset: number | string | undefined): number {
  if (typeof offset === "number" && Number.isFinite(offset)) {
    return offset;
  }
  if (typeof offset === "string") {
    const parsed = Number.parseFloat(offset);
    if (Number.isFinite(parsed)) {
      return parsed;
    }
  }
  return 0;
}

const KNOWN_ROLES = new Set<string>([
  "none", "button", "link", "search", "textbox", "image", "imagebutton",
  "keyboardkey", "text", "adjustable", "header", "summary", "alert",
  "checkbox", "combobox", "menu", "menubar", "menuitem", "progressbar",
  "radio", "radiogroup", "scrollbar", "spinbutton", "switch", "tab",
  "tablist", "timer", "toolbar", "list", "grid", "table", "row", "cell",
  "columnheader", "rowgroup", "listbox", "option", "group", "region",
  "navigation", "tree", "treeitem", "menuitemcheckbox", "menuitemradio",
  "dialog", "alertdialog", "tabpanel",
]);

function mapRole(role: string | undefined): AccessibilityRole | undefined {
  if (!role) return undefined;
  const lower = role.toLowerCase();
  if (KNOWN_ROLES.has(lower)) {
    return lower as AccessibilityRole;
  }
  return undefined;
}

export function useLayer(options: ContextLayerOptions): ContextLayerReturn;
export function useLayer(options: FixedLayerOptions): FixedLayerReturn;
export function useLayer(
  options: ContextLayerOptions | FixedLayerOptions,
): ContextLayerReturn | FixedLayerReturn {
  const seq = ++nextLayerId;
  const lazyMount = "lazyMount" in options ? (options as ContextLayerOptions).lazyMount ?? false : false;
  const id = `astryx-layer-${seq}`;
  const anchorId = `--astryx-anchor-${seq}`;
  const isOpen = signal(false);
  const anchorNode = signal<ViewRef | null>(null);

  const show = () => {
    if (!isOpen()) {
      isOpen.set(true);
      options.onShow?.();
    }
  };

  const hide = () => {
    if (isOpen()) {
      isOpen.set(false);
      options.onHide?.();
    }
  };

  if (options.mode === "fixed") {
    const render = (
      children: JSX.Element,
      renderProps: FixedRenderProps,
    ): JSX.Element => (
      <NativeLayerSurface
        isOpen={isOpen()}
        mode="fixed"
        x={renderProps.x}
        y={renderProps.y}
        lightDismiss={options.lightDismiss ?? false}
        role={mapRole(renderProps.role)}
        label={renderProps["aria-label"]}
        className={renderProps.className}
        style={renderProps.style}
        onHide={hide}
      >
        <LayerDepthProvider>{children}</LayerDepthProvider>
      </NativeLayerSurface>
    );

    return {
      ref: undefined,
      id,
      show,
      hide,
      get isOpen() {
        return isOpen();
      },
      render,
    };
  }

  const ref = (node: ViewRef | null | undefined) => {
    anchorNode.set(node ?? null);
  };

  const render = (
    children: JSX.Element,
    renderProps?: ContextRenderProps,
  ): JSX.Element => (
    <NativeLayerSurface
      isOpen={isOpen()}
      mode="context"
      anchorRef={anchorNode() ?? undefined}
      placement={renderProps?.placement ?? "below"}
      alignment={renderProps?.alignment ?? "start"}
      offset={parseOffset(renderProps?.offset)}
      positioning={renderProps?.positioning}
      lazyMount={lazyMount}
      lightDismiss={options.lightDismiss ?? false}
      role={mapRole(renderProps?.role)}
      label={renderProps?.["aria-label"]}
      className={renderProps?.className}
      style={renderProps?.style}
      as={renderProps?.as}
      onMouseEnter={renderProps?.onMouseEnter}
      onMouseLeave={renderProps?.onMouseLeave}
      onHide={hide}
    >
      <LayerDepthProvider>{children}</LayerDepthProvider>
    </NativeLayerSurface>
  );

  return {
    ref,
    anchorId,
    id,
    show,
    hide,
    get isOpen() {
      return isOpen();
    },
    render,
  };
}


/**
 * Direction-aware layer entrance animation descriptors mirrored from upstream
 * `layerAnimations.stylex.ts`. Native layers use the same duration/easing and
 * directional travel through the Rust `layer_enter_style` primitive.
 */
export const layerAnimations = {
  below: { placement: "below", duration: 165, easing: "standard", travel: 8, scale: 0.95 },
  above: { placement: "above", duration: 165, easing: "standard", travel: 8, scale: 0.95 },
  start: { placement: "start", duration: 165, easing: "standard", travel: 8, scale: 0.95 },
  end: { placement: "end", duration: 165, easing: "standard", travel: 8, scale: 0.95 },
} as const;
