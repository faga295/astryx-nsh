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
  // Unwrap mutable `{ current }` anchor refs on open transitions so late-populated
  // sibling refs resolve their mounted ViewRef without requiring a wrapper re-render.
  const resolvedAnchor = computed((): PopoverProps["anchorRef"] => {
    void props.isOpen;
    void props.open;
    const raw = props.anchorRef;
    if (raw != null && typeof raw === "object" && "current" in raw) {
      return raw.current ?? undefined;
    }
    return raw;
  });

  if ("content" in props) {
    return "children" in props ? (
      <NativePopover {...props} anchorRef={resolvedAnchor()} content={content()}>
        {children()}
      </NativePopover>
    ) : (
      <NativePopover {...props} anchorRef={resolvedAnchor()} content={content()} />
    );
  }
  return "children" in props ? (
    <NativePopover {...props} anchorRef={resolvedAnchor()}>
      {children()}
    </NativePopover>
  ) : (
    <NativePopover {...props} anchorRef={resolvedAnchor()} />
  );
}
