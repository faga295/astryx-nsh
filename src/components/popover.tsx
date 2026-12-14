import { computed, untracked, type JSX } from "nsh";
import {
  Popover as NativePopover,
  type PopoverPresentation,
  type PopoverProps,
  type PopoverRole,
  type PopoverTriggerRenderProps,
} from "astryx-nsh/native";
import { resetMediaScope } from "./media-scope";

export type {
  PopoverPresentation,
  PopoverProps,
  PopoverRole,
  PopoverTriggerRenderProps,
};

/** An Astryx Neutral panel anchored to a trigger control. */
export function Popover(props: PopoverProps): JSX.Element {
  const isLegacyPanelChildren = computed(
    () => props.content == null && props.trigger != null,
  );
  const content = computed((): JSX.Element => {
    const value = props.content;
    return value == null ? value : untracked(() => resetMediaScope(value));
  });
  const children = computed((): PopoverProps["children"] => {
    const value = props.children;
    if (!isLegacyPanelChildren() || typeof value === "function") {
      return value;
    }
    return untracked(() => resetMediaScope(value)) as PopoverProps["children"];
  });

  if ("content" in props) {
    return "children" in props ? (
      <NativePopover {...props} content={content()}>
        {children()}
      </NativePopover>
    ) : (
      <NativePopover {...props} content={content()} />
    );
  }
  return "children" in props ? (
    <NativePopover {...props}>{children()}</NativePopover>
  ) : (
    <NativePopover {...props} />
  );
}
