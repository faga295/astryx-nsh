import { signal, type JSX } from "nsh";
import {
  Tooltip as NativeTooltip,
  type TooltipProps as NativeTooltipProps,
} from "astryx-nsh/native";

export type TooltipClickTrigger = "none" | "toggle";

export type TooltipProps = NativeTooltipProps;

export interface UseTooltipOptions
  extends Omit<NativeTooltipProps, "children" | "content" | "onOpenChange"> {
  clickTrigger?: TooltipClickTrigger;
  onShow?: () => void;
  onHide?: () => void;
}

export interface TooltipTriggerProps {
  "aria-describedby"?: string;
  "aria-expanded"?: boolean;
  onClick?: () => void;
  onKeyDown?: (event: { key?: string; preventDefault?: () => void }) => void;
}

export interface UseTooltipReturn {
  triggerProps: TooltipTriggerProps;
  describedBy: string;
  readonly isOpen: boolean;
  show: () => void;
  hide: () => void;
  renderTooltip: (content: JSX.Element) => JSX.Element;
}

let nextTooltipDescId = 1;

export { NativeTooltip as Tooltip };

/** Imperative tooltip hook matching upstream `useTooltip` with toggle support. */
export function useTooltip(options: UseTooltipOptions = {}): UseTooltipReturn {
  const {
    clickTrigger = "none",
    isEnabled = true,
    isOpen: controlledOpen,
    isDefaultOpen = false,
    onShow,
    onHide,
    ...rest
  } = options;

  const descId = `astryx-tooltip-desc-${nextTooltipDescId++}`;
  const ownOpen = signal(isDefaultOpen);
  const isControlled = () => controlledOpen !== undefined;
  const openState = () => (isEnabled ? (controlledOpen ?? ownOpen()) : false);

  const setOpen = (next: boolean) => {
    if (!isEnabled && next) return;
    if (openState() === next) return;
    if (!isControlled()) {
      ownOpen.set(next);
    }
    if (next) {
      onShow?.();
    } else {
      onHide?.();
    }
  };

  const show = () => setOpen(true);
  const hide = () => setOpen(false);
  const toggle = () => setOpen(!openState());

  const isToggle = clickTrigger === "toggle" && isEnabled;

  const triggerProps: TooltipTriggerProps = isToggle
    ? {
        "aria-describedby": descId,
        get "aria-expanded"() {
          return openState();
        },
        onClick: toggle,
        onKeyDown: (event) => {
          if (event.key === "Escape" && openState()) {
            event.preventDefault?.();
            hide();
          }
        },
      }
    : {
        "aria-describedby": descId,
      };

  const renderTooltip = (content: JSX.Element): JSX.Element => (
    <NativeTooltip
      {...rest}
      isEnabled={isEnabled}
      isOpen={openState()}
      content={content}
      onOpenChange={(next) => setOpen(next)}
    />
  );

  return {
    triggerProps,
    describedBy: descId,
    get isOpen() {
      return openState();
    },
    show,
    hide,
    renderTooltip,
  };
}
