import { signal } from "nsh";
import type { Axis, ResizableProps, ResizableRegion } from "astryx-nsh/native";

export type ResizableDirection = Axis;

export type ResizableSize =
  | number
  | string
  | { percent: number; min?: number; max?: number };

export interface ResizableRegionConfig {
  defaultSize?: ResizableSize;
  minSize?: ResizableSize;
  maxSize?: ResizableSize;
  collapsible?: boolean;
  collapsedSize?: number;
  snaps?: number[];
  shrinkOrder?: number;
}

export interface UseResizableSingleOptions {
  direction?: ResizableDirection;
  autoSaveId?: string;
  defaultIsCollapsed?: boolean;
  isCollapsed?: boolean;
  onSizeChange?: (size: number) => void;
  onCollapseChange?: (isCollapsed: boolean) => void;
}

export type UseResizableSingleConfig = ResizableRegionConfig &
  UseResizableSingleOptions;

export interface UseResizableMultiConfig {
  direction?: ResizableDirection;
  regions: Record<string, ResizableRegionConfig>;
  autoSaveId?: string;
}

const DEFAULT_COLLAPSED_SIZE = 40;

function resolvePx(value: ResizableSize | undefined, fallback: number): number {
  if (value == null) return fallback;
  if (typeof value === "number") {
    return Number.isFinite(value) ? value : fallback;
  }
  if (typeof value === "string") {
    const trimmed = value.trim();
    if (trimmed.endsWith("px")) {
      const parsed = Number.parseFloat(trimmed.slice(0, -2));
      return Number.isFinite(parsed) ? parsed : fallback;
    }
    const parsed = Number.parseFloat(trimmed);
    return Number.isFinite(parsed) ? parsed : fallback;
  }
  if (typeof value === "object" && typeof value.percent === "number") {
    const base = (value.percent / 100) * 1000;
    const min = value.min ?? 0;
    const max = value.max ?? Number.POSITIVE_INFINITY;
    return Math.min(Math.max(base, min), max);
  }
  return fallback;
}

function clampSize(value: number, minPx: number, maxPx: number): number {
  const safeMin = Number.isFinite(minPx) ? Math.max(0, minPx) : 0;
  const safeMax = Number.isFinite(maxPx)
    ? Math.max(safeMin, maxPx)
    : Number.POSITIVE_INFINITY;
  return Math.min(Math.max(value, safeMin), safeMax);
}

function nearestSnap(
  value: number,
  snaps: number[],
  minPx: number,
  maxPx: number,
): number {
  if (snaps.length === 0) return clampSize(value, minPx, maxPx);
  let best = clampSize(snaps[0], minPx, maxPx);
  let bestDist = Math.abs(value - best);
  for (let i = 1; i < snaps.length; i += 1) {
    const candidate = clampSize(snaps[i], minPx, maxPx);
    const dist = Math.abs(value - candidate);
    if (dist < bestDist) {
      best = candidate;
      bestDist = dist;
    }
  }
  return best;
}

