/**
 * `createAnimator`: drives an element's `x`, `y`, `scale`, `rotate` and
 * `opacity` channels with NSH's animation runtime.
 *
 * Bind the channel animated values into a View's style (`transform` and
 * `opacity`) or into a gesture prop, and drive them with `animate`, `decay`,
 * `set`, `shift`, `get`, `getVelocity`, `stop` and `destroy`.
 */
import { Animated, createAnimatedValue, reduceMotion } from "nsh";
import type { AnimatedValue } from "nsh";

/** A channel the animator drives. `x` and `y` translate in points, `scale`
 * scales about the transform origin (1 is its size), `rotate` turns in
 * degrees clockwise, and `opacity` fades from 0 to 1. */
export type AnimatorChannel = "x" | "y" | "scale" | "rotate" | "opacity";

/** Values by channel. A velocity uses the same keys, in units per second:
 * points/s, scale/s, degrees/s and opacity/s. */
export interface AnimatorValues {
  /** Horizontal translation in points. */
  x?: number | null;
  /** Vertical translation in points. */
  y?: number | null;
  /** Uniform scale (1 is the element's size). */
  scale?: number | null;
  /** Rotation in degrees clockwise. */
  rotate?: number | null;
  /** Opacity from 0 to 1. */
  opacity?: number | null;
}

/** Every channel's current value or velocity, as `get` and `getVelocity`
 * report it. */
export interface AnimatorSnapshot {
  /** Horizontal translation in points. */
  x: number;
  /** Vertical translation in points. */
  y: number;
  /** Uniform scale. */
  scale: number;
  /** Rotation in degrees clockwise. */
  rotate: number;
  /** Opacity from 0 to 1. */
  opacity: number;
}

/** Options of `Animator.animate`. */
export interface AnimatorAnimateOptions {
  /** Each channel's velocity at the start, such as a drag's release
   * velocity. A channel without one keeps the velocity it has on screen. */
  velocity?: AnimatorValues | null;
}

/** Options of `createAnimator`. Passing no argument starts every channel at
 * its rest value: `{x: 0, y: 0, scale: 1, rotate: 0, opacity: 1}`. */
export interface CreateAnimatorOptions {
  /** Rest values to start from; omitted channels use their rest value. */
  initial?: AnimatorValues | null;
}

/** The handle `createAnimator` returns. Bind its channel values to a view
 * and drive it with `animate`, `decay`, `set`, `shift`, `stop` and
 * `destroy`. */
export interface Animator {
  /** Springs the given channels to `target` on the state-change motion,
   * from wherever they are on screen. Resolves when they arrive or as soon
   * as a later call takes them over. */
  animate(target: AnimatorValues, options?: AnimatorAnimateOptions | null): Promise<void>;
  /** Coasts the given channels from a release velocity, slowing as a scroll
   * view's momentum does. Opacity stops at 0 or 1. */
  decay(velocity: AnimatorValues): Promise<void>;
  /** Puts the given channels at these values at once, ending their motion. */
  set(values: AnimatorValues): void;
  /** Moves the given channels by these amounts at once, keeping motion. */
  shift(offsets: AnimatorValues): void;
  /** Every channel's value on screen now. */
  get(): AnimatorSnapshot;
  /** Every channel's velocity on screen now, in units per second. */
  getVelocity(): AnimatorSnapshot;
  /** Halts every channel where it is on screen. */
  stop(): void;
  /** Stops every motion and lets go of the element; the animator does
   * nothing after this. */
  destroy(): void;
  /** Horizontal translation value, `x`. */
  readonly x: AnimatedValue;
  /** Vertical translation value, `y`. */
  readonly y: AnimatedValue;
  /** Uniform scale value. */
  readonly scale: AnimatedValue;
  /** Rotation value in degrees clockwise. */
  readonly rotate: AnimatedValue;
  /** Opacity value from 0 to 1. */
  readonly opacity: AnimatedValue;
  /** The value of one channel, for a generic binding. */
  channel(channel: AnimatorChannel): AnimatedValue;
}

const CHANNELS: readonly AnimatorChannel[] = ["x", "y", "scale", "rotate", "opacity"];
const REST: Readonly<Record<AnimatorChannel, number>> = {
  x: 0,
  y: 0,
  scale: 1,
  rotate: 0,
  opacity: 1,
};

