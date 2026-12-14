import { computed, untracked, type JSX } from "nsh";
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
  mode: () => "dark" | "light",
): JSX.Element {
  if (value == null) {
    return value;
  }
  if (typeof value === "function") {
    const renderFn = value as () => JSX.Element;
    return () => {
      const rendered = renderFn();
      return untracked(() => wrapOverlayContent(rendered, mode));
    };
  }
  if (typeof value !== "object") {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => wrapOverlayContent(item, mode));
  }
  return <MediaTheme mode={mode()}>{value}</MediaTheme>;
}

/** Positions caption or action content over media with an optional scrim. */
export function Overlay(props: OverlayProps): JSX.Element {
  const hasScrim = computed(() => (props.scrim ?? "dark") !== false);
  const mediaMode = (): "dark" | "light" =>
    props.scrim === "light" ? "light" : "dark";
  const content = computed((): JSX.Element => {
    const value = props.content;
    if (!hasScrim()) {
      return value;
    }
    return untracked(() => wrapOverlayContent(value, mediaMode));
  });

  return "children" in props ? (
    <NativeOverlay {...props} content={content()}>
      {props.children}
    </NativeOverlay>
  ) : (
    <NativeOverlay {...props} content={content()} />
  );
}
