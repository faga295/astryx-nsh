import { signal } from "nsh";
import {
  ResizeHandle,
  type Axis,
  type PillPlacement,
  type ResizableProps,
  type ResizableRegion,
  type ResizeHandlePosition,
  type ResizeHandleProps,
} from "astryx-nsh/native";

export { ResizeHandle };
export type {
  PillPlacement,
  ResizableProps,
  ResizableRegion,
  ResizeHandlePosition,
  ResizeHandleProps,
};

export interface UseResizableOptions {
  /** Initial pane size in points. Defaults to 240 clamped to [minSize, maxSize]. */
  defaultSize?: number;
  /** Minimum expanded pane size in points. Defaults to 0. */
  minSize?: number;
  /** Maximum pane size in points. Defaults to Infinity. */
  maxSize?: number;
  /** Allow collapsing the pane below the collapse threshold or via collapse(). */
  collapsible?: boolean;
  /** Pane size in points when collapsed. Defaults to 0. */
  collapsedSize?: number;
  /** Whether the pane starts collapsed when collapsible is true. */
  defaultIsCollapsed?: boolean;
  /** Snap points in points along the resize range. */
  snaps?: number[];
  /** Distance in points within which pointer drags snap to a snap point. Defaults to 12. */
  snapThreshold?: number;
  /** Optional resize axis forwarded to ResizeHandle. */
  direction?: Axis;
  /** Called when the pane size changes. */
  onResize?: (size: number) => void;
  /** Called when a resize gesture begins. */
  onResizeStart?: () => void;
  /** Called when a resize gesture finishes. */
  onResizeEnd?: (size: number) => void;
  /** Called when collapsed state changes. */
  onCollapseChange?: (isCollapsed: boolean) => void;
}

const DEFAULT_SIZE = 240;
const DEFAULT_SNAP_THRESHOLD = 12;

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

function nonNegative(value: number | undefined, fallback: number): number {
  return typeof value === "number" && Number.isFinite(value) ? Math.max(0, value) : fallback;
}

/**
 * Reactive controller for a resizable pane with bounds, snap points, and optional collapsing.
 * Pass `region.props` (or `region`) to `<ResizeHandle resizable={...} />` and `<LayoutPanel resizable={...} />`.
 */
export function useResizable(options: UseResizableOptions = {}): ResizableRegion {
  const minSize = nonNegative(options.minSize, 0);
  const maxSize =
    options.maxSize === undefined || options.maxSize === Number.POSITIVE_INFINITY
      ? Number.POSITIVE_INFINITY
      : Number.isFinite(options.maxSize)
        ? Math.max(minSize, options.maxSize)
        : minSize;
  const collapsible = Boolean(options.collapsible);
  const collapsedSize = nonNegative(options.collapsedSize, 0);
  const snapThreshold = nonNegative(options.snapThreshold, DEFAULT_SNAP_THRESHOLD);
  const snaps = (options.snaps ?? [])
    .filter((point) => Number.isFinite(point))
    .map((point) => clamp(point, minSize, maxSize));
  const defaultExpanded =
    typeof options.defaultSize === "number" && Number.isFinite(options.defaultSize)
      ? clamp(options.defaultSize, minSize, maxSize)
      : clamp(DEFAULT_SIZE, minSize, maxSize);
  const initialCollapsed = collapsible && Boolean(options.defaultIsCollapsed);
  const initialSize = initialCollapsed ? collapsedSize : defaultExpanded;

  const size = signal(initialSize);
  const isCollapsed = signal(initialCollapsed);
  let lastExpandedSize = defaultExpanded;
  let dragStartSize = initialSize;
  let dragStartCollapsed = initialCollapsed;

  const collapseThreshold =
    minSize > collapsedSize ? collapsedSize + (minSize - collapsedSize) * 0.5 : collapsedSize;

  const applySnap = (candidate: number): number => {
    let best: number | null = null;
    let bestDistance = snapThreshold;
    for (const point of snaps) {
      const distance = Math.abs(candidate - point);
      if (distance <= bestDistance) {
        bestDistance = distance;
        best = point;
      }
    }
    return best ?? candidate;
  };

  const setState = (nextSize: number, nextCollapsed: boolean) => {
    const prevSize = size();
    const prevCollapsed = isCollapsed();
    if (nextCollapsed !== prevCollapsed) {
      isCollapsed.set(nextCollapsed);
      options.onCollapseChange?.(nextCollapsed);
    }
    if (nextSize !== prevSize) {
      size.set(nextSize);
      options.onResize?.(nextSize);
    }
  };

  const collapse = () => {
    if (!collapsible || isCollapsed()) return;
    lastExpandedSize = clamp(size(), minSize, maxSize);
    setState(collapsedSize, true);
  };

  const expand = () => {
    if (!isCollapsed()) return;
    const target = clamp(lastExpandedSize, minSize, maxSize);
    setState(target, false);
  };

  const resize = (nextSize: number) => {
    if (!Number.isFinite(nextSize)) return;
    if (collapsible && nextSize <= collapsedSize) {
      collapse();
      return;
    }
    const clamped = clamp(nextSize, minSize, maxSize);
    lastExpandedSize = clamped;
    setState(clamped, false);
  };

  const onResizeStart = () => {
    dragStartSize = size();
    dragStartCollapsed = isCollapsed();
    options.onResizeStart?.();
  };

  const onResizeMove = (delta: number) => {
    if (!Number.isFinite(delta)) return;
    const raw = dragStartSize + delta;
    if (collapsible && raw <= collapseThreshold) {
      if (!dragStartCollapsed) {
        lastExpandedSize = clamp(dragStartSize, minSize, maxSize);
      }
      setState(collapsedSize, true);
      return;
    }
    const clamped = clamp(raw, minSize, maxSize);
    const snapped = applySnap(clamped);
    lastExpandedSize = snapped;
    setState(snapped, false);
  };

  const onResizeEnd = () => {
    options.onResizeEnd?.(size());
  };

  const onResizeCancel = () => {
    setState(dragStartSize, dragStartCollapsed);
  };

  return {
    get size() {
      return size();
    },
    get isCollapsed() {
      return isCollapsed();
    },
    collapse,
    expand,
    resize,
    get props(): ResizableProps {
      return {
        _size: size(),
        _isCollapsed: isCollapsed(),
        _minSizePx: minSize,
        _maxSizePx: maxSize,
        _snaps: snaps,
        _collapsedSize: collapsedSize,
        _collapsible: collapsible,
        _onResizeStart: onResizeStart,
        _onResizeMove: onResizeMove,
        _onResizeEnd: onResizeEnd,
        _onResizeCancel: onResizeCancel,
        _direction: options.direction,
        _isResizableProps: true,
      };
    },
  };
}
