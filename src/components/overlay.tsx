import type { JSX } from "nsh";
import {
  MediaTheme,
  Overlay as NativeOverlay,
  type OverlayPosition,
  type OverlayProps,
  type OverlayShowOn,
} from "astryx-nsh/native";

export type { OverlayPosition, OverlayProps, OverlayShowOn };

function wrapOverlayContent(
  value: JSX.Element,
  mode: "dark" | "light",
): JSX.Element {
  if (value == null || typeof value !== "object") {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => wrapOverlayContent(item, mode));
  }
  return <MediaTheme mode={mode}>{value}</MediaTheme>;
}

/** Positions caption or action content over media with an optional scrim. */
export function Overlay(props: OverlayProps): JSX.Element {
  const content = (): JSX.Element => {
    const scrim = props.scrim ?? "dark";
    if (scrim === false) {
      return props.content;
    }
    return wrapOverlayContent(
      props.content,
      scrim === "light" ? "light" : "dark",
    );
  };

  return "children" in props ? (
    <NativeOverlay {...props} content={content()}>
      {props.children}
    </NativeOverlay>
  ) : (
    <NativeOverlay {...props} content={content()} />
  );
}
