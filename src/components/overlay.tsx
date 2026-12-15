import { computed, untracked, type JSX } from "nsh";
import {
  Overlay as NativeOverlay,
  type OverlayPosition,
  type OverlayProps as NativeOverlayProps,
  type OverlayShowOn,
} from "astryx-nsh/native";

export type OverlayProps = Omit<NativeOverlayProps, "__scrimHost">;
export type { OverlayPosition, OverlayShowOn };

/** Positions caption or action content over media with an optional scrim. */
export function Overlay(props: OverlayProps): JSX.Element {
  const scrim = () => props.scrim;
  const wrapScrimHost = (value: JSX.Element): JSX.Element => {
    if (value == null) {
      return value;
    }
    if (typeof value === "function") {
      const renderFn = value as () => JSX.Element;
      return () => {
        const rendered = renderFn();
        return untracked(() => wrapScrimHost(rendered));
      };
    }
    if (typeof value !== "object") {
      return value;
    }
    if (Array.isArray(value)) {
      return value.map((item) => wrapScrimHost(item));
    }
    return <NativeOverlay __scrimHost scrim={scrim()} content={value} />;
  };
  const content = computed((): JSX.Element => {
    const value = props.content;
    return untracked(() => wrapScrimHost(value));
  });

  return "children" in props ? (
    <NativeOverlay {...props} content={content()}>
      {props.children}
    </NativeOverlay>
  ) : (
    <NativeOverlay {...props} content={content()} />
  );
}
