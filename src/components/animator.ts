/**
 * `createAnimator`: drives an element's `x`, `y`, `scale`, `rotate` and
 * `opacity` channels with NSH's animation runtime.
 *
 * Bind the channel animated values into a View's style (`transform` and
 * `opacity`) or into a gesture prop, and drive them with `animate`, `decay`,
 * `set`, `shift`, `get`, `getVelocity`, `stop` and `destroy`.
 */
import { Animated, createAnimatedValue, reduceMotion } from "nsh";
import type { AnimatedValue } from "./animated-value";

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

function isNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value);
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

/**
 * Animates one element's `x`, `y`, `scale`, `rotate` and `opacity` channels
 * with NSH's animation runtime. Bind the returned channel values to a view
 * and drive them with `animate`, `decay`, `set`, `shift`, `stop` and
 * `destroy`. Under Reduce Motion, moves and non-translation coasts land at
 * once; translate coasts keep their momentum.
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
  const current: Record<AnimatorChannel, number> = { ...initial };
  const velocity: Record<AnimatorChannel, number> = { x: 0, y: 0, scale: 0, rotate: 0, opacity: 0 };
  const offset: Record<AnimatorChannel, number> = { x: 0, y: 0, scale: 0, rotate: 0, opacity: 0 };
  let generation = 0;
  let destroyed = false;

  // Keep the host frame loop alive briefly after an animation settles so
  // awaited continuations run even on hosts that only drain promise jobs
  // on display frames. The entries stay referenced until their animation
  // resolves, so neither the value nor the composite is collected early.
  const awake: unknown[] = [];
  const keepFrames = (durationMs: number) => {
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
  };

  const snapshot = (source: Record<AnimatorChannel, number>): AnimatorSnapshot => ({
    x: source.x,
    y: source.y,
    scale: source.scale,
    rotate: source.rotate,
    opacity: source.opacity,
  });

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
      const gen = ++generation;
      const given = new Map(entries(animateOptions?.velocity));
      for (const [channel, value] of list) {
        current[channel] = value;
        if (given.has(channel)) {
          velocity[channel] = given.get(channel) as number;
        }
      }
      if (readReducedMotion()) {
        for (const [channel, value] of list) {
          values[channel].set(value - offset[channel]);
          velocity[channel] = 0;
        }
        return Promise.resolve();
      }
      const started = list.map(([channel, value]) => {
        const startVelocity = given.get(channel);
        return Animated.spring(values[channel], {
          toValue: value - offset[channel],
          ...(startVelocity != null ? { velocity: startVelocity } : {}),
        }).start();
      });
      keepFrames(3500);
      return Promise.all(started).then(() => {
        if (!destroyed && generation === gen) {
          for (const channel of CHANNELS) {
            velocity[channel] = 0;
          }
        }
      });
    },
    decay(given) {
      const list = entries(given);
      if (destroyed || list.length === 0) {
        return Promise.resolve();
      }
      const gen = ++generation;
      const reduced = readReducedMotion();
      const started: Array<Promise<{ finished: boolean }>> = [];
      let longest = 0;
      for (const [channel, v0] of list) {
        velocity[channel] = v0;
        const travel = v0 / 2;
        const resting = current[channel] + travel;
        if (Math.abs(v0) > 0.5) {
          longest = Math.max(longest, Math.log(Math.abs(v0) / 0.5) / 0.002);
        }
        if (reduced && channel !== "x" && channel !== "y") {
          const rest = channel === "opacity" ? Math.min(1, Math.max(0, resting)) : resting;
          values[channel].set(rest - offset[channel]);
          current[channel] = rest;
          velocity[channel] = 0;
          continue;
        }
        if (channel === "opacity") {
          current[channel] = Math.min(1, Math.max(0, resting));
          started.push(
            Animated.decay(values.opacity, {
              velocity: v0,
              deceleration: 0.998,
              clamp: [-offset.opacity, 1 - offset.opacity],
              bounce: 0,
            }).start(),
          );
        } else {
          current[channel] = resting;
          // Bounded decay reaches its computed rest point in closed form. The
          // explicit clamp (0.01% short of the theoretical travel) lets the
          // host settle it on every platform without depending on frame polling.
          const from = current[channel] - travel - offset[channel];
          const target = from + travel * (1 - 1e-4);
          started.push(
            Animated.decay(values[channel], {
              velocity: v0,
              deceleration: 0.998,
              clamp: [Math.min(from, target), Math.max(from, target)],
              bounce: 0,
            }).start(),
          );
        }
      }
      if (started.length > 0) {
        keepFrames(longest + 450);
      }
      return Promise.all(started).then(() => {
        if (!destroyed && generation === gen) {
          for (const channel of CHANNELS) {
            velocity[channel] = 0;
          }
        }
      });
    },
    set(target) {
      if (destroyed) {
        return;
      }
      generation += 1;
      for (const [channel, value] of entries(target)) {
        values[channel].flattenOffset();
        values[channel].set(value);
        current[channel] = value;
        velocity[channel] = 0;
        offset[channel] = 0;
      }
    },
    shift(offsets) {
      if (destroyed) {
        return;
      }
      for (const [channel, amount] of entries(offsets)) {
        offset[channel] += amount;
        current[channel] += amount;
        values[channel].setOffset(offset[channel]);
      }
    },
    get() {
      return snapshot(current);
    },
    getVelocity() {
      return snapshot(velocity);
    },
    stop() {
      if (destroyed) {
        return;
      }
      generation += 1;
      for (const channel of CHANNELS) {
        velocity[channel] = 0;
        void values[channel].stop();
      }
    },
    destroy() {
      if (destroyed) {
        return;
      }
      destroyed = true;
      generation += 1;
      for (const channel of CHANNELS) {
        velocity[channel] = 0;
        void values[channel].stop();
      }
    },
  };
  return handle;
}
