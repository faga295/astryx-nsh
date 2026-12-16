/**
 * `createSnapPaging`: iOS-style snap paging on a row's snap stops.
 *
 * Mirrors upstream `SnapPaging.ts` and `snapPagingValue.ts` on NSH's
 * animation runtime. Bind `x` to the track's translateX and drive the
 * controller with buttons or touch/pan callbacks.
 */
import { Animated, createAnimatedValue, reduceMotion } from "nsh";
import type { AnimatedValue } from "nsh";

/** What one flick moves. `'view'` moves one view and lands on the item start
 * edge nearest one viewport on; `'item'` moves one item. */
export type SnapPageMode = "view" | "item";

/** One item's box along the row's leading edge, in points. */
export interface SnapPagingItem {
  /** Start edge from the row's leading edge. */
  start: number;
  /** End edge from the row's leading edge. */
  end: number;
}

/** The stops a row snaps on, and the items native snap skips at the end page. */
export interface SnapPages {
  /** One stop per page, ascending. */
  stops: number[];
  /** Item indices skipped by the end page's rule. */
  skipped: number[];
}

/** Options of `createSnapPaging`. */
export interface SnapPagingOptions {
  /** What one flick moves. Defaults to `'view'`. */
  pages?: SnapPageMode | null;
  /** Initial number of items, used with the other initial geometry fields. */
  itemCount?: number | null;
  /** Initial uniform item width in points. */
  itemWidth?: number | null;
  /** Gap between items in points. Defaults to 0. */
  gap?: number | null;
  /** Row's visible width in points. */
  viewportWidth?: number | null;
  /** Row's leading inset in points. Defaults to 0. */
  paddingStart?: number | null;
  /** Row's trailing inset in points. Defaults to 0. */
  paddingEnd?: number | null;
  /** Called when the target page changes. */
  onPageChange?: ((page: number) => void) | null;
  /** Called when a page move comes to rest. */
  onSettle?: ((page: number) => void) | null;
}

/** The snap paging controller returned by `createSnapPaging`. */
export interface SnapPaging {
  /** Replaces the row's item geometry: each item's width in points, the gap
   * between items, the row's visible width and its padding insets. */
  setLayout(
    itemWidths: readonly number[],
    gap: number,
    viewportWidth: number,
    paddingStart: number,
    paddingEnd: number,
  ): void;
  /** Updates the page size used by a flick. A new value applies from the next
   * flick. */
  setPages(pages: SnapPageMode): void;
  /** The row's stops, one per page, ascending. */
  stops(): number[];
  /** The row's pages: the stops for `{pages: 'item'}`, or the view pages
   * anchored at the takeover stop for `{pages: 'view'}`. */
  pages(): number[];
  /** The target page index, clamped to the page count. */
  readonly currentPage: number;
  /** Number of pages. */
  readonly pageCount: number;
  /** The content offset on screen now, toward the end, in points. */
  readonly position: number;
  /** Where the current page rests, toward the end, in points. */
  readonly targetPosition: number;
  /** How far the row can scroll, in points. */
  readonly travel: number;
  /** The row's visible width in points. */
  readonly viewWidth: number;
  /** Whether a drag is in progress or a settle is moving the row. */
  readonly isMoving: boolean;
  /** Whether a finger is holding the row. */
  readonly isDragging: boolean;
  /** The row's track translation value, bound to `translateX`. */
  readonly x: AnimatedValue;
  /** The page whose rest is nearest `position`. */
  nearestPageAt(position: number): number;
  /** Starts holding the row where it is shown, stopping any settle. */
  beginPan(): void;
  /** Moves the held row by the finger's horizontal translation in points.
   * Dragging left (negative translation) advances toward the end. */
  panTo(translation: number): void;
  /** Ends the held row with the content velocity in points/s toward the end. */
  endPan(velocity: number): void;
  /** Cancels a held row and settles it on the nearest page. */
  cancelPan(): void;
  /** Moves to page `index`, clamped to the page count. Animated by default. */
  goToPage(index: number, animated?: boolean | null): void;
  /** Moves to the next page, clamped to the last page. */
  next(animated?: boolean | null): void;
  /** Moves to the previous page, clamped to the first page. */
  prev(animated?: boolean | null): void;
  /** Moves the row to `offset` (clamped to the row's travel) and snaps the
   * target page to the nearest page. */
  scrollTo(offset: number, animated?: boolean | null): void;
  /** Stops every motion and lets go of the row; the controller does nothing
   * after this. */
  destroy(): void;
}

