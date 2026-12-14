import { computed, untracked, type JSX } from "nsh";
import {
  MediaTheme,
  Popover as NativePopover,
  type PopoverPresentation,
  type PopoverProps,
  type PopoverRole,
  type PopoverTriggerRenderProps,
} from "astryx-nsh/native";

export type {
  PopoverPresentation,
  PopoverProps,
  PopoverRole,
  PopoverTriggerRenderProps,
};

function resetMediaScope(value: JSX.Element): JSX.Element {
  if (value == null) {
    return value;
  }
  if (typeof value === "function") {
    const renderFn = value as () => JSX.Element;
    return () => {
      const rendered = renderFn();
      return untracked(() => resetMediaScope(rendered));
    };
  }
  if (typeof value !== "object") {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map(resetMediaScope);
  }
  return <MediaTheme mode="off">{value}</MediaTheme>;
}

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
