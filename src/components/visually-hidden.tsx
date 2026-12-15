import { effect } from "nsh";
import type { JSX } from "nsh";
import {
  VisuallyHidden as NativeVisuallyHidden,
  type VisuallyHiddenProps as NativeVisuallyHiddenProps,
} from "astryx-nsh/native";

export type VisuallyHiddenProps = NativeVisuallyHiddenProps & {
  "aria-label"?: string;
  "aria-description"?: string;
  "aria-live"?: "off" | "none" | "polite" | "assertive";
  "aria-hidden"?: boolean | "true" | "false";
  "aria-level"?: number;
  "data-testid"?: string;
};

interface VisuallyHiddenDomNode {
  setAttribute?: (name: string, value: string) => void;
  removeAttribute?: (name: string) => void;
  style?: { setProperty?: (name: string, value: string) => void };
  querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
}

let nextVisuallyHiddenId = 0;

function hostDocument(): {
  querySelector?: (selector: string) => {
    setAttribute?: (name: string, value: string) => void;
    removeAttribute?: (name: string) => void;
    style?: { setProperty?: (name: string, value: string) => void };
    querySelector?: (selector: string) => VisuallyHiddenDomNode | null;
  } | null;
} | undefined {
  const g = globalThis as {
    document?: {
      querySelector?: (selector: string) => {
        setAttribute?: (name: string, value: string) => void;
        removeAttribute?: (name: string) => void;
      } | null;
    };
    parent?: {
      document?: {
        querySelector?: (selector: string) => {
          setAttribute?: (name: string, value: string) => void;
          removeAttribute?: (name: string) => void;
        } | null;
      };
    };
  };
  return g.parent?.document ?? g.document;
}

function ariaBoolean(value: boolean | "true" | "false" | undefined): boolean | undefined {
  if (value === undefined) return undefined;
  return value === true || value === "true";
}

/** Expose content to assistive technology while visually hiding it. */
export function VisuallyHidden(props: VisuallyHiddenProps): JSX.Element {
  const internalId = `astryx-vh-${++nextVisuallyHiddenId}`;
  const marker = `astryx-vh-marker-${nextVisuallyHiddenId}`;
  const live = props["aria-live"];
  const accessibilityLiveRegion =
    props.accessibilityLiveRegion ??
    (live === "assertive"
      ? "assertive"
      : live === "polite"
        ? "polite"
        : live === "off" || live === "none"
          ? "none"
          : undefined);
  const hidden = ariaBoolean(props["aria-hidden"]);
  const level = props["aria-level"] ?? props.accessibilityLevel;

  const syncDom = () => {
    const doc = hostDocument();
    let host = doc?.querySelector?.(`[data-astryx-vh="${marker}"]`);
    if (!host) {
      host = doc?.querySelector?.(`[data-testid="${internalId}"]`);
      if (!host) return;
      host.setAttribute?.("data-astryx-vh", marker);
      host.removeAttribute?.("data-testid");
    }
    const el = host.querySelector?.("[role]") ?? host;
    el.style?.setProperty?.("margin", "-1px");
    el.style?.setProperty?.("clip", "rect(0, 0, 0, 0)");
    const id = props.id;
    if (id != null && id !== "") el.setAttribute?.("id", String(id));
    else el.removeAttribute?.("id");
    if (props.role != null && props.role !== "none") {
      el.setAttribute?.("role", String(props.role));
    }
    const testId = props["data-testid"] ?? props.testID;
    if (testId != null && testId !== "") el.setAttribute?.("data-testid", String(testId));
    else el.removeAttribute?.("data-testid");
    for (const key of Object.keys(props as unknown as Record<string, unknown>)) {
      if (!key.startsWith("aria-") && !key.startsWith("data-")) continue;
      const value = (props as unknown as Record<string, unknown>)[key];
      if (value == null || value === false) el.removeAttribute?.(key);
      else el.setAttribute?.(key, String(value));
    }
  };

  effect(() => {
    // Read reactive props so DOM attributes follow updates.
    void props.id;
    void props["aria-label"];
    void props["aria-live"];
    void props["aria-hidden"];
    void props["data-testid"];
    const timer = setTimeout(syncDom, 0);
    return () => clearTimeout(timer);
  });

  const roleValue = props.role as string | undefined;
  const nativeRole = (roleValue === "status" ? "text" : props.role) as
    | NativeVisuallyHiddenProps["role"]
    | undefined;
  return (
    <NativeVisuallyHidden
      id={props.id}
      as={props.as}
      role={nativeRole}
      accessibilityLabel={props.accessibilityLabel ?? props["aria-label"]}
      accessibilityDescription={
        props.accessibilityDescription ?? props["aria-description"]
      }
      accessibilityLiveRegion={accessibilityLiveRegion}
      accessibilityElementsHidden={
        hidden ?? props.accessibilityElementsHidden
      }
      accessibilityLevel={level}
      testID={internalId}
      xstyle={props.xstyle}
      onLayout={syncDom}
    >
      {props.children}
    </NativeVisuallyHidden>
  );
}
