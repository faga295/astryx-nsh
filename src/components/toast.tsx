import { cleanup, context, signal, untracked, View, type JSX } from "nsh";
import {
  Toast as NativeToast,
  ToastViewport as NativeToastViewport,
  type LayerToastInset,
  type LayerToastPosition,
  type ToastContent,
  type ToastDismissReason,
  type ToastProps as NativeToastProps,
  type ToastType,
  type ToastViewportProps as NativeToastViewportProps,
} from "astryx-nsh/native";
import { useLayerContext } from "astryx-nsh/Layer";
import { InternationalizationContext } from "astryx-nsh/i18n";

export type { ToastContent, ToastDismissReason, ToastType };

export type ToastPosition = LayerToastPosition;
export type ToastInset = LayerToastInset;
export type ToastCollisionBehavior = "overwrite" | "ignore";

export type ToastDismissFn = () => void;

export type ToastContentRenderProps = ToastContent;
export type ToastContentRenderFn = (toast: ToastContentRenderProps) => JSX.Element;

export interface ToastOptions {
  /** Primary message content. */
  body: JSX.Element;
  /** Toast status type controlling color. Defaults to `"info"`. */
  type?: ToastType;
  /** Whether the toast auto-dismisses. Defaults to `true` for `"info"`, `false` for `"error"`. */
  isAutoHide?: boolean;
  /** Duration in ms before auto-dismiss. Defaults to `5000`. */
  autoHideDuration?: number;
  /** Trailing content rendered beside the dismiss button. */
  endContent?: JSX.Element | null;
  /** Replaces the toast card's inner layout with a custom renderer. */
  renderContent?: ToastContentRenderFn | null;
  /** Unique identifier for deduplication. */
  uniqueID?: string;
  /** Behavior when a toast with matching `uniqueID` already exists. Defaults to `"overwrite"`. */
  collisionBehavior?: ToastCollisionBehavior;
  /** Callback fired when the toast is dismissed. */
  onHide?: (reason: ToastDismissReason) => void;
}

export type ShowToastFn = (options: ToastOptions) => ToastDismissFn;

export type ToastProps = Omit<
  NativeToastProps,
  "type" | "isAutoHide" | "autoHideDuration" | "gestureDirection"
> & {
  /** Toast status type controlling color. Defaults to `"info"`. */
  type?: ToastType;
  /** Whether the toast auto-dismisses. Defaults to `true` for `"info"`, `false` for `"error"`. */
  isAutoHide?: boolean;
  /** Duration in ms before auto-dismiss. Defaults to `5000`. */
  autoHideDuration?: number;
  /** Swipe dismissal axis direction (`1` down, `-1` up). Defaults to `1`. */
  gestureDirection?: number;
};

export type ToastViewportProps = Omit<
  NativeToastViewportProps,
  "__overlayContent" | "__overlayOpen"
>;

interface ToastEntry {
  id: string;
  rowKey: string;
  revision: number;
  options: ToastOptions;
}

interface ToastContextValue {
  addToast: (entry: ToastEntry) => boolean;
  removeToast: (id: string, reason: ToastDismissReason) => void;
}

const ToastContext = context<ToastContextValue | null>(null);

let nextToastSeq = 0;
let activeFallbackHost: ToastContextValue | null = null;

function generateToastId(): string {
  nextToastSeq += 1;
  return `astryx-toast-${nextToastSeq}`;
}

const TOAST_OVERRIDE_KEYS = new Set([
  "type",
  "isAutoHide",
  "autoHideDuration",
  "gestureDirection",
]);

const VIEWPORT_OVERRIDE_KEYS = new Set([
  "position",
  "maxVisible",
  "inset",
  "children",
  "__overlayContent",
  "__overlayOpen",
]);

function forwardProps<T extends object>(
  props: T,
  skip: ReadonlySet<string>,
): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  const descriptors = Object.getOwnPropertyDescriptors(props);
  for (const key of Object.keys(descriptors)) {
    if (!skip.has(key)) {
      Object.defineProperty(out, key, descriptors[key]);
    }
  }
  return out;
}

/** A transient notification whose owner removes it after a dismissal request. */
export function Toast(props: ToastProps): JSX.Element {
  const nativeProps = forwardProps(
    props,
    TOAST_OVERRIDE_KEYS,
  ) as unknown as NativeToastProps;
  return (
    <NativeToast
      {...nativeProps}
      type={props.type ?? "info"}
      isAutoHide={props.isAutoHide ?? (props.type ?? "info") !== "error"}
      autoHideDuration={props.autoHideDuration ?? 5000}
      gestureDirection={props.gestureDirection ?? 1}
    />
  );
}