function createRegion(config: UseResizableSingleConfig): ResizableRegion {
  const minPx = Math.max(0, resolvePx(config.minSize, 0));
  const maxPx =
    config.maxSize != null
      ? Math.max(minPx, resolvePx(config.maxSize, Number.POSITIVE_INFINITY))
      : Number.POSITIVE_INFINITY;
  const collapsible = Boolean(config.collapsible);
  const collapsedSize = config.collapsedSize ?? DEFAULT_COLLAPSED_SIZE;
  const snaps = (config.snaps ?? []).filter((n) => Number.isFinite(n));

  const initialExpanded = nearestSnap(
    resolvePx(config.defaultSize, Math.max(minPx, 240)),
    snaps,
    minPx,
    maxPx,
  );
  const initialCollapsed =
    collapsible &&
    Boolean(config.isCollapsed ?? config.defaultIsCollapsed ?? false);

  let sizeValue = initialCollapsed ? 0 : initialExpanded;
  let collapsedValue = initialCollapsed;
  const currentSize = signal(sizeValue);
  const collapsed = signal(collapsedValue);
  let lastExpandedSize = initialExpanded;
  let dragStartSize = initialExpanded;
  let dragStartCollapsed = initialCollapsed;
  let pendingRawSize = initialExpanded;

  const setCollapsedState = (next: boolean) => {
    const prev = collapsedValue;
    if (config.isCollapsed == null) {
      collapsedValue = next;
      collapsed.set(next);
    }
    if (prev !== next) {
      config.onCollapseChange?.(next);
    }
  };

  const setSizeState = (next: number) => {
    if (sizeValue !== next) {
      sizeValue = next;
      currentSize.set(next);
      config.onSizeChange?.(next);
    }
  };

  const collapse = () => {
    if (!collapsible) return;
    if (!collapsedValue && sizeValue > 0) {
      lastExpandedSize = sizeValue;
    }
    setCollapsedState(true);
    setSizeState(0);
  };

  const expand = () => {
    if (!collapsedValue) return;
    const restored = nearestSnap(lastExpandedSize, snaps, minPx, maxPx);
    setCollapsedState(false);
    setSizeState(restored);
  };

  const resize = (nextSize: number) => {
    if (!Number.isFinite(nextSize)) return;
    if (collapsible && nextSize <= 0) {
      collapse();
      return;
    }
    const target = nearestSnap(nextSize, snaps, minPx, maxPx);
    lastExpandedSize = target;
    if (collapsedValue) {
      setCollapsedState(false);
    }
    setSizeState(target);
  };

  const onResizeStart = () => {
    dragStartCollapsed = collapsedValue;
    dragStartSize = dragStartCollapsed ? 0 : sizeValue;
    pendingRawSize = dragStartSize;
  };

  const onResizeMove = (delta: number) => {
    if (!Number.isFinite(delta)) return;
    const raw = dragStartSize + delta;
    pendingRawSize = raw;
    if (collapsible && raw < collapsedSize) {
      if (!collapsedValue) {
        if (dragStartSize > 0) {
          lastExpandedSize = dragStartSize;
        }
        setCollapsedState(true);
      }
      setSizeState(0);
      return;
    }
    const clamped = clampSize(raw, minPx, maxPx);
    lastExpandedSize = clamped;
    if (collapsedValue) {
      setCollapsedState(false);
    }
    setSizeState(clamped);
  };

  const onResizeEnd = () => {
    if (collapsedValue) return;
    if (snaps.length > 0) {
      const snapped = nearestSnap(pendingRawSize, snaps, minPx, maxPx);
      lastExpandedSize = snapped;
      setSizeState(snapped);
    }
  };

  const onResizeCancel = () => {
    if (dragStartCollapsed) {
      setCollapsedState(true);
      setSizeState(0);
    } else {
      setCollapsedState(false);
      setSizeState(dragStartSize);
    }
  };

  const buildProps = (): ResizableProps => ({
    _size: currentSize(),
    _isCollapsed: collapsed(),
    _minSizePx: minPx,
    _maxSizePx: maxPx,
    _snaps: snaps,
    _collapsedSize: collapsedSize,
    _collapsible: collapsible,
    _onResizeStart: onResizeStart,
    _onResizeMove: onResizeMove,
    _onResizeEnd: onResizeEnd,
    _onResizeCancel: onResizeCancel,
    _direction: config.direction,
    _isResizableProps: true,
  });

  return {
    get size() {
      return currentSize();
    },
    get isCollapsed() {
      return collapsed();
    },
    collapse,
    expand,
    resize,
    get props() {
      return buildProps();
    },
  };
}

export function useResizable(
  config?: UseResizableSingleConfig,
): ResizableRegion;
export function useResizable<T extends Record<string, ResizableRegionConfig>>(
  config: UseResizableMultiConfig & { regions: T },
): { [K in keyof T]: ResizableRegion };
export function useResizable(
  config: UseResizableSingleConfig | UseResizableMultiConfig = {},
): ResizableRegion | Record<string, ResizableRegion> {
  if ("regions" in config && config.regions != null) {
    const result: Record<string, ResizableRegion> = {};
    for (const [key, regionConfig] of Object.entries(config.regions)) {
      result[key] = createRegion({
        ...regionConfig,
        direction: config.direction,
        autoSaveId: config.autoSaveId
          ? `${config.autoSaveId}:${key}`
          : undefined,
      });
    }
    return result;
  }
  return createRegion(config);
}

export type { ResizableProps, ResizableRegion };