/** Released at least this fast (points/s), the row pages in the direction of
 * the velocity, from any content position. */
export const PAGING_ADVANCE_SPEED = 300;
/** A settle velocity slower than this (points/s) is zeroed, so the settle
 * starts at rest. */
export const PAGING_VELOCITY_FLOOR = 225;
/** Slower releases settle on the page nearest the content position; past half
 * a page, the next one. */
export const PAGING_COMMIT_FRACTION = 0.5;
/** A release travels at most this many pages from the page it started on. */
export const PAGING_MAX_PAGES_FROM_START = 1;

const SETTLE_SPRING = { stiffness: 254.8, damping: 28.43, mass: 1 } as const;

function finite(value: number | null | undefined, fallback = 0): number {
  return typeof value === "number" && Number.isFinite(value) ? value : fallback;
}

/** The stop nearest `at`, or `at` itself when the row has no stops. */
export function nearestStop(stops: readonly number[], at: number): number {
  if (stops.length === 0) return at;
  let best = stops[0];
  for (let i = 1; i < stops.length; i += 1) {
    if (Math.abs(stops[i] - at) < Math.abs(best - at)) best = stops[i];
  }
  return best;
}

/** The view pages from stop `anchor`. Each lies on the stop nearest one view
 * on from the last, and at least one stop on. */
export function viewPages(
  stops: readonly number[],
  anchor: number,
  width: number,
): number[] {
  if (stops.length === 0) return [0];
  const clampedAnchor = Math.min(Math.max(anchor, 0), stops.length - 1);
  const nearest = (to: number) => {
    let best = 0;
    for (let i = 1; i < stops.length; i += 1) {
      if (Math.abs(stops[i] - to) < Math.abs(stops[best] - to)) best = i;
    }
    return best;
  };
  const pageWidth = Number.isFinite(width) && width > 0 ? width : 1;
  const pages = [stops[clampedAnchor]];
  let i = clampedAnchor;
  while (i < stops.length - 1) {
    i = Math.max(nearest(stops[i] + pageWidth), i + 1);
    pages.push(stops[i]);
  }
  i = clampedAnchor;
  while (i > 0) {
    i = Math.min(nearest(stops[i] - pageWidth), i - 1);
    pages.unshift(stops[i]);
  }
  return pages;
}

/** The scale a scaled ancestor gives the row's rects: the rect's width over
 * the row's layout width. */
export function rowScale(layoutWidth: number, rectWidth: number): number {
  return layoutWidth > 0 && rectWidth > 0 ? rectWidth / layoutWidth : 1;
}

/** How far the row's items reach, start to end, in the row's layout pixels. */
export function itemsSpan(items: readonly SnapPagingItem[], scale = 1): number {
  if (items.length === 0) return 0;
  const s = Number.isFinite(scale) && scale > 0 ? scale : 1;
  let start = Number.POSITIVE_INFINITY;
  let end = Number.NEGATIVE_INFINITY;
  for (const item of items) {
    start = Math.min(start, item.start / s);
    end = Math.max(end, item.end / s);
  }
  return Math.max(0, end - start);
}

/** The row's stops, one per page. Stops closer than half a point are one
 * stop. A stop within half its preceding step of the end is the end page,
 * which rests where the row ends; its items are `skipped`. */
