import { computed, effect, signal, untracked, type JSX, type ViewRef } from "nsh";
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

  // Resolve mutable `{ current }` anchor refs post-commit (mirroring search-menu.tsx)
  // so Popovers declared before their sibling anchor or co-mounted conditionally still open.
  const anchorProp = computed(() => props.anchorRef);
  const resolvedAnchor = signal<ViewRef | undefined>(undefined);
  effect(() => {
    const raw = anchorProp();
    const isOpen = props.isOpen ?? props.open ?? false;
    const isBox = raw != null && typeof raw === "object" && "current" in raw;
    const readCurrent = (): ViewRef | undefined =>
      isBox ? (raw.current ?? undefined) : (raw ?? undefined);
    const immediate = readCurrent();
    if (untracked(resolvedAnchor) !== immediate) {
      resolvedAnchor.set(immediate);
    }
    if (!isBox) return;
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const sync = () => {
      if (!active) return;
      const next = readCurrent();
      if (untracked(resolvedAnchor) !== next) {
        resolvedAnchor.set(next);
      }
      if (next == null && isOpen) {
        timer = setTimeout(() => {
          if (!active) return;
          const retry = readCurrent();
          if (untracked(resolvedAnchor) !== retry) {
            resolvedAnchor.set(retry);
          }
        }, 0);
      }
    };
    if (immediate == null) {
      queueMicrotask(sync);
    }
    return () => {
      active = false;
      if (timer !== undefined) clearTimeout(timer);
    };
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
