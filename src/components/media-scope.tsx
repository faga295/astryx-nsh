import { untracked, type JSX } from "nsh";
import { MediaTheme, type MediaThemeMode } from "astryx-nsh/native";

/**
 * Wraps JS-projected element content in a `MediaTheme` host so the rendered
 * subtree establishes its own `MediaThemeScope` across `nsh-core` render
 * holders, while preserving primitive strings and reactive render functions.
 */
export function wrapMediaScope(
  value: JSX.Element,
  mode: () => MediaThemeMode,
): JSX.Element {
  if (value == null) {
    return value;
  }
  if (typeof value === "function") {
    const renderFn = value as () => JSX.Element;
    return () => {
      const rendered = renderFn();
      return untracked(() => wrapMediaScope(rendered, mode));
    };
  }
  if (typeof value !== "object") {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => wrapMediaScope(item, mode));
  }
  return (
    <MediaTheme mode={mode()} resetSelectableGroup>
      {value}
    </MediaTheme>
  );
}

const OFF_MODE = (): MediaThemeMode => "off";

/** Resets any ancestor `MediaThemeScope` for floating portal JS content. */
export function resetMediaScope(value: JSX.Element): JSX.Element {
  return wrapMediaScope(value, OFF_MODE);
}
