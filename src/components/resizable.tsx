import { signal, windowSize, type JSX } from "nsh";
import {
  LayoutPanel as NativeLayoutPanel,
  ResizeHandle as NativeResizeHandle,
  type Axis,
  type LayoutPanelProps,
  type ResizableProps,
  type ResizableRegion,
  type ResizeHandleProps,
  type TableColumnWidth,
} from "astryx-nsh/native";

export type ResizableDirection = Axis;

export interface ResizablePixelSize {
  type: "pixel";
  value: number;
}

export type ResizablePixelInput = ResizablePixelSize | TableColumnWidth;

export interface ResizablePercentSize {
  type: "percent";
  value: number;
  min?: number | ResizablePixelInput;
  max?: number | ResizablePixelInput;
}

export type ResizableSize =
  | number
  | string
  | ResizablePixelInput
  | ResizablePercentSize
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

/**
 * Shared config shape for components with built-in resize (e.g. SideNav `resizable` prop).
 */
export interface ResizableConfig {
  defaultWidth?: number;
  minWidth?: number;
  maxWidth?: number;
  autoSaveId?: string;
  onWidthChange?: (width: number) => void;
  defaultIsCollapsed?: boolean;
  isCollapsed?: boolean;
  onCollapseChange?: (isCollapsed: boolean) => void;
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

export type UseResizableConfig =
  | UseResizableSingleConfig
  | UseResizableMultiConfig;

export interface UseResizableFn {
  (config?: UseResizableSingleConfig): ResizableRegion;
  <T extends Record<string, ResizableRegionConfig>>(
    config: UseResizableMultiConfig & { regions: T },
  ): { [K in keyof T]: ResizableRegion };
}

const DEFAULT_MIN = 50;
const DEFAULT_SIZE_FALLBACK = 250;
const DEFAULT_COLLAPSED_SIZE = 40;
const DEFAULT_BASIS_FALLBACK = 1200;
const STORAGE_PREFIX = "astryx-resizable:";

interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

const memoryStorage = new Map<string, string>();

function getHostStorage(): StorageLike | null {
  try {
    const g = globalThis as { localStorage?: StorageLike };
    if (
      g.localStorage &&
      typeof g.localStorage.getItem === "function" &&
      typeof g.localStorage.setItem === "function"
    ) {
      return g.localStorage;
    }
  } catch {
    // Ignore restricted storage access.
  }
  return null;
}

function loadSavedState(
  autoSaveId: string | undefined,
): { size?: number; isCollapsed?: boolean } | null {
  if (!autoSaveId) return null;
  const key = `${STORAGE_PREFIX}${autoSaveId}`;
  let raw: string | null = null;
  const host = getHostStorage();
  if (host) {
    try {
      raw = host.getItem(key);
    } catch {
      raw = null;
    }
  }
  if (raw == null) {
    raw = memoryStorage.get(key) ?? null;
  }
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (typeof parsed === "number") {
      if (!Number.isFinite(parsed)) {
        return null;
      }
      if (parsed === 0) {
        return { isCollapsed: true };
      }
      return parsed > 0 ? { size: parsed } : null;
    }
    if (typeof parsed === "object" && parsed != null) {
      const obj = parsed as { size?: unknown; isCollapsed?: unknown };
      const hasSize =
        typeof obj.size === "number" &&
        Number.isFinite(obj.size) &&
        obj.size > 0;
      const result: { size?: number; isCollapsed?: boolean } = {};
      if (hasSize) {
        result.size = obj.size as number;
      }
      if (typeof obj.isCollapsed === "boolean") {
        result.isCollapsed = obj.isCollapsed;
      }
      return hasSize || result.isCollapsed !== undefined ? result : null;
    }
    return null;
  } catch {
    return null;
  }
}

function saveState(
  autoSaveId: string | undefined,
  size: number,
  isCollapsed: boolean,
): void {
  if (!autoSaveId) return;
  const key = `${STORAGE_PREFIX}${autoSaveId}`;
  const payload = JSON.stringify({ size, isCollapsed });
  memoryStorage.set(key, payload);
  const host = getHostStorage();
  if (host) {
    try {
      host.setItem(key, payload);
    } catch {
      // Ignore quota / private-browsing storage errors.
    }
  }
}

export function pixel(value: number): ResizablePixelSize {
  return { type: "pixel", value };
}

export function percent(
  value: number,
  bounds?: {
    min?: number | ResizablePixelInput;
    max?: number | ResizablePixelInput;
  },
): ResizablePercentSize {
  return {
    type: "percent",
    value,
    ...(bounds?.min !== undefined ? { min: bounds.min } : {}),
    ...(bounds?.max !== undefined ? { max: bounds.max } : {}),
  };
}

export function isResizableRegion(value: unknown): value is ResizableRegion {
  if (value == null || typeof value !== "object") return false;
  const obj = value as Record<string, unknown>;
  return (
    typeof obj.collapse === "function" &&
    typeof obj.expand === "function" &&
    typeof obj.resize === "function" &&
    "props" in obj
  );
}