export function snapPages(
  items: readonly SnapPagingItem[],
  shown: number,
  end: number,
  paddingStart = 0,
): SnapPages {
  const maxEnd = Math.max(0, finite(end));
  const stops: number[] = [];
  const owners: number[][] = [];
  items.forEach((item, index) => {
    const stop = Math.min(Math.max(item.start + finite(shown) - finite(paddingStart), 0), maxEnd);
    if (stops.length === 0 || stop > stops[stops.length - 1] + 0.5) {
      stops.push(stop);
      owners.push([index]);
    } else {
      owners[owners.length - 1].push(index);
    }
  });
  const n = stops.length;
  if (
    n >= 3 &&
    stops[n - 1] >= maxEnd - 0.5 &&
    stops[n - 1] - stops[n - 2] < (stops[n - 2] - stops[n - 3]) / 2
  ) {
    const skipped = owners.splice(n - 2, 1)[0] ?? [];
    stops.splice(n - 2, 1);
    return { stops, skipped };
  }
  if (stops.length === 0) stops.push(0);
  return { stops, skipped: [] };
}

function nearestPageIn(
  pages: readonly number[],
  position: number,
  first: number,
  last: number,
): number {
  let best = first;
  let bestDistance = Number.POSITIVE_INFINITY;
  for (let i = first; i <= last; i += 1) {
    const distance = Math.abs(pages[i] - position);
    if (distance < bestDistance) {
      best = i;
      bestDistance = distance;
    }
  }
  return best;
}

/** The page a release settles on, applying UIKit's measured paging rule. */
export function pageForRelease(
  pages: readonly number[],
  position: number,
  velocity: number,
  startIndex: number,
): number {
  if (pages.length === 0) return 0;
  const from = Math.min(Math.max(startIndex, 0), pages.length - 1);
  const v = finite(velocity);
  const absolute = Math.abs(v);
  const reach = PAGING_MAX_PAGES_FROM_START;
  const first = Math.max(0, from - reach);
  const last = Math.min(pages.length - 1, from + reach);
  const span = Math.abs(pages[pages.length - 1] - pages[0]);
  const tolerance = Math.max(span * 1e-6, 1e-6);
  let target = nearestPageIn(pages, position, first, last);
  if (absolute >= PAGING_ADVANCE_SPEED) {
    let next = -1;
    if (v > 0) {
      next = pages.findIndex((page) => page > position + tolerance);
    } else {
      for (let i = pages.length - 1; i >= 0; i -= 1) {
        if (pages[i] < position - tolerance) {
          next = i;
          break;
        }
      }
    }
    if (next !== -1 && (v > 0 ? next > target : next < target)) {
      target = next;
    }
  }
  if (v !== 0) {
    const start = pages[from];
    if ((v > 0 && start > position) || (v < 0 && start < position)) {
      target = from;
    }
  }
  return Math.min(Math.max(target, first), last);
}

type SnapMotion =
  | { kind: "rest"; value: number }
  | { kind: "spring"; from: number; to: number; v0: number; start: number };

function nowMs(): number {
  try {
    if (typeof performance !== "undefined" && typeof performance.now === "function") {
      return performance.now();
    }
  } catch {
    // Fall back to wall time.
  }
  return Date.now();
}

function readReducedMotion(): boolean {
  try {
    return typeof reduceMotion === "function" ? Boolean(reduceMotion()) : false;
  } catch {
    return false;
  }
}

