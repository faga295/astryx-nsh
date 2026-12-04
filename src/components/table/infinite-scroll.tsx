import { cleanup, computed, effect, List, locale, platform, signal, View } from "nsh";
import { Button, type TableInfiniteScrollPlugin } from "astryx-nsh/native";
import { observeTableEnd } from "./observe-table-end";

export interface UseTableInfiniteScrollConfig {
  hasMore: boolean;
  isLoading: boolean;
  onLoadMore: () => Promise<void>;
}

declare const process: { env?: { NODE_ENV?: string } } | undefined;

type Snapshot = Readonly<{ hasMore: boolean; isLoading: boolean }>;

// A one-point row borrows the native scroll viewport. NSH reports viewability
// after layout, independent of overscan. Each rearm gets a fresh report.
function NativeSentinel(props: { load: () => void }) {
  let task: number | undefined;
  let active = true;
  cleanup(() => { active = false; clearTimeout(task); });
  return <List each={[0]} viewport="parent" estimatedItemSize={1}
    accessibilityElementsHidden style={{ height: 1, alignSelf: "stretch", flexShrink: 0 }}
    onViewableItemsChange={({ viewableItems }) => {
      clearTimeout(task);
      if (viewableItems.length) task = setTimeout(() => { if (active) props.load(); }, 0);
    }}>{() => <View style={{ height: 1 }} />}</List>;
}

/** Append caller-owned rows, sharing a single request between the sentinel and the load button. */
export function useTableInfiniteScroll<T extends Record<string, unknown>>(config: UseTableInfiniteScrollConfig) {
  const phase = signal<"idle" | "pending" | "settled">("idle");
  const paused = signal(false);
  const blockViewport = signal(false);
  const initial = Object.freeze({ hasMore: config.hasMore, isLoading: config.hasMore && config.isLoading });
  const listeners = new Set<() => void>();
  let snapshot: Snapshot = initial;
  let mounted = true;
  const warnings = new Set<string>();
  function diagnose(message: string) {
    if ((typeof process !== "undefined" && process.env?.NODE_ENV === "production") || warnings.has(message)) return;
    warnings.add(message);
    console.warn("useTableInfiniteScroll: " + message);
  }
  cleanup(() => { mounted = false; listeners.clear(); });

  effect(() => {
    if (phase() === "settled" && !config.isLoading) phase.set("idle");
  });
  const busy = computed(() => config.hasMore && (config.isLoading || phase() !== "idle"));
  effect(() => {
    const hasMore = config.hasMore;
    const isLoading = busy();
    if (snapshot.hasMore === hasMore && snapshot.isLoading === isLoading) return;
    snapshot = Object.freeze({ hasMore, isLoading });
    for (const notify of listeners) notify();
  });

  function invoke(automatic: boolean) {
    if (!mounted || !config.hasMore || config.isLoading || phase() !== "idle" || (automatic && paused())) return;
    phase.set("pending");
    const settle = (success: boolean) => {
      if (!mounted) return;
      paused.set(!success);
      phase.set("settled");
    };
    try {
      const result = config.onLoadMore();
      if (result == null || typeof result.then !== "function") {
        diagnose("onLoadMore must return a Promise.");
        settle(false);
      } else {
        Promise.resolve(result).then(() => settle(true), () => settle(false));
      }
    } catch {
      settle(false);
    }
  }

  // Each hook owns its viewport and sentinel, including when several tables share a Web page.
  const marker = "astryx-table-end-" + Math.random().toString(36).slice(2);
  const plugin: TableInfiniteScrollPlugin = {
    scrollMarker: marker,
    get hasMore() { return config.hasMore; },
    get isLoading() { return busy(); },
    onLoadingUnavailable: diagnose,
    onBlockViewportChange: bounded => blockViewport.set(bounded),
    loadCommand(bounded) {
      blockViewport.set(bounded);
      const laidOut = signal(false);
      effect(() => {
        if (laidOut() && config.hasMore && !busy() && !paused()) {
          cleanup(observeTableEnd(marker, blockViewport(), () => invoke(true), diagnose));
        }
      });
      return <View style={{ alignItems: "center", paddingBottom: 8 }}>
        {platform.os === "web" ? <View testID={marker} accessible={false} onLayout={() => laidOut.set(true)}
          style={{ height: 1, alignSelf: "stretch", flexShrink: 0 }} />
          : !busy() && !paused() ? <NativeSentinel load={() => invoke(true)} /> : <View style={{ height: 1 }} />}
        <Button label={locale().startsWith("zh") ? "加载更多" : "Load more"}
          isLoading={busy()} onClick={() => invoke(false)} />
      </View>;
    },
  };
  return Object.assign(plugin, {
    rowModel: "flat" as const,
    renderState: {
      subscribe(notify: () => void) { listeners.add(notify); return () => { listeners.delete(notify); }; },
      getSnapshot: () => snapshot,
      getServerSnapshot: () => initial,
    },
  });
}
