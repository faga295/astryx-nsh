import { cleanup, context, signal, untracked, type JSX } from "nsh";
import {
  Toast as NativeToast,
  ToastViewport as NativeToastViewport,
  type LayerToastInset,
  type LayerToastPosition,
  type ToastContent,
  type ToastDismissReason,
  type ToastProps as NativeToastProps,
  type ToastType,
  type ToastViewportEntry,
  type ToastViewportProps as NativeToastViewportProps,
} from "astryx-nsh/native";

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
  "__entries" | "onEntryDismiss"
>;

interface ToastEntry {
  id: string;
  rowKey: string;
  revision: number;
  isExiting: boolean;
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

/** A transient notification whose owner removes it after a dismissal request. */
export function Toast(props: ToastProps): JSX.Element {
  return (
    <NativeToast
      {...(props as unknown as NativeToastProps)}
      type={props.type ?? "info"}
      isAutoHide={props.isAutoHide ?? (props.type ?? "info") !== "error"}
      autoHideDuration={props.autoHideDuration ?? 5000}
      gestureDirection={props.gestureDirection ?? 1}
    />
  );
}

/** Hosts imperative toasts triggered via `useToast()` in a viewport-anchored overlay stack. */
export function ToastViewport(props: ToastViewportProps): JSX.Element {
  const entries = signal<ToastEntry[]>([]);

  const exitTimers = new Map<string, ReturnType<typeof setTimeout>>();
  cleanup(() => {
    for (const timer of exitTimers.values()) {
      clearTimeout(timer);
    }
    exitTimers.clear();
  });

  const addToast = (entry: ToastEntry): boolean => {
    const uniqueID = entry.options.uniqueID;
    if (
      uniqueID !== undefined &&
      entry.options.collisionBehavior === "ignore" &&
      untracked(() =>
        entries().some((item) => !item.isExiting && item.options.uniqueID === uniqueID),
      )
    ) {
      return false;
    }
    entries.update((prev) => {
      if (uniqueID !== undefined) {
        const index = prev.findIndex((item) => item.options.uniqueID === uniqueID);
        if (index !== -1) {
          const existing = prev[index];
          const pendingTimer = exitTimers.get(existing.id);
          if (pendingTimer !== undefined) {
            clearTimeout(pendingTimer);
            exitTimers.delete(existing.id);
          }
          const keepsRow = !existing.isExiting;
          const updated = [...prev];
          updated[index] = {
            id: entry.id,
            rowKey: keepsRow ? existing.rowKey : entry.id,
            revision: existing.revision + 1,
            isExiting: false,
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
    let dismissed: ToastEntry | undefined;
    let alreadyExiting = false;
    entries.update((prev) => {
      const index = prev.findIndex((item) => item.id === id);
      if (index === -1) return prev;
      if (prev[index].isExiting) {
        alreadyExiting = true;
        return prev;
      }
      dismissed = prev[index];
      const updated = [...prev];
      updated[index] = { ...dismissed, isExiting: true };
      return updated;
    });
    if (!dismissed) {
      if (alreadyExiting) {
        const existingTimer = exitTimers.get(id);
        if (existingTimer !== undefined) {
          clearTimeout(existingTimer);
          exitTimers.delete(id);
        }
        entries.update((prev) => prev.filter((item) => item.id !== id));
      }
      return;
    }
    dismissed.options.onHide?.(reason);
    const existingTimer = exitTimers.get(id);
    if (existingTimer !== undefined) {
      clearTimeout(existingTimer);
      exitTimers.delete(id);
    }
    const reduced =
      (
        globalThis as { matchMedia?: (query: string) => { matches?: boolean } }
      ).matchMedia?.("(prefers-reduced-motion: reduce)")?.matches === true;
    if (reduced) {
      entries.update((prev) => prev.filter((item) => item.id !== id));
      return;
    }
    const timer = setTimeout(() => {
      exitTimers.delete(id);
      entries.update((prev) => prev.filter((item) => item.id !== id));
    }, 125);
    exitTimers.set(id, timer);
  };

  const ctxValue: ToastContextValue = { addToast, removeToast };
  const previousHost = activeFallbackHost;
  activeFallbackHost = ctxValue;
  cleanup(() => {
    if (activeFallbackHost === ctxValue) {
      activeFallbackHost = previousHost;
    }
  });

  const sanitizedMaxVisible = (): number | undefined => {
    const value = props.maxVisible;
    if (value == null || !Number.isFinite(value)) {
      return undefined;
    }
    return Math.max(0, Math.trunc(value));
  };

  const nativeEntries = (): ToastViewportEntry[] =>
    entries().map((entry) => ({
      id: entry.id,
      rowKey: entry.rowKey,
      revision: entry.revision,
      body: entry.options.body,
      type: entry.options.type ?? "info",
      isAutoHide:
        entry.options.isAutoHide ?? (entry.options.type ?? "info") !== "error",
      autoHideDuration: entry.options.autoHideDuration ?? 5000,
      endContent: entry.options.endContent ?? undefined,
      renderContent: entry.options.renderContent ?? undefined,
      isExiting: entry.isExiting,
    }));

  const viewportProps = props as unknown as NativeToastViewportProps;

  return (
    <ToastContext.Provider value={ctxValue}>
      {"children" in props ? (
        <NativeToastViewport
          {...viewportProps}
          maxVisible={sanitizedMaxVisible()}
          __entries={nativeEntries()}
          onEntryDismiss={(event) => removeToast(event.id, event.reason)}
        >
          {props.children}
        </NativeToastViewport>
      ) : (
        <NativeToastViewport
          {...viewportProps}
          maxVisible={sanitizedMaxVisible()}
          __entries={nativeEntries()}
          onEntryDismiss={(event) => removeToast(event.id, event.reason)}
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
      isExiting: false,
      options,
    });
    if (!accepted) {
      return () => {};
    }
    return () => ctx.removeToast(id, "manual");
  };
}
