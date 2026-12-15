import { computed, untracked, type JSX } from "nsh";
import {
  Overlay as NativeOverlay,
  type MediaThemeMode,
  type OverlayPosition,
  type OverlayProps,
  type OverlayShowOn,
} from "astryx-nsh/native";
import { wrapMediaScope } from "./media-scope";

export type { OverlayPosition, OverlayProps, OverlayShowOn };

/** Positions caption or action content over media with an optional scrim. */
export function Overlay(props: OverlayProps): JSX.Element {
  const mediaMode = (): MediaThemeMode => {
    const scrim = props.scrim ?? "dark";
    return scrim === "light" ? "light" : "dark";
  };
  const content = computed((): JSX.Element => {
    const value = props.content;
    const scrim = props.scrim ?? "dark";
    if (scrim === false) {
      return value;
    }
    return untracked(() => wrapMediaScope(value, mediaMode));
  });

  return "children" in props ? (
    <NativeOverlay {...props} content={content()}>
      {props.children}
    </NativeOverlay>
  ) : (
    <NativeOverlay {...props} content={content()} />
  );
}