function sampleSpring(
  from: number,
  to: number,
  v0: number,
  stiffness: number,
  damping: number,
  mass: number,
  elapsedSeconds: number,
): [number, number] {
  const t = Math.max(0, elapsedSeconds);
  const x0 = from - to;
  const m = Math.max(mass, 1e-6);
  const w0 = Math.sqrt(stiffness / m);
  const zeta = damping / (2 * Math.sqrt(stiffness * m));
  let x: number;
  let v: number;
  if (zeta < 1) {
    const wd = w0 * Math.sqrt(1 - zeta * zeta);
    const a = x0;
    const b = (v0 + zeta * w0 * x0) / wd;
    const e = Math.exp(-zeta * w0 * t);
    const s = Math.sin(wd * t);
    const co = Math.cos(wd * t);
    x = e * (a * co + b * s);
    v = e * ((b * wd - zeta * w0 * a) * co - (a * wd + zeta * w0 * b) * s);
  } else if (Math.abs(zeta - 1) < 1e-9) {
    const e = Math.exp(-w0 * t);
    const b = v0 + w0 * x0;
    x = e * (x0 + b * t);
    v = e * (b - w0 * (x0 + b * t));
  } else {
    const s = Math.sqrt(zeta * zeta - 1);
    const r1 = -w0 / (zeta + s);
    const r2 = -w0 * (zeta + s);
    const c1 = (v0 - r2 * x0) / (r1 - r2);
    const c2 = x0 - c1;
    const e1 = Math.exp(r1 * t);
    const e2 = Math.exp(r2 * t);
    x = c1 * e1 + c2 * e2;
    v = c1 * r1 * e1 + c2 * r2 * e2;
  }
  if (Math.abs(x) < 0.001 && Math.abs(v) < 0.001) return [to, 0];
  return [to + x, v];
}

function sampleMotion(motion: SnapMotion, now: number): [number, number] {
  if (motion.kind === "rest") return [motion.value, 0];
  return sampleSpring(
    motion.from,
    motion.to,
    motion.v0,
    SETTLE_SPRING.stiffness,
    SETTLE_SPRING.damping,
    SETTLE_SPRING.mass,
    (now - motion.start) / 1000,
  );
}

/**
 * Create a snap paging controller for a row of snap items. Call `setLayout`
 * with the row's geometry, bind `x` to the track's translateX, and drive it
 * with buttons or touch/pan callbacks.
 */