const SPRING = { stiffness: 130.5, damping: 22.85, mass: 1 } as const;
const DECAY_K = 0.002;
const SPRING_REST_DISPLACEMENT = 0.001;
const SPRING_REST_VELOCITY = 0.001;

type Motion =
  | { kind: "rest"; value: number }
  | {
      kind: "spring";
      from: number;
      to: number;
      v0: number;
      start: number;
    }
  | {
      kind: "decay";
      from: number;
      v0: number;
      start: number;
      threshold: number;
      clamp: [number, number] | null;
      durationMs: number;
      rest: number;
    };

const DECAY_THRESHOLDS: Record<AnimatorChannel, number> = {
  x: 0.05,
  y: 0.05,
  scale: 0.0001,
  rotate: 0.01,
  opacity: 0.001,
};

interface CallState {
  active: boolean;
  remaining: number;
  resolve: () => void;
}

function isNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
}

function clamp(value: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, value));
}

function entries(values: AnimatorValues | null | undefined): Array<[AnimatorChannel, number]> {
  if (values == null) {
    return [];
  }
  const out: Array<[AnimatorChannel, number]> = [];
  for (const channel of CHANNELS) {
    const value = values[channel];
    if (isNumber(value)) {
      out.push([channel, value]);
    }
  }
  return out;
}