function getBasisPx(direction: ResizableDirection | undefined): number {
  const win = windowSize();
  const dim = direction === "vertical" ? win.height : win.width;
  if (typeof dim === "number" && Number.isFinite(dim) && dim > 0) {
    return dim;
  }
  try {
    const g = globalThis as {
      window?: { innerWidth?: number; innerHeight?: number };
    };
    const w = direction === "vertical" ? g.window?.innerHeight : g.window?.innerWidth;
    if (typeof w === "number" && Number.isFinite(w) && w > 0) {
      return w;
    }
  } catch {
    // Non-browser environment.
  }
  return DEFAULT_BASIS_FALLBACK;
}

function resolveBoundPx(
  bound: number | ResizablePixelInput | undefined,
  fallback: number,
): number {
  if (bound == null) return fallback;
  if (typeof bound === "number") {
    return Number.isFinite(bound) ? bound : fallback;
  }
  if (
    typeof bound === "object" &&
    bound.type === "pixel" &&
    Number.isFinite(bound.value)
  ) {
    return bound.value;
  }
  return fallback;
}

function resolvePx(
  value: ResizableSize | undefined,
  fallback: number,
  direction: ResizableDirection | undefined,
): number {
  if (value == null) return fallback;
  if (typeof value === "number") {
    return Number.isFinite(value) ? value : fallback;
  }
  if (typeof value === "string") {
    const trimmed = value.trim();
    if (trimmed.endsWith("%")) {
      const pct = Number.parseFloat(trimmed.slice(0, -1));
      if (Number.isFinite(pct)) {
        return (pct / 100) * getBasisPx(direction);
      }
      return fallback;
    }
    if (trimmed.endsWith("px")) {
      const parsed = Number.parseFloat(trimmed.slice(0, -2));
      return Number.isFinite(parsed) ? parsed : fallback;
    }
    const parsed = Number.parseFloat(trimmed);
    return Number.isFinite(parsed) ? parsed : fallback;
  }
  if (typeof value === "object") {
    if ("type" in value && value.type === "pixel") {
      return Number.isFinite(value.value) ? value.value : fallback;
    }
    if ("type" in value && value.type === "percent") {
      const pct = Number.isFinite(value.value) ? value.value : 0;
      const base = (pct / 100) * getBasisPx(direction);
      const min = resolveBoundPx(value.min, 0);
      const max = resolveBoundPx(value.max, Number.POSITIVE_INFINITY);
      return Math.min(Math.max(base, min), max);
    }
    if ("percent" in value && typeof value.percent === "number") {
      const base = (value.percent / 100) * getBasisPx(direction);
      const min = value.min ?? 0;
      const max = value.max ?? Number.POSITIVE_INFINITY;
      return Math.min(Math.max(base, min), max);
    }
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
  const getDirection = () => config.direction;
  const getMinPx = () => {
    const raw = config.minSize;
    return Math.max(0, resolvePx(raw, DEFAULT_MIN, getDirection()));
  };
  const getMaxPx = () => {
    const raw = config.maxSize;
    const minPx = getMinPx();
    if (raw == null) return Number.POSITIVE_INFINITY;
    return Math.max(minPx, resolvePx(raw, Number.POSITIVE_INFINITY, getDirection()));
  };
  const isCollapsible = () => Boolean(config.collapsible);
  const getCollapsedSize = () => config.collapsedSize ?? DEFAULT_COLLAPSED_SIZE;
  const getSnaps = () =>
    (config.snaps ?? []).filter((n) => Number.isFinite(n));
  const getAutoSaveId = () => config.autoSaveId;

  const saved = loadSavedState(getAutoSaveId());
  const initMin = getMinPx();
  const initMax = getMaxPx();
  const initSnaps = getSnaps();
  const rawInitial =
    saved?.size ??
    resolvePx(
      config.defaultSize,
      Math.max(initMin, DEFAULT_SIZE_FALLBACK),
      getDirection(),
    );
  const initialExpanded = nearestSnap(rawInitial, initSnaps, initMin, initMax);
  const initialCollapsed =
    isCollapsible() &&
    Boolean(
      config.isCollapsed ?? saved?.isCollapsed ?? config.defaultIsCollapsed ?? false,
    );

  let expandedSizeValue = initialExpanded;
  let uncontrolledCollapsedValue = initialCollapsed;
  const expandedSize = signal(initialExpanded);
  const uncontrolledCollapsed = signal(initialCollapsed);

  let dragStartSize = initialExpanded;
  let dragStartCollapsed = initialCollapsed;
  let pendingRawSize = initialExpanded;

  const isControlledCollapsed = () => config.isCollapsed !== undefined;

  const readCollapsed = (): boolean => {
    if (!isCollapsible()) return false;
    if (isControlledCollapsed()) return Boolean(config.isCollapsed);
    return uncontrolledCollapsed();
  };

  const peekCollapsed = (): boolean => {
    if (!isCollapsible()) return false;
    if (isControlledCollapsed()) return Boolean(config.isCollapsed);
    return uncontrolledCollapsedValue;
  };

  const readSize = (): number => {
    if (readCollapsed()) return 0;
    return clampSize(expandedSize(), getMinPx(), getMaxPx());
  };

  const peekSize = (): number => {
    if (peekCollapsed()) return 0;
    return clampSize(expandedSizeValue, getMinPx(), getMaxPx());
  };

  const setExpandedSize = (next: number) => {
    if (expandedSizeValue !== next) {
      expandedSizeValue = next;
      expandedSize.set(next);
      config.onSizeChange?.(next);
    }
  };

  const setCollapsedState = (next: boolean) => {
    const prev = peekCollapsed();
    if (!isControlledCollapsed()) {
      uncontrolledCollapsedValue = next;
      uncontrolledCollapsed.set(next);
    }
    if (prev !== next) {
      config.onCollapseChange?.(next);
    }
  };

  const persistCurrent = () => {
    saveState(getAutoSaveId(), expandedSizeValue, peekCollapsed());
  };

  const collapse = () => {
    if (!isCollapsible()) return;
    setCollapsedState(true);
    persistCurrent();
  };

  const expand = () => {
    if (!peekCollapsed()) return;
    const restored = nearestSnap(
      expandedSizeValue,
      getSnaps(),
      getMinPx(),
      getMaxPx(),
    );
    setExpandedSize(restored);
    setCollapsedState(false);
    persistCurrent();
  };

  const resize = (nextSize: number) => {
    if (!Number.isFinite(nextSize)) return;
    if (isCollapsible() && nextSize <= 0) {
      collapse();
      return;
    }
    const target = nearestSnap(nextSize, getSnaps(), getMinPx(), getMaxPx());
    setExpandedSize(target);
    if (peekCollapsed()) {
      setCollapsedState(false);
    }
    persistCurrent();
  };

  const onResizeStart = () => {
    dragStartCollapsed = peekCollapsed();
    dragStartSize = dragStartCollapsed ? 0 : peekSize();
    pendingRawSize = dragStartSize;
  };

  const onResizeMove = (delta: number) => {
    if (!Number.isFinite(delta)) return;
    const raw = dragStartSize + delta;
    pendingRawSize = raw;
    if (isCollapsible() && raw <= getCollapsedSize()) {
      setCollapsedState(true);
      return;
    }
    const clamped = clampSize(raw, getMinPx(), getMaxPx());
    setExpandedSize(clamped);
    if (peekCollapsed()) {
      setCollapsedState(false);
    }
  };

  const onResizeEnd = () => {
    if (!peekCollapsed()) {
      const snaps = getSnaps();
      if (snaps.length > 0) {
        const snapped = nearestSnap(
          pendingRawSize,
          snaps,
          getMinPx(),
          getMaxPx(),
        );
        setExpandedSize(snapped);
      }
    }
    persistCurrent();
  };

  const onResizeCancel = () => {
    if (dragStartCollapsed) {
      setCollapsedState(true);
    } else {
      setCollapsedState(false);
      setExpandedSize(dragStartSize);
    }
  };

  const buildProps = (): ResizableProps => {
    const isCollapsed = readCollapsed();
    const size = isCollapsed
      ? 0
      : clampSize(expandedSize(), getMinPx(), getMaxPx());
    return {
      _size: size,
      _isCollapsed: isCollapsed,
      _minSizePx: getMinPx(),
      _maxSizePx: getMaxPx(),
      _snaps: getSnaps(),
      _collapsedSize: getCollapsedSize(),
      _collapsible: isCollapsible(),
      _onResizeStart: onResizeStart,
      _onResizeMove: onResizeMove,
      _onResizeEnd: onResizeEnd,
      _onResizeCancel: onResizeCancel,
      _onCollapse: collapse,
      _onExpand: expand,
      _direction: getDirection(),
      _isResizableProps: true,
    };
  };

  return {
    get size() {
      return readSize();
    },
    get isCollapsed() {
      return readCollapsed();
    },
    collapse,
    expand,
    resize,
    get props() {
      return buildProps();
    },
  };
}

function useResizableImpl(
  config: UseResizableConfig = {},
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

export const useResizable: UseResizableFn = useResizableImpl as UseResizableFn;

/**
 * Thin reactive wrappers so canonical `<LayoutPanel resizable={region}>` and
 * `<ResizeHandle resizable={region} />` subscribe to signal updates in NSH TSX.
 */
export function LayoutPanel(props: LayoutPanelProps): JSX.Element {
  return (
    <NativeLayoutPanel
      {...props}
      resizable={
        isResizableRegion(props.resizable)
          ? props.resizable.props
          : props.resizable
      }
    />
  );
}

export function ResizeHandle(props: ResizeHandleProps): JSX.Element {
  return (
    <NativeResizeHandle
      {...props}
      resizable={
        isResizableRegion(props.resizable)
          ? props.resizable.props
          : props.resizable
      }
    />
  );
}

export type {
  LayoutPanelProps,
  ResizableProps,
  ResizableRegion,
  ResizeHandleProps,
};