/** Hosts imperative toasts triggered via `useToast()` in a viewport-anchored overlay stack. */
export function ToastViewport(props: ToastViewportProps): JSX.Element {
  const layer = useLayerContext();
  const i18n = InternationalizationContext();
  const entries = signal<ToastEntry[]>([]);

  const addToast = (entry: ToastEntry): boolean => {
    const uniqueID = entry.options.uniqueID;
    if (
      uniqueID !== undefined &&
      entry.options.collisionBehavior === "ignore" &&
      untracked(() =>
        entries().some((item) => item.options.uniqueID === uniqueID),
      )
    ) {
      return false;
    }
    entries.update((prev) => {
      if (uniqueID !== undefined) {
        const index = prev.findIndex((item) => item.options.uniqueID === uniqueID);
        if (index !== -1) {
          const existing = prev[index];
          const updated = [...prev];
          updated[index] = {
            id: entry.id,
            rowKey: existing.rowKey,
            revision: existing.revision + 1,
            options: entry.options,
          };
          return updated;
        }
      }
      return [...prev, entry];
    });
    return true;
  };

  const removeToast = (id: string, reason: ToastDismissReason): void => {
    let removed: ToastEntry | undefined;
    entries.update((prev) => {
      const index = prev.findIndex((item) => item.id === id);
      if (index === -1) return prev;
      removed = prev[index];
      return [...prev.slice(0, index), ...prev.slice(index + 1)];
    });
    removed?.options.onHide?.(reason);
  };

  const ctxValue: ToastContextValue = { addToast, removeToast };
  const previousHost = activeFallbackHost;
  activeFallbackHost = ctxValue;
  cleanup(() => {
    if (activeFallbackHost === ctxValue) {
      activeFallbackHost = previousHost;
    }
  });

  const resolvedPosition = (): ToastPosition =>
    props.position ?? layer?.toastConfig.position ?? "bottomEnd";

  const resolvedMaxVisible = (): number =>
    props.maxVisible ?? layer?.toastConfig.maxVisible ?? 5;

  const visibleEntries = (): ToastEntry[] => {
    const cap = resolvedMaxVisible();
    if (cap <= 0) return [];
    const all = entries();
    if (all.length <= cap) return all;
    return all.slice(all.length - cap);
  };

  const gestureDirection = (): number => {
    const pos = resolvedPosition();
    return pos === "topStart" || pos === "topEnd" ? -1 : 1;
  };

  const isTop = (): boolean => {
    const pos = resolvedPosition();
    return pos === "topStart" || pos === "topEnd";
  };

  const isStart = (): boolean => {
    const pos = resolvedPosition();
    return pos === "topStart" || pos === "bottomStart";
  };

  const alignLeft = (): boolean => isStart() !== (i18n.direction === "rtl");

  const overlayContent = (
    <View
      style={{
        flexDirection: isTop() ? "column-reverse" : "column",
        alignItems: alignLeft() ? "flex-start" : "flex-end",
        gap: 8,
      }}
    >
      <Each of={visibleEntries()} key={(entry) => entry.rowKey}>
        {(entry) => (
          <NativeToast
            type={entry().options.type ?? "info"}
            body={entry().options.body}
            endContent={entry().options.endContent}
            isAutoHide={
              entry().options.isAutoHide ??
              (entry().options.type ?? "info") !== "error"
            }
            autoHideDuration={entry().options.autoHideDuration ?? 5000}
            renderContent={entry().options.renderContent}
            gestureDirection={gestureDirection()}
            timerKey={`${entry().rowKey}:${entry().revision}`}
            onDismiss={(reason) => removeToast(entry().id, reason)}
          />
        )}
      </Each>
    </View>
  );

  const nativeProps = forwardProps(
    props,
    VIEWPORT_OVERRIDE_KEYS,
  ) as unknown as NativeToastViewportProps;
  const hasChildren = Object.prototype.hasOwnProperty.call(props, "children");

  return (
    <ToastContext.Provider value={ctxValue}>
      {hasChildren ? (
        <NativeToastViewport
          {...nativeProps}
          position={resolvedPosition()}
          maxVisible={resolvedMaxVisible()}
          inset={props.inset ?? layer?.toastConfig.inset}
          __overlayOpen={visibleEntries().length > 0}
          __overlayContent={overlayContent}
        >
          {props.children}
        </NativeToastViewport>
      ) : (
        <NativeToastViewport
          {...nativeProps}
          position={resolvedPosition()}
          maxVisible={resolvedMaxVisible()}
          inset={props.inset ?? layer?.toastConfig.inset}
          __overlayOpen={visibleEntries().length > 0}
          __overlayContent={overlayContent}
        />
      )}
    </ToastContext.Provider>
  );
}

/**
 * Returns an imperative function that shows a toast and returns a dismiss callback.
 * Mount `<ToastViewport>` around your app root (or as a sibling) to display toasts.
 */
export function useToast(): ShowToastFn {
  const ctxFromProvider = ToastContext();
  return (options: ToastOptions): ToastDismissFn => {
    const ctx = ctxFromProvider ?? activeFallbackHost;
    if (!ctx) {
      if (typeof console !== "undefined" && typeof console.warn === "function") {
        console.warn(
          "useToast: No ToastViewport mounted. Wrap your app with <ToastViewport> to render toasts.",
        );
      }
      return () => {};
    }
    const id = generateToastId();
    const accepted = ctx.addToast({
      id,
      rowKey: id,
      revision: 0,
      options,
    });
    if (!accepted) {
      return () => {};
    }
    return () => ctx.removeToast(id, "manual");
  };
}