function readReducedMotion(): boolean {
  try {
    return typeof reduceMotion === "function" ? Boolean(reduceMotion()) : false;
  } catch {
    return false;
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

function simulateDecay(
  from: number,
  v0: number,
  threshold: number,
  bounds: [number, number] | null,
): { durationMs: number; rest: number } {
  if (bounds != null) {
    const lo = Math.min(bounds[0], bounds[1]);
    const hi = Math.max(bounds[0], bounds[1]);
    if (from < lo || from > hi) {
      return { durationMs: 0, rest: clamp(from, lo, hi) };
    }
  }
  const speed = Math.abs(v0);
  if (!Number.isFinite(speed) || !Number.isFinite(threshold) || threshold <= 0 || speed <= threshold) {
    return { durationMs: 0, rest: from };
  }
  let durationMs = Math.log(speed / threshold) / DECAY_K;
  let rest = from + (v0 / 2) * (1 - threshold / speed);
  if (bounds != null) {
    const lo = Math.min(bounds[0], bounds[1]);
    const hi = Math.max(bounds[0], bounds[1]);
    const bound = v0 > 0 ? hi : lo;
    const hits = v0 > 0 ? rest > bound : rest < bound;
    if (hits) {
      const distance = Math.abs(bound - from);
      const reach = 1 - (2 * distance) / speed;
      if (reach <= 0) {
        return { durationMs: 0, rest: bound };
      }
      const hitMs = -Math.log(reach) / DECAY_K;
      if (hitMs < durationMs) {
        durationMs = hitMs;
        rest = bound;
      } else {
        rest = clamp(rest, lo, hi);
      }
    } else {
      rest = clamp(rest, lo, hi);
    }
  }
  return { durationMs: Math.max(0, durationMs), rest };
}

function sampleDecayMotion(
  motion: {
    from: number;
    v0: number;
    start: number;
    clamp: [number, number] | null;
    durationMs: number;
    rest: number;
  },
  now: number,
): [number, number] {
  if (motion.durationMs <= 0) {
    return [motion.rest, 0];
  }
  const elapsed = Math.max(0, now - motion.start);
  if (elapsed >= motion.durationMs) {
    return [motion.rest, 0];
  }
  const decay = Math.exp(-DECAY_K * elapsed);
  let value = motion.from + (motion.v0 / 2) * (1 - decay);
  if (motion.clamp != null) {
    value = clamp(value, Math.min(...motion.clamp), Math.max(...motion.clamp));
  }
  return [value, motion.v0 * decay];
}

function sampleMotion(motion: Motion, now: number): [number, number] {
  if (motion.kind === "rest") {
    return [motion.value, 0];
  }
  if (motion.kind === "spring") {
    return sampleSpring(
      motion.from,
      motion.to,
      motion.v0,
      SPRING.stiffness,
      SPRING.damping,
      SPRING.mass,
      (now - motion.start) / 1000,
    );
  }
  return sampleDecayMotion(motion, now);
}

/**
 * Animates one element's `x`, `y`, `scale`, `rotate` and `opacity` channels
 * with NSH's animation runtime. Bind the returned channel values to a view
 * and drive them with `animate`, `set`, `shift`, `stop` and `destroy`. Under
 * Reduce Motion, moves and non-translation coasts land at once; translate
 * coasts keep their momentum.
 */
export function createAnimator(options?: CreateAnimatorOptions | null): Animator {
  const initial: Record<AnimatorChannel, number> = { ...REST };
  for (const [channel, value] of entries(options?.initial)) {
    initial[channel] = value;
  }
  const values: Record<AnimatorChannel, AnimatedValue> = {
    x: createAnimatedValue(initial.x),
    y: createAnimatedValue(initial.y),
    scale: createAnimatedValue(initial.scale),
    rotate: createAnimatedValue(initial.rotate),
    opacity: createAnimatedValue(initial.opacity),
  };
  const motions: Record<AnimatorChannel, Motion> = {
    x: { kind: "rest", value: initial.x },
    y: { kind: "rest", value: initial.y },
    scale: { kind: "rest", value: initial.scale },
    rotate: { kind: "rest", value: initial.rotate },
    opacity: { kind: "rest", value: initial.opacity },
  };
  const offset: Record<AnimatorChannel, number> = { x: 0, y: 0, scale: 0, rotate: 0, opacity: 0 };
  const owners: Record<AnimatorChannel, CallState | null> = {
    x: null,
    y: null,
    scale: null,
    rotate: null,
    opacity: null,
  };
  const tokens: Record<AnimatorChannel, number> = { x: 0, y: 0, scale: 0, rotate: 0, opacity: 0 };
  let destroyed = false;

  // One reusable keep-alive animation per animator keeps the host frame loop
  // alive just long enough for promise continuations to run, then stops.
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

  const snapshot = (source: Record<AnimatorChannel, number>): AnimatorSnapshot => ({
    x: source.x,
    y: source.y,
    scale: source.scale,
    rotate: source.rotate,
    opacity: source.opacity,
  });

  const resolveCall = (call: CallState) => {
    if (!call.active) {
      return;
    }
    call.active = false;
    call.resolve();
  };

  const takeOver = (channel: AnimatorChannel) => {
    const previous = owners[channel];
    owners[channel] = null;
    if (previous != null && previous.active) {
      resolveCall(previous);
    }
  };

  const finishChannel = (call: CallState | null, channel: AnimatorChannel) => {
    if (call == null || !call.active || owners[channel] !== call) {
      return;
    }
    call.remaining -= 1;
    if (call.remaining <= 0) {
      resolveCall(call);
      keepFrames(300);
    }
  };

  const newCall = (channels: readonly AnimatorChannel[]): { call: CallState; promise: Promise<void> } => {
    let resolve: () => void = () => {};
    const promise = new Promise<void>((done) => {
      resolve = done;
    });
    const call: CallState = {
      active: true,
      remaining: channels.length,
      resolve,
    };
    return { call, promise };
  };

  const watchSpring = (
    channel: AnimatorChannel,
    motion: Motion,
    target: number,
    token: number,
    call: CallState | null,
  ) => {
    const promise = Animated.spring(values[channel], {
      toValue: target - offset[channel],
      velocity: (motion as { v0: number }).v0,
      ...SPRING,
    }).start();
    promise.then(
      ({ finished }) => {
        if (finished && tokens[channel] === token && motions[channel] === motion) {
          motions[channel] = { kind: "rest", value: target };
          finishChannel(call, channel);
        }
      },
      () => {},
    );
  };

  const watchDecay = (
    channel: AnimatorChannel,
    motion: Motion,
    token: number,
    call: CallState | null,
  ) => {
    const decay = motion as Extract<Motion, { kind: "decay" }>;
    if (decay.durationMs <= 0) {
      values[channel].set(decay.rest - offset[channel]);
      if (tokens[channel] === token && motions[channel] === motion) {
        motions[channel] = { kind: "rest", value: decay.rest };
        finishChannel(call, channel);
      }
      return;
    }
    const frames = Math.max(1, Math.ceil(decay.durationMs / 16));
    const keyframes: number[] = [];
    for (let i = 0; i <= frames; i += 1) {
      const t = (decay.durationMs * i) / frames;
      const falloff = Math.exp(-DECAY_K * t);
      let value = decay.from + (decay.v0 / 2) * (1 - falloff);
      if (decay.clamp != null) {
        value = clamp(value, Math.min(...decay.clamp), Math.max(...decay.clamp));
      }
      keyframes.push(value - offset[channel]);
    }
    keyframes[frames] = decay.rest - offset[channel];
    const animation = Animated.keyframes(values[channel], {
      keyframes,
      duration: Math.max(1, decay.durationMs),
      easing: "linear",
    });
    animation.start().then(
      ({ finished }) => {
        if (finished && tokens[channel] === token && motions[channel] === motion) {
          motions[channel] = { kind: "rest", value: decay.rest };
          finishChannel(call, channel);
        }
      },
      () => {},
    );
  };

  const startSpring = (
    channel: AnimatorChannel,
    from: number,
    to: number,
    v0: number,
    now: number,
    call: CallState | null,
  ) => {
    tokens[channel] += 1;
    const token = tokens[channel];
    const motion: Motion = { kind: "spring", from, to, v0, start: now };
    motions[channel] = motion;
    watchSpring(channel, motion, to, token, call);
  };

  const handle: Animator = {
    get x() {
      return values.x;
    },
    get y() {
      return values.y;
    },
    get scale() {
      return values.scale;
    },
    get rotate() {
      return values.rotate;
    },
    get opacity() {
      return values.opacity;
    },
    channel(channel: AnimatorChannel) {
      return values[channel];
    },
    animate(target, animateOptions) {
      const list = entries(target);
      if (destroyed || list.length === 0) {
        return Promise.resolve();
      }
      const now = nowMs();
      const given = new Map(entries(animateOptions?.velocity));
      if (readReducedMotion()) {
        for (const [channel, value] of list) {
          takeOver(channel);
          tokens[channel] += 1;
          values[channel].set(value - offset[channel]);
          motions[channel] = { kind: "rest", value };
        }
        if (CHANNELS.every((channel) => motions[channel].kind === "rest")) {
          cancelKeep();
        }
        return Promise.resolve();
      }
      const { call, promise } = newCall(list.map(([channel]) => channel));
      for (const [channel, value] of list) {
        const [from, currentVelocity] = sampleMotion(motions[channel], now);
        const v0 = given.has(channel) ? (given.get(channel) as number) : currentVelocity;
        takeOver(channel);
        owners[channel] = call;
        startSpring(channel, from, value, v0, now, call);
      }
      keepFrames(2200);
      return promise;
    },
    decay(given) {
      const list = entries(given);
      if (destroyed || list.length === 0) {
        return Promise.resolve();
      }
      const now = nowMs();
      const reduced = readReducedMotion();
      const active: Array<
        [
          AnimatorChannel,
          number,
          number,
          number,
          [number, number] | null,
          { durationMs: number; rest: number },
        ]
      > = [];
      let longest = 0;
      for (const [channel, v0] of list) {
        const [from] = sampleMotion(motions[channel], now);
        takeOver(channel);
        tokens[channel] += 1;
        const bounds: [number, number] | null = channel === "opacity" ? [0, 1] : null;
        const threshold = DECAY_THRESHOLDS[channel];
        if (reduced && channel !== "x" && channel !== "y") {
          const { rest } = simulateDecay(from, v0, threshold, bounds);
          values[channel].set(rest - offset[channel]);
          motions[channel] = { kind: "rest", value: rest };
          continue;
        }
        const simulation = simulateDecay(from, v0, threshold, bounds);
        active.push([channel, from, v0, threshold, bounds, simulation]);
        longest = Math.max(longest, simulation.durationMs);
      }
      if (active.length === 0) {
        if (CHANNELS.every((channel) => motions[channel].kind === "rest")) {
          cancelKeep();
        }
        return Promise.resolve();
      }
      const { call, promise } = newCall(active.map(([channel]) => channel));
      for (const [channel, from, v0, threshold, bounds, simulation] of active) {
        owners[channel] = call;
        const motion: Motion = {
          kind: "decay",
          from,
          v0,
          start: now,
          threshold,
          clamp: bounds,
          durationMs: simulation.durationMs,
          rest: simulation.rest,
        };
        motions[channel] = motion;
        const token = tokens[channel];
        watchDecay(channel, motion, token, call);
      }
      keepFrames(longest + 350);
      return promise;
    },
    set(target) {
      if (destroyed) {
        return;
      }
      for (const [channel, value] of entries(target)) {
        takeOver(channel);
        tokens[channel] += 1;
        values[channel].flattenOffset();
        values[channel].set(value);
        motions[channel] = { kind: "rest", value };
        offset[channel] = 0;
      }
      if (CHANNELS.every((channel) => motions[channel].kind === "rest")) {
        cancelKeep();
      }
    },
    shift(offsets) {
      if (destroyed) {
        return;
      }
      const now = nowMs();
      for (const [channel, amount] of entries(offsets)) {
        const motion = motions[channel];
        const [beforeValue, beforeVelocity] = sampleMotion(motion, now);
        offset[channel] += amount;
        values[channel].setOffset(offset[channel]);
        const shifted = beforeValue + amount;
        if (motion.kind === "rest") {
          if (channel === "opacity") {
            const value = clamp(shifted, 0, 1);
            values[channel].set(value - offset[channel]);
            motions[channel] = { kind: "rest", value };
          } else {
            motions[channel] = { kind: "rest", value: shifted };
          }
          continue;
        }
        if (motion.kind === "decay") {
          if (channel === "opacity") {
            const from = clamp(shifted, 0, 1);
            const threshold = DECAY_THRESHOLDS.opacity;
            const simulation = simulateDecay(from, beforeVelocity, threshold, [0, 1]);
            tokens[channel] += 1;
            const token = tokens[channel];
            values[channel].set(from - offset[channel]);
            const next: Motion = {
              kind: "decay",
              from,
              v0: beforeVelocity,
              start: now,
              threshold,
              clamp: [0, 1],
              durationMs: simulation.durationMs,
              rest: simulation.rest,
            };
            motions[channel] = next;
            watchDecay(channel, next, token, owners[channel]);
          } else {
            motion.from += amount;
            motion.rest += amount;
          }
          continue;
        }
        // A running spring keeps its original target; only where it starts
        // from moves by the layout shift.
        const target = channel === "opacity" ? clamp(motion.to, 0, 1) : motion.to;
        const from = channel === "opacity" ? clamp(shifted, 0, 1) : shifted;
        if (channel === "opacity") {
          values[channel].set(from - offset[channel]);
        }
        const owner = owners[channel];
        startSpring(channel, from, target, beforeVelocity, now, owner);
        keepFrames(2200);
      }
    },
    get() {
      const now = nowMs();
      const out: Record<AnimatorChannel, number> = { ...REST };
      for (const channel of CHANNELS) {
        out[channel] = sampleMotion(motions[channel], now)[0];
      }
      return snapshot(out);
    },
    getVelocity() {
      const now = nowMs();
      const out: Record<AnimatorChannel, number> = { x: 0, y: 0, scale: 0, rotate: 0, opacity: 0 };
      for (const channel of CHANNELS) {
        out[channel] = sampleMotion(motions[channel], now)[1];
      }
      return snapshot(out);
    },
    stop() {
      if (destroyed) {
        return;
      }
      const now = nowMs();
      for (const channel of CHANNELS) {
        takeOver(channel);
        tokens[channel] += 1;
        const value = sampleMotion(motions[channel], now)[0];
        motions[channel] = { kind: "rest", value };
        values[channel].set(value - offset[channel]);
      }
      cancelKeep();
    },
    destroy() {
      if (destroyed) {
        return;
      }
      destroyed = true;
      const now = nowMs();
      for (const channel of CHANNELS) {
        takeOver(channel);
        tokens[channel] += 1;
        const value = sampleMotion(motions[channel], now)[0];
        motions[channel] = { kind: "rest", value };
        values[channel].set(value - offset[channel]);
      }
      cancelKeep();
    },
  };
  return handle;

}
