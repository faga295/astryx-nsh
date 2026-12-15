/**
 * A settable NSH animated value that can be bound into a View style or a
 * gesture prop (`pan`, `pinch`, `rotation`).
 */
export interface AnimatedValue {
  /** Jumps to `value`, stopping any animation on it. */
  set(value: number): void;
  /** Stops the running animation where it is; resolves with `{ value }`. */
  stop(): Promise<{ value: number }>;
  /** Reads the value now. */
  getValue(): Promise<number>;
  /** Adds an offset to bindings without changing the value animations move. */
  setOffset(value: number): void;
  /** Folds the offset into the value and clears it. */
  flattenOffset(): void;
  /** Moves the value into the offset, leaving the value at zero. */
  extractOffset(): void;
  /** Animates to `to` over the given timing options. */
  timing(to: number, options?: unknown): Promise<{ finished: boolean }>;
  /** Springs to `to`. */
  spring(to: number, options?: unknown): Promise<{ finished: boolean }>;
  /** Coasts from a velocity, stopping at a bound or slowing to rest. */
  decay(options?: unknown): Promise<{ finished: boolean }>;
  /** Plays keyframes. */
  keyframes(keyframes: ReadonlyArray<unknown>, options?: unknown): Promise<{ finished: boolean }>;
}