export function createSnapPaging(options: SnapPagingOptions = {}): SnapPaging {
  let mode: SnapPageMode = options.pages === "item" ? "item" : "view";
  let items: SnapPagingItem[] = [];
  let viewWidth = 1;
  let travel = 0;
  let paddingStart = 0;
  let position = 0;
  let targetPosition = 0;
  let targetIndex = 0;
  let anchor = 0;
  let startIndex = 0;
  let startPosition = 0;
  let dragging = false;
  let pendingMode: SnapPageMode | null = null;
  let motion: SnapMotion = { kind: "rest", value: 0 };
  let generation = 0;
  let destroyed = false;

  const x = createAnimatedValue(0);
  const onPageChange = options.onPageChange ?? null;
  const onSettle = options.onSettle ?? null;

  // Host frame keep-alive: promises from Animated.spring settle only while
  // frames keep being dispatched on QuickJS/desktop hosts.
  let keepValue: AnimatedValue | null = null;
  let keepAnimation: { stop(): void } | null = null;
  let keepPromise: Promise<unknown> | null = null;
  let keepToken = 0;
  const cancelKeep = () => {
    keepToken += 1;
    const animation = keepAnimation;
    keepAnimation = null;
    keepPromise = null;
    if (animation != null) {
      try {
        animation.stop();
      } catch {
        // Already stopped.
      }
    }
  };
  const keepFrames = (durationMs: number) => {
    cancelKeep();
    try {
      if (keepValue == null) {
        keepValue = createAnimatedValue(0);
      }
      keepValue.set(0);
      const animation = Animated.timing(keepValue, {
        toValue: 1,
        duration: Math.max(50, durationMs),
      });
      const token = keepToken;
      keepAnimation = animation;
      const promise = animation.start();
      keepPromise = promise;
      const release = () => {
        if (keepToken === token) {
          keepAnimation = null;
          keepPromise = null;
        }
      };
      promise.then(release, release);
    } catch {
      keepAnimation = null;
      keepPromise = null;
    }
  };

  const layoutStops = () => snapPages(items, 0, travel, paddingStart).stops;

  const pagesFromStops = (stops: readonly number[]): number[] => {
    if (mode === "item") return [...stops];
    const clampedAnchor = Math.min(anchor, Math.max(0, stops.length - 1));
    return viewPages(stops, clampedAnchor, Math.max(1, viewWidth));
  };

  const currentPages = () => pagesFromStops(layoutStops());

  const nearestStopIndex = (stops: readonly number[], at: number) => {
    if (stops.length === 0) return 0;
    let best = 0;
    let bestDistance = Number.POSITIVE_INFINITY;
    for (let i = 0; i < stops.length; i += 1) {
      const distance = Math.abs(stops[i] - at);
      if (distance < bestDistance) {
        best = i;
        bestDistance = distance;
      }
    }
    return best;
  };

  const positionNow = () => {
    if (destroyed) return position;
    return sampleMotion(motion, nowMs())[0];
  };

  const syncX = (next: number) => {
    x.set(-next);
  };

  const notifySettle = (index: number, token: number) => {
    if (destroyed || generation !== token) return;
    onSettle?.(index);
  };

  const applyModeInPlace = (nextMode: SnapPageMode) => {
    if (mode === nextMode) return;
    const oldPages = currentPages();
    const anchorPosition = oldPages[targetIndex] ?? position;
    mode = nextMode;
    const nextPages = currentPages();
    if (nextPages.length > 0) {
      targetIndex = nearestPageIn(nextPages, anchorPosition, 0, nextPages.length - 1);
      targetPosition = nextPages[targetIndex];
    } else {
      targetIndex = 0;
      targetPosition = 0;
    }
  };

  const flushPendingMode = (at: number) => {
    if (destroyed || pendingMode == null) return;
    const modeToApply = pendingMode;
    pendingMode = null;
    if (mode === modeToApply) return;
    mode = modeToApply;
    const pages = currentPages();
    if (pages.length > 0) {
      targetIndex = nearestPageIn(pages, at, 0, pages.length - 1);
      targetPosition = pages[targetIndex];
    } else {
      targetIndex = 0;
      targetPosition = at;
    }
  };

  const settle = (to: number, index: number, velocity: number) => {
    if (destroyed) return;
    const now = nowMs();
    const [from, currentVelocity] = sampleMotion(motion, now);
    const inherited = motion.kind === "spring" ? currentVelocity : 0;
    const effectiveVelocity = velocity !== 0 ? velocity : inherited;
    generation += 1;
    const token = generation;
    dragging = false;
    targetPosition = to;
    targetIndex = index;
    const animated = !readReducedMotion() && Math.abs(to - from) > 0.01;
    if (!animated) {
      cancelKeep();
      x.stop();
      motion = { kind: "rest", value: to };
      position = to;
      syncX(to);
      flushPendingMode(to);
      notifySettle(index, token);
      return;
    }
    motion = { kind: "spring", from, to, v0: effectiveVelocity, start: now };
    keepFrames(1200);
    x.stop();
    Animated.spring(x, {
      toValue: -to,
      ...SETTLE_SPRING,
      velocity: -effectiveVelocity,
    })
      .start()
      .then(
        ({ finished }: { finished: boolean }) => {
          if (!finished || destroyed || generation !== token) return;
          position = to;
          motion = { kind: "rest", value: to };
          keepFrames(300);
          flushPendingMode(to);
          notifySettle(index, token);
        },
        () => {},
      );
  };

  const moveToPage = (index: number, animated: boolean) => {
    if (destroyed) return;
    const pages = currentPages();
    if (pages.length === 0) return;
    const nextIndex = Math.min(Math.max(index, 0), pages.length - 1);
    const nextPosition = pages[nextIndex];
    const previousTarget = targetIndex;
    targetIndex = nextIndex;
    if (previousTarget !== nextIndex) onPageChange?.(nextIndex);
    if (destroyed) return;
    if (animated) {
      settle(nextPosition, nextIndex, 0);
    } else {
      generation += 1;
      dragging = false;
      cancelKeep();
      x.stop();
      motion = { kind: "rest", value: nextPosition };
      position = nextPosition;
      targetPosition = nextPosition;
      targetIndex = nextIndex;
      syncX(nextPosition);
      notifySettle(nextIndex, generation);
    }
  };

  const controller: SnapPaging = {
    setLayout(itemWidths, gap, nextViewportWidth, nextPaddingStart, nextPaddingEnd) {
      if (destroyed) return;
      const g = Math.max(0, finite(gap));
      const vw = Math.max(0, finite(nextViewportWidth));
      const ps = Math.max(0, finite(nextPaddingStart));
      const pe = Math.max(0, finite(nextPaddingEnd));
      let cursor = ps;
      const nextItems: SnapPagingItem[] = [];
      itemWidths.forEach((width, index) => {
        const w = Math.max(0, finite(width));
        if (index > 0) cursor += g;
        nextItems.push({ start: cursor, end: cursor + w });
        cursor += w;
      });
      const contentWidth = nextItems.length === 0 ? 0 : nextItems[nextItems.length - 1].end + pe;
      const now = nowMs();
      const [from, currentVelocity] = sampleMotion(motion, now);
      const wasDragging = dragging;
      const wasSpring = !wasDragging && motion.kind === "spring";
      items = nextItems;
      viewWidth = Math.max(1, vw - ps - pe);
      travel = Math.max(0, contentWidth - vw);
      paddingStart = ps;
      const pages = currentPages();
      if (wasSpring && pages.length > 0) {
        targetIndex = Math.min(targetIndex, pages.length - 1);
        targetPosition = pages[targetIndex];
        settle(targetPosition, targetIndex, currentVelocity);
        return;
      }
      const clamped = Math.min(Math.max(from, 0), travel);
      anchor = nearestStopIndex(layoutStops(), clamped);
      const nextPages = currentPages();
      const nextTarget = nextPages.length === 0
        ? 0
        : wasDragging
          ? Math.min(targetIndex, nextPages.length - 1)
          : nearestPageIn(nextPages, clamped, 0, nextPages.length - 1);
      generation += 1;
      cancelKeep();
      x.stop();
      dragging = wasDragging;
      motion = { kind: "rest", value: clamped };
      position = clamped;
      if (wasDragging) startPosition = clamped;
      targetIndex = nextTarget;
      targetPosition = nextPages[nextTarget] ?? clamped;
      syncX(clamped);
    },
    setPages(nextMode) {
      if (destroyed) return;
      const normalized = nextMode === "item" ? "item" : "view";
      if (dragging) {
        pendingMode = normalized;
        return;
      }
      pendingMode = null;
      applyModeInPlace(normalized);
    },
    stops() {
      return layoutStops();
    },
    pages() {
      return currentPages();
    },
    get currentPage() {
      const count = currentPages().length;
      return count === 0 ? 0 : Math.min(targetIndex, count - 1);
    },
    get pageCount() {
      return currentPages().length;
    },
    get position() {
      return positionNow();
    },
    get targetPosition() {
      return targetPosition;
    },
    get travel() {
      return travel;
    },
    get viewWidth() {
      return viewWidth;
    },
    get isMoving() {
      return dragging || motion.kind === "spring";
    },
    get isDragging() {
      return dragging;
    },
    get x() {
      return x;
    },
    nearestPageAt(at) {
      const pages = currentPages();
      if (pages.length === 0) return 0;
      return nearestPageIn(pages, at, 0, pages.length - 1);
    },
    beginPan() {
      if (destroyed) return;
      if (pendingMode != null) {
        applyModeInPlace(pendingMode);
        pendingMode = null;
      }
      const [at] = sampleMotion(motion, nowMs());
      anchor = nearestStopIndex(layoutStops(), at);
      const pages = currentPages();
      generation += 1;
      cancelKeep();
      x.stop();
      dragging = true;
      motion = { kind: "rest", value: at };
      position = at;
      startPosition = at;
      startIndex = pages.length === 0 ? 0 : nearestPageIn(pages, at, 0, pages.length - 1);
      syncX(at);
    },
    panTo(translation) {
      if (destroyed || !dragging) return;
      const next = Math.min(Math.max(startPosition - finite(translation), 0), travel);
      motion = { kind: "rest", value: next };
      position = next;
      syncX(next);
    },
    endPan(velocity) {
      if (destroyed || !dragging) return;
      const pages = currentPages();
      if (pages.length === 0) return;
      const v = finite(velocity);
      const nextIndex = pageForRelease(pages, position, v, startIndex);
      const previousTarget = targetIndex;
      if (previousTarget !== nextIndex) onPageChange?.(nextIndex);
      if (destroyed) return;
      const settleVelocity = Math.abs(v) < PAGING_VELOCITY_FLOOR ? 0 : v;
      settle(pages[nextIndex], nextIndex, settleVelocity);
    },
    cancelPan() {
      if (destroyed || !dragging) return;
      const pages = currentPages();
      if (pages.length === 0) return;
      const nextIndex = nearestPageIn(pages, position, 0, pages.length - 1);
      if (targetIndex !== nextIndex) onPageChange?.(nextIndex);
      if (destroyed) return;
      settle(pages[nextIndex], nextIndex, 0);
    },
    goToPage(index, animated) {
      moveToPage(index, animated ?? true);
    },
    next(animated) {
      if (destroyed) return;
      const pages = currentPages();
      if (pages.length === 0) return;
      moveToPage(Math.min(targetIndex + 1, pages.length - 1), animated ?? true);
    },
    prev(animated) {
      if (destroyed) return;
      moveToPage(Math.max(targetIndex - 1, 0), animated ?? true);
    },
    scrollTo(offset, animated) {
      if (destroyed) return;
      if (!dragging) {
        const [at] = sampleMotion(motion, nowMs());
        anchor = nearestStopIndex(layoutStops(), at);
      }
      const pages = currentPages();
      if (pages.length === 0) return;
      const to = Math.min(Math.max(finite(offset), 0), travel);
      const nextIndex = nearestPageIn(pages, to, 0, pages.length - 1);
      const previousTarget = targetIndex;
      if (previousTarget !== nextIndex) onPageChange?.(nextIndex);
      if (destroyed) return;
      if (animated ?? true) {
        settle(to, nextIndex, 0);
      } else {
        generation += 1;
        dragging = false;
        cancelKeep();
        x.stop();
        motion = { kind: "rest", value: to };
        position = to;
        targetPosition = to;
        targetIndex = nextIndex;
        syncX(to);
        notifySettle(nextIndex, generation);
      }
    },
    destroy() {
      if (destroyed) return;
      const at = sampleMotion(motion, nowMs())[0];
      destroyed = true;
      dragging = false;
      pendingMode = null;
      generation += 1;
      cancelKeep();
      x.stop();
      position = at;
      motion = { kind: "rest", value: at };
      syncX(at);
    },
  };

  if (options.itemCount != null) {
    controller.setLayout(
      Array.from({ length: Math.max(0, Math.floor(finite(options.itemCount))) }, () =>
        Math.max(0, finite(options.itemWidth)),
      ),
      Math.max(0, finite(options.gap)),
      Math.max(0, finite(options.viewportWidth)),
      Math.max(0, finite(options.paddingStart)),
      Math.max(0, finite(options.paddingEnd)),
    );
  }

  return controller;
}
