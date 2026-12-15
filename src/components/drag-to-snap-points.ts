/**
 * `createDragToSnapPoints`: lets a drag move an element along one axis and
 * settles it on snap points when released.
 *
 * The controller owns an animated offset value (bind it to translation) and
 * a companion opacity value for Reduce Motion cross-fades. Feed it the drag
 * with `begin`, `moveTo` and `end`, or settle without a drag via `settleTo`.
 */
import { Animated, createAnimatedValue, reduceMotion } from "nsh";
import type { AnimatedValue } from "./animated-value";

/** The default release speed, in points/s, above which a drag carries to the
 * next snap point: the flick speed measured for UIKit's sheet. */
export const DEFAULT_FLICK_THRESHOLD = 1008;

/** The axis the dragged element moves along. */
export type SnapAxis = "x" | "y";

/** Options of `createDragToSnapPoints`. */
export interface DragToSnapPointsOptions {
  /** The axis the element moves along. */
  axis: SnapAxis;
  /** Offsets in points along `axis` from the resting position, sorted before
   * use (`onSettle` and `settleTo` count in that order). An empty list makes
   * the drag do nothing and warns in development. */
  snapPoints: ReadonlyArray<number>;
  /** A release faster than this, in points/s, carries to the next snap point
   * in its direction. Defaults to 1008. */
  flickThreshold?: number | null;
  /** Called with the snap point's index once the element settles on it. */
  onSettle: (index: number) => void;
  /** Apply iOS-style rubber-band resistance when a drag moves past the first
   * or last snap point (off by default, preserving one-for-one travel). */
  rubberBand?: boolean | null;
}

/** A controller that lets a drag move an element along one axis and settles
 * it on its snap points when released. */
export interface DragToSnapPoints {
  /** Settles the element on the snap point at `index` without a drag (the
   * keyboard path), then calls `onSettle`. An index outside the snap points
   * does nothing and warns in development. */
  settleTo(index: number): void;
  /** Records the drag's start position and snap point. */
  begin(): void;
  /** Draws the element at the drag's start plus `translation`. */
  moveTo(translation: number): void;
  /** Ends the drag at `translation` with `velocity` (points/s), settles on
   * the resolved snap point and calls `onSettle` once it arrives. */
  end(translation: number, velocity: number): void;
  /** Cancels a drag in progress and settles back on the snap point it
   * started from. */
  cancel(): void;
  /** Replaces the snap points (for a layout change), keeping the nearest
   * snapped index. */
  setSnapPoints(snapPoints: ReadonlyArray<number>): void;
  /** The dragged element's offset value, bound to its translation. */
  readonly value: AnimatedValue;
  /** The companion opacity value used for Reduce Motion cross-fades. */
  readonly opacity: AnimatedValue;
  /** The snap points, ascending. */
  readonly snapPoints: ReadonlyArray<number>;
  /** The axis the element moves along. */
  readonly axis: SnapAxis;
  /** The snap point index the element rests on or is settling toward. */
  readonly targetIndex: number;
  /** Where the element is on screen now, along the axis. */
  readonly position: number;
  /** Whether a drag is in progress. */
  readonly isDragging: boolean;
  /** Removes every listener and stops the element where it is. */
  destroy(): void;
}

const SETTLE_SPRING = { stiffness: 385.5, damping: 33.8, mass: 1 } as const;

// Keep the host frame loop alive briefly after a settle so callbacks that
// update application state render their follow-up frames on every host.
const awake: unknown[] = [];

function keepFrames(durationMs: number): void {
  try {
    const dummy = createAnimatedValue(0);
    const animation = Animated.timing(dummy, {
      toValue: 1,
      duration: Math.max(50, durationMs),
    });
    const entry = { dummy, animation };
    awake.push(entry);
    const release = () => {
      const index = awake.indexOf(entry);
      if (index >= 0) {
        awake.splice(index, 1);
      }
    };
    animation.start().then(release, release);
  } catch {
    // Frame keep-alive is best-effort.
  }
}

function devWarn(message: string): void {
  try {
    if (typeof process === "undefined" || process.env?.NODE_ENV !== "production") {
      console.warn(`createDragToSnapPoints: ${message}`);
    }
  } catch {
    // Never fail a gesture for a warning.
  }
}

