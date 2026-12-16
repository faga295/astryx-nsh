/**
 * `createDragToSnapPoints`: lets a drag move an element along one axis and
 * settles it on snap points when released.
 *
 * The controller owns an animated offset value (bind it to translation) and
 * a companion opacity value for Reduce Motion cross-fades. Feed it the drag
 * with `begin`, `moveTo` and `end`, or settle without a drag via `settleTo`.
 */
import { Animated, createAnimatedValue, reduceMotion } from "nsh";
import type { AnimatedValue } from "nsh";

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
  /** Ends the drag at `translation` with `velocity` (points/s), settles on the
   * resolved snap point and calls `onSettle` once it arrives. */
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

const SETTLE_SPRING = { stiffness: 157.9, damping: 25.13, mass: 1 } as const;
const SPRING_REST_DISPLACEMENT = 0.001;
const SPRING_REST_VELOCITY = 0.001;

type SnapMotion =
  | { kind: "rest"; value: number }
  | { kind: "spring"; from: number; to: number; v0: number; start: number };

interface SettleFlight {
  generation: number;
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
  if (Math.abs(x) < SPRING_REST_DISPLACEMENT && Math.abs(v) < SPRING_REST_VELOCITY) {
    return [to, 0];
  }
  return [to + x, v];
}

function sampleSnap(motion: SnapMotion, now: number): [number, number] {
  if (motion.kind === "rest") {
    return [motion.value, 0];
  }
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
  if (!(dimension > 0) || overshoot === 0) {
    return 0;
  }
  const x = Math.abs(overshoot);
  const banded = (1 - 1 / ((x * 0.55) / dimension + 1)) * dimension;
  return overshoot < 0 ? -banded : banded;
}

function rubberBandInverse(displayed: number, dimension: number): number {
  if (!(dimension > 0)) {
    return displayed;
  }
  const b = Math.abs(displayed);
  if (b >= dimension) {
    return displayed < 0 ? Number.NEGATIVE_INFINITY : Number.POSITIVE_INFINITY;
  }
  const x = ((dimension / 0.55) * b) / (dimension - b);
  return displayed < 0 ? -x : x;
}

function unclampBounds(
  points: ReadonlyArray<number>,
  position: number,
  resistance: boolean,
): number {
  if (!resistance || points.length === 0) {
    return position;
  }
  const first = points[0];
  const last = points[points.length - 1];
  const span = Math.max(1, last - first);
  if (position < first) {
    return first + rubberBandInverse(position - first, span);
  }
  if (position > last) {
    return last + rubberBandInverse(position - last, span);
  }
  return position;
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
    typeof options.flickThreshold === "number" &&
    Number.isFinite(options.flickThreshold) &&
    options.flickThreshold >= 0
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
  let motion: SnapMotion = { kind: "rest", value: 0 };
  let startValue = 0;
  let startPosition = 0;
  let startIndex = targetIndex;
  let dragging = false;
  let destroyed = false;
  let generation = 0;
  let flight: SettleFlight | null = null;

  // A single reusable frame keep-alive per controller; stopped whenever a
  // new settle, drag, snap list reset or destroy replaces it.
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

  const positionNow = (now = nowMs()): number => sampleSnap(motion, now)[0];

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
    const releaseVelocity = Number.isFinite(velocity) ? velocity : 0;
    targetIndex = index;
    dragging = false;
    generation += 1;
    const gen = generation;
    flight = { generation: gen };
    const reduced = readReducedMotion();
    if (reduced) {
      motion = { kind: "rest", value: target };
      value.set(target);
      if (touchRelease) {
        opacity.set(0);
        keepFrames(600);
        Animated.timing(opacity, { toValue: 1, duration: 180 }).start().then(
          ({ finished }) => {
            if (!finished || destroyed || generation !== gen) {
              return;
            }
            opacity.set(1);
            if (flight?.generation === gen) {
              flight = null;
            }
            keepFrames(300);
            reportSettle(index, gen);
          },
          () => {},
        );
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
    const now = nowMs();
    const [from, currentVelocity] = sampleSnap(motion, now);
    const effectiveVelocity = releaseVelocity !== 0 ? releaseVelocity : currentVelocity;
    const next: SnapMotion = {
      kind: "spring",
      from,
      to: target,
      v0: effectiveVelocity,
      start: now,
    };
    motion = next;
    keepFrames(1200);
    Animated.spring(value, {
      toValue: target,
      ...SETTLE_SPRING,
      velocity: effectiveVelocity,
    })
      .start()
      .then(
        ({ finished }) => {
          if (!finished || destroyed || generation !== gen || motion !== next) {
            return;
          }
          motion = { kind: "rest", value: target };
          if (flight?.generation === gen) {
            flight = null;
          }
          keepFrames(300);
          reportSettle(index, gen);
        },
        () => {},
      );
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
      return positionNow();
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
      const now = nowMs();
      const caught = positionNow(now);
      generation += 1;
      flight = null;
      cancelKeep();
      value.set(caught);
      opacity.set(1);
      motion = { kind: "rest", value: caught };
      startIndex = Math.min(targetIndex, points.length - 1);
      startPosition = caught;
      startValue = unclampBounds(points, caught, rubberBandEnabled);
      dragging = true;
    },
    moveTo(translation) {
      if (destroyed || !dragging || points.length === 0) {
        return;
      }
      const position = applyBounds(points, startValue + translation, rubberBandEnabled);
      motion = { kind: "rest", value: position };
      value.set(position);
    },
    end(translation, velocity) {
      if (destroyed || points.length === 0) {
        return;
      }
      if (!dragging) {
        const caught = positionNow();
        startPosition = caught;
        startValue = unclampBounds(points, caught, rubberBandEnabled);
        startIndex = Math.min(targetIndex, points.length - 1);
      }
      const position = applyBounds(points, startValue + translation, rubberBandEnabled);
      const releaseVelocity = Number.isFinite(velocity) ? velocity : 0;
      motion = { kind: "rest", value: position };
      dragging = false;
      const index = releaseIndex(
        points,
        position,
        releaseVelocity,
        flickThreshold,
        startPosition,
      );
      value.set(position);
      settle(index, releaseVelocity, true);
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
      const inFlight = !dragging && motion.kind === "spring" ? motion : null;
      const heading = inFlight == null ? null : points[targetIndex];
      const startPoint = dragging ? points[startIndex] : null;
      points = sortedSnapPoints(snapPoints);
      if (points.length === 0) {
        const position = positionNow();
        generation += 1;
        dragging = false;
        flight = null;
        cancelKeep();
        value.set(position);
        opacity.stop();
        opacity.set(1);
        motion = { kind: "rest", value: position };
        targetIndex = 0;
        return;
      }
      const nearest = (position: number) => nearestIndex(points, position);
      if (inFlight != null && heading != null) {
        settle(nearest(heading), 0, false);
        return;
      }
      const anchor = dragging ? (startPoint ?? startValue) : positionNow();
      targetIndex = nearest(anchor);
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
      cancelKeep();
      const position = positionNow();
      motion = { kind: "rest", value: position };
      value.set(position);
      opacity.stop();
    },
  };
}
