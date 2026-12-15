import { effect } from "nsh";
import type { JSX } from "nsh";
import {
  VisuallyHidden as NativeVisuallyHidden,
  type VisuallyHiddenProps as NativeVisuallyHiddenProps,
} from "astryx-nsh/native";

export type VisuallyHiddenProps = Omit<NativeVisuallyHiddenProps, "role"> & {
  role?: NativeVisuallyHiddenProps["role"] | "status";
  "aria-label"?: string;
  "aria-description"?: string;
  "aria-live"?: "off" | "none" | "polite" | "assertive";
  "aria-hidden"?: boolean | "true" | "false";
  "aria-level"?: number;
  "data-testid"?: string;
  [key: `data-${string}`]: unknown;
  [key: `aria-${string}`]: unknown;
};

interface VisuallyHiddenDomNode {
  setAttribute?: (name: string, value: string) => void;
  removeAttribute?: (name: string) => void;
  style?: { setProperty?: (name: string, value: string) => void };
  querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
  firstElementChild?: VisuallyHiddenDomNode | null;
}

let nextVisuallyHiddenId = 0;

function hostDocument():
  | {
      querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
    }
  | undefined {
  const g = globalThis as {
    document?: {
      querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
    };
    parent?: {
      document?: {
        querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
      };
    };
  };
  return g.parent?.document ?? g.document;
}

function ariaBoolean(value: unknown): boolean | undefined {
  if (value === undefined || value === null) return undefined;
  if (typeof value === "boolean") return value;
  if (value === "true") return true;
  if (value === "false") return false;
  return undefined;
}

function resolvedCallerTestId(props: VisuallyHiddenProps): string | undefined {
  const value = props.testID ?? props["data-testid"];
  if (value === undefined || value === null || value === "") return undefined;
  return String(value);
}

function resolvedLive(props: VisuallyHiddenProps): string | undefined {
  const explicit = props.accessibilityLiveRegion;
  if (explicit !== undefined && explicit !== null) return String(explicit);
  const live = props["aria-live"];
  if (live === "assertive" || live === "polite") return live;
  if (live === "off" || live === "none") return "none";
  return undefined;
}

function resolvedHidden(props: VisuallyHiddenProps): boolean | undefined {
  if (
    props.accessibilityElementsHidden !== undefined &&
    props.accessibilityElementsHidden !== null
  ) {
    return props.accessibilityElementsHidden;
  }
  return ariaBoolean(props["aria-hidden"]);
}

function resolvedLevel(props: VisuallyHiddenProps): number | undefined {
  const level = props["aria-level"] ?? props.accessibilityLevel;
  if (level === undefined || level === null) return undefined;
  const numeric = Number(level);
  return Number.isFinite(numeric) ? numeric : undefined;
}

function resolvedRole(
  props: VisuallyHiddenProps,
): NativeVisuallyHiddenProps["role"] | undefined {
  const role = props.role;
  if (role === "status") return "text";
  return role as NativeVisuallyHiddenProps["role"] | undefined;
}