function sortedSnapPoints(points: ReadonlyArray<number>): number[] {
  const finite = points.filter((value) => typeof value === "number" && Number.isFinite(value));
  if (finite.length < points.length) {
    devWarn("snapPoints must be numbers; the others are ignored.");
  }
  return [...finite].sort((a, b) => a - b);
}

function nearestIndex(points: ReadonlyArray<number>, position: number): number {
  let best = 0;
  let bestDistance = Number.POSITIVE_INFINITY;
  for (let i = 0; i < points.length; i += 1) {
    const distance = Math.abs(points[i] - position);
    if (distance < bestDistance) {
      best = i;
      bestDistance = distance;
    }
  }
  return best;
}

function releaseIndex(
  points: ReadonlyArray<number>,
  position: number,
  velocity: number,
  flickThreshold: number,
  start: number,
): number {
  let index = nearestIndex(points, position);
  if (Math.abs(velocity) >= flickThreshold) {
    if (velocity > 0) {
      const next = points.findIndex((point) => point > position);
      if (next !== -1 && next > index) {
        index = next;
      }
    } else {
      let next = -1;
      for (let i = points.length - 1; i >= 0; i -= 1) {
        if (points[i] < position) {
          next = i;
          break;
        }
      }
      if (next !== -1 && next < index) {
        index = next;
      }
    }
  }
  if (
    velocity !== 0 &&
    Math.sign(velocity) === Math.sign(start - position) &&
    start !== position
  ) {
    index = nearestIndex(points, start);
  }
  return index;
}

function rubberBand(overshoot: number, dimension: number): number {
  if (dimension <= 0 || overshoot === 0) {
    return 0;
  }
  const coefficient = 0.55;
  const c = dimension * coefficient;
  const sign = overshoot < 0 ? -1 : 1;
  return (1 - 1 / ((Math.abs(overshoot) * c) / dimension + 1)) * c * sign;
}

function applyBounds(points: ReadonlyArray<number>, position: number, resistance: boolean): number {
  if (!resistance || points.length === 0) {
    return position;
  }
  const first = points[0];
  const last = points[points.length - 1];
  const span = Math.max(1, last - first);
  if (position < first) {
    return first + rubberBand(position - first, span);
  }
  if (position > last) {
    return last + rubberBand(position - last, span);
  }
  return position;
}

function readReducedMotion(): boolean {
  try {
    return typeof reduceMotion === "function" ? Boolean(reduceMotion()) : false;
  } catch {
    return false;
  }
}

interface SettleFlight {
  generation: number;
  onPass?: unknown;
  passed: boolean;
}

/**
 * Lets a drag move an element along `axis` and settles it on `snapPoints` at
 * the release, then calls `onSettle(index)`.
 *
 * The release settles on the nearest snap point. A release faster than
 * `flickThreshold` carries to the next one in its direction. A release that
 * moves back toward the drag's start returns to the snap point it started
 * from. The settle springs from the release velocity. Under Reduce Motion,
 * a touch release cross-fades and a `settleTo` lands at once.
 */
