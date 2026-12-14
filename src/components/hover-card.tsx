import { computed, untracked, type JSX } from "nsh";
import {
  HoverCard as NativeHoverCard,
  type HoverCardProps,
} from "astryx-nsh/native";
import { resetMediaScope } from "./media-scope";

export type { HoverCardProps };

/** Preview card shown on hover or focus over a trigger element. */
export function HoverCard(props: HoverCardProps): JSX.Element {
  const content = computed((): JSX.Element => {
    const value = props.content;
    return untracked(() => resetMediaScope(value));
  });

  return "children" in props ? (
    <NativeHoverCard {...props} content={content()}>
      {props.children}
    </NativeHoverCard>
  ) : (
    <NativeHoverCard {...props} content={content()} />
  );
}