/** Expose content to assistive technology while visually hiding it. */
export function VisuallyHidden(props: VisuallyHiddenProps): JSX.Element {
  const seq = ++nextVisuallyHiddenId;
  const internalId = `astryx-vh-${seq}`;
  const marker = `astryx-vh-marker-${seq}`;
  const propsRecord = props as unknown as Record<string, unknown>;

  const syncDom = () => {
    const doc = hostDocument();
    let host = doc?.querySelector?.(`[data-astryx-vh="${marker}"]`);
    const callerTestId = resolvedCallerTestId(props);
    if (!host) {
      const lookupId = callerTestId ?? internalId;
      host = doc?.querySelector?.(`[data-testid="${lookupId}"]`);
      if (!host) return;
      host.setAttribute?.("data-astryx-vh", marker);
      if (callerTestId === undefined) {
        host.removeAttribute?.("data-testid");
      }
    }
    const el = host.firstElementChild ?? host;
    if (el !== host) host.removeAttribute?.("data-testid");
    el.style?.setProperty?.("margin", "-1px");
    el.style?.setProperty?.("clip", "rect(0, 0, 0, 0)");
    const id = props.id;
    if (id != null && id !== "") el.setAttribute?.("id", String(id));
    else el.removeAttribute?.("id");
    const role = props.role as string | undefined;
    if (role != null && role !== "none") {
      el.setAttribute?.("role", role);
    } else if (role === "none") {
      el.removeAttribute?.("role");
    }
    const testId = props["data-testid"] ?? props.testID;
    if (testId != null && testId !== "") el.setAttribute?.("data-testid", String(testId));
    else el.removeAttribute?.("data-testid");
    for (const key of Object.keys(propsRecord)) {
      if (!key.startsWith("aria-") && !key.startsWith("data-")) continue;
      const value = propsRecord[key];
      if (value == null || value === false) el.removeAttribute?.(key);
      else el.setAttribute?.(key, String(value));
    }
  };

  effect(() => {
    // Read reactive props so DOM attributes follow updates.
    for (const key of Object.keys(propsRecord)) {
      void propsRecord[key];
    }
    void props.id;
    void props.role;
    void props.testID;
    void props["data-testid"];
    const timer = setTimeout(syncDom, 0);
    return () => clearTimeout(timer);
  });

  const onLayout = (event?: unknown) => {
    syncDom();
    const callback = (props as { onLayout?: (event: unknown) => void }).onLayout;
    if (callback) {
      setTimeout(() => callback(event), 0);
    }
  };

  const nativeProps = {
    get id() {
      return props.id;
    },
    get as() {
      return props.as;
    },
    get role() {
      return resolvedRole(props);
    },
    get accessibilityLabel() {
      return props.accessibilityLabel ?? props["aria-label"];
    },
    get accessibilityDescription() {
      return props.accessibilityDescription ?? props["aria-description"];
    },
    get accessibilityLiveRegion() {
      return resolvedLive(props);
    },
    get accessibilityElementsHidden() {
      return resolvedHidden(props);
    },
    get accessibilityLevel() {
      return resolvedLevel(props);
    },
    get testID() {
      return resolvedCallerTestId(props) ?? internalId;
    },
    get key() {
      return (props as { key?: unknown }).key;
    },
    get ref() {
      return (props as { ref?: unknown }).ref;
    },
    get style() {
      return (props as { style?: unknown }).style;
    },
    get class() {
      return (props as { class?: unknown }).class;
    },
    get xstyle() {
      return props.xstyle;
    },
    get classList() {
      return (props as { classList?: unknown }).classList;
    },
    get accessible() {
      return props.accessible;
    },
    get accessibilityHint() {
      return props.accessibilityHint;
    },
    get accessibilityState() {
      return props.accessibilityState;
    },
    get accessibilityValue() {
      return props.accessibilityValue;
    },
    get importantForAccessibility() {
      return props.importantForAccessibility;
    },
    get accessibilityActions() {
      return props.accessibilityActions;
    },
    get accessibilityActiveDescendant() {
      return props.accessibilityActiveDescendant;
    },
    get accessibilityControls() {
      return props.accessibilityControls;
    },
    get accessibilityDescribedBy() {
      return props.accessibilityDescribedBy;
    },
    get tooltip() {
      return props.tooltip;
    },
    get focusable() {
      return props.focusable;
    },
    get onMouseEnter() {
      return props.onMouseEnter;
    },
    get onMouseMove() {
      return props.onMouseMove;
    },
    get onMouseLeave() {
      return props.onMouseLeave;
    },
    get onMouseUp() {
      return props.onMouseUp;
    },
    get onContextMenu() {
      return props.onContextMenu;
    },
    get onAccessibilityAction() {
      return props.onAccessibilityAction;
    },
    get onFileDragEnter() {
      return props.onFileDragEnter;
    },
    get onFileDragLeave() {
      return props.onFileDragLeave;
    },
    get onFileDrop() {
      return props.onFileDrop;
    },
    get ios() {
      return props.ios;
    },
    get android() {
      return props.android;
    },
    get macos() {
      return props.macos;
    },
    get windows() {
      return props.windows;
    },
    get desktop() {
      return props.desktop;
    },
    get web() {
      return props.web;
    },
    get onLayout() {
      return onLayout;
    },
    get children() {
      return props.children;
    },
  };

  return (NativeVisuallyHidden as unknown as (p: typeof nativeProps) => JSX.Element)(
    nativeProps,
  );
}