export function createDragToSnapPoints(
  options: DragToSnapPointsOptions,
): DragToSnapPoints {
  const axis = options.axis;
  const flickThreshold =
    typeof options.flickThreshold === "number" && Number.isFinite(options.flickThreshold) && options.flickThreshold >= 0
      ? options.flickThreshold
      : DEFAULT_FLICK_THRESHOLD;
  const rubberBandEnabled = options.rubberBand === true;
  let points = sortedSnapPoints(options.snapPoints);
  if (points.length === 0) {
    devWarn("snapPoints is empty, so the drag does nothing.");
  }
  const value = createAnimatedValue(0);
  const opacity = createAnimatedValue(1);
  let targetIndex = points.length === 0 ? 0 : nearestIndex(points, 0);
  let current = 0;
  let startValue = 0;
  let startIndex = targetIndex;
  let dragging = false;
  let destroyed = false;
  let generation = 0;
  let flight: SettleFlight | null = null;

  const reportSettle = (index: number, gen: number) => {
    if (destroyed || gen !== generation) {
      return;
    }
    options.onSettle(index);
  };

  const settle = (index: number, velocity: number, touchRelease: boolean) => {
    if (destroyed || points.length === 0 || index < 0 || index >= points.length) {
      return;
    }
    const target = points[index];
    targetIndex = index;
    current = target;
    dragging = false;
    generation += 1;
    const gen = generation;
    flight = { generation: gen, passed: false };
    const reduced = readReducedMotion();
    if (reduced) {
      value.set(target);
      if (touchRelease) {
        opacity.set(0);
        keepFrames(600);
        Animated.timing(opacity, { toValue: 1, duration: 180 }).start().then(() => {
          if (!destroyed && generation === gen) {
            opacity.set(1);
          }
          if (flight?.generation === gen) {
            flight = null;
          }
          reportSettle(index, gen);
        });
      } else {
        opacity.set(1);
        if (flight?.generation === gen) {
          flight = null;
        }
        reportSettle(index, gen);
      }
      return;
    }
    opacity.set(1);
    keepFrames(1500);
    Animated.spring(value, {
      toValue: target,
      ...SETTLE_SPRING,
      ...(velocity !== 0 ? { velocity } : {}),
    })
      .start()
      .then(({ finished }) => {
        if (flight?.generation === gen) {
          flight = null;
        }
        if (finished) {
          reportSettle(index, gen);
        }
      });
  };

  return {
    get value() {
      return value;
    },
    get opacity() {
      return opacity;
    },
    get snapPoints() {
      return points;
    },
    get axis() {
      return axis;
    },
    get targetIndex() {
      return points.length === 0 ? 0 : Math.min(targetIndex, points.length - 1);
    },
    get position() {
      return current;
    },
    get isDragging() {
      return dragging;
    },
    settleTo(index) {
      if (destroyed) {
        return;
      }
      if (!Number.isInteger(index) || index < 0 || index >= points.length) {
        devWarn(`settleTo(${index}) is outside the ${points.length} snap points, so it does nothing.`);
        return;
      }
      dragging = false;
      settle(index, 0, false);
    },
    begin() {
      if (destroyed || points.length === 0) {
        return;
      }
      generation += 1;
      void value.stop();
      startIndex = Math.min(targetIndex, points.length - 1);
      startValue = current;
      dragging = true;
    },
    moveTo(translation) {
      if (destroyed || !dragging || points.length === 0) {
        return;
      }
      const position = applyBounds(points, startValue + translation, rubberBandEnabled);
      current = position;
      value.set(position);
    },
    end(translation, velocity) {
      if (destroyed || points.length === 0) {
        return;
      }
      if (!dragging) {
        startValue = current;
        startIndex = Math.min(targetIndex, points.length - 1);
      }
      const position = applyBounds(points, startValue + translation, rubberBandEnabled);
      current = position;
      dragging = false;
      const startPoint = points[Math.min(startIndex, points.length - 1)];
      const index = releaseIndex(points, position, velocity, flickThreshold, startPoint);
      value.set(position);
      settle(index, velocity, true);
    },
    cancel() {
      if (destroyed || points.length === 0) {
        return;
      }
      const index = dragging
        ? Math.min(startIndex, points.length - 1)
        : Math.min(targetIndex, points.length - 1);
      settle(index, 0, true);
    },
    setSnapPoints(snapPoints) {
      if (destroyed) {
        return;
      }
      const inFlight = dragging ? null : flight;
      const heading = inFlight == null ? null : points[targetIndex];
      const startPoint = dragging ? points[startIndex] : null;
      points = sortedSnapPoints(snapPoints);
      if (points.length === 0) {
        generation += 1;
        dragging = false;
        flight = null;
        void value.stop();
        targetIndex = 0;
        return;
      }
      const nearest = (position: number) => nearestIndex(points, position);
      if (inFlight != null && heading != null) {
        const next = nearest(heading);
        settle(next, 0, false);
        if (dragging) {
          startIndex = nearest(startPoint ?? startValue);
        }
        return;
      }
      targetIndex = nearest(startPoint ?? current);
      if (dragging) {
        startIndex = targetIndex;
      }
    },
    destroy() {
      if (destroyed) {
        return;
      }
      destroyed = true;
      dragging = false;
      generation += 1;
      flight = null;
      void value.stop();
      void opacity.stop();
    },
  };
}
