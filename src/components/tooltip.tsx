import { signal, type JSX, type ViewRef } from "nsh";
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
  ref: (node: ViewRef | null | undefined) => void;
  "aria-describedby"?: string;
  "aria-expanded"?: boolean;
  onClick?: () => void;
  onMouseEnter?: () => void;
  onMouseLeave?: () => void;
  onFocus?: () => void;
  onBlur?: () => void;
  onKeyDown?: (event: { key?: string; preventDefault?: () => void }) => void;
}

export interface UseTooltipReturn {
  ref: (node: ViewRef | null | undefined) => void;
  positionRef: (node: ViewRef | null | undefined) => void;
  interactionRef: (node: ViewRef | null | undefined) => void;
  triggerProps: TooltipTriggerProps;
  describedBy: string;
  readonly isOpen: boolean;
  show: () => void;
  hide: () => void;
  renderTooltip: (content: JSX.Element) => JSX.Element;
}

let nextTooltipDescId = 1;
const HOVER_BRIDGE_DELAY = 100;

export { NativeTooltip as Tooltip };

/** Imperative tooltip hook matching upstream `useTooltip` with toggle support. */
export function useTooltip(options: UseTooltipOptions = {}): UseTooltipReturn {
  const descId = `astryx-tooltip-desc-${nextTooltipDescId++}`;
  const ownOpen = signal(options.isDefaultOpen ?? false);
  const anchorNode = signal<ViewRef | null>(null);
  const ref = (node: ViewRef | null | undefined) => {
    anchorNode.set(node ?? null);
  };

  const isEnabled = () => options.isEnabled ?? true;
  const isControlled = () => options.isOpen !== undefined;
  const openState = () => (isEnabled() ? (options.isOpen ?? ownOpen()) : false);

  let showTimer: ReturnType<typeof setTimeout> | undefined;
  let hideTimer: ReturnType<typeof setTimeout> | undefined;
  const clearTimers = () => {
    if (showTimer !== undefined) {
      clearTimeout(showTimer);
      showTimer = undefined;
    }
    if (hideTimer !== undefined) {
      clearTimeout(hideTimer);
      hideTimer = undefined;
    }
  };

  const setOpen = (next: boolean) => {
    if (!isEnabled() && next) return;
    if (openState() === next) return;
    if (!isControlled()) {
      ownOpen.set(next);
    }
    if (next) {
      options.onShow?.();
    } else {
      options.onHide?.();
    }
  };

  const show = () => {
    clearTimers();
    setOpen(true);
  };
  const hide = () => {
    clearTimers();
    setOpen(false);
  };
  const toggle = () => {
    clearTimers();
    setOpen(!openState());
  };

  const onMouseEnter = () => {
    clearTimers();
    if (!isEnabled() || isControlled()) return;
    const delay = options.delay ?? 200;
    if (delay <= 0 || !Number.isFinite(delay)) {
      setOpen(true);
    } else {
      showTimer = setTimeout(() => {
        showTimer = undefined;
        if (isEnabled() && !isControlled()) {
          setOpen(true);
        }
      }, delay);
    }
  };

  const onMouseLeave = () => {
    clearTimers();
    if (!isEnabled() || isControlled()) return;
    const configured = options.hideDelay ?? 0;
    const hideDelay = configured > 0 ? configured : HOVER_BRIDGE_DELAY;
    hideTimer = setTimeout(() => {
      hideTimer = undefined;
      if (!isControlled()) {
        setOpen(false);
      }
    }, hideDelay);
  };

  const onFocus = () => {
    clearTimers();
    if (!isEnabled() || (options.focusTrigger ?? "auto") === "never") return;
    if (isControlled()) {
      if (options.isOpen === false) {
        options.onShow?.();
      }
      return;
    }
    setOpen(true);
  };

  const onBlur = () => {
    clearTimers();
    if ((options.focusTrigger ?? "auto") === "never" || isControlled()) return;
    const configured = options.hideDelay ?? 0;
    if (configured <= 0 || !Number.isFinite(configured)) {
      setOpen(false);
    } else {
      hideTimer = setTimeout(() => {
        hideTimer = undefined;
        if (!isControlled()) {
          setOpen(false);
        }
      }, configured);
    }
  };

  const onKeyDown = (event: { key?: string; preventDefault?: () => void }) => {
    if (event.key === "Escape" && openState()) {
      event.preventDefault?.();
      hide();
    }
  };

  const isToggle = (options.clickTrigger ?? "none") === "toggle";

  const triggerProps: TooltipTriggerProps = isToggle
    ? {
        ref,
        "aria-describedby": descId,
        get "aria-expanded"() {
          return isEnabled() ? openState() : undefined;
        },
        onClick: () => {
          if (isEnabled()) toggle();
        },
        onMouseEnter,
        onMouseLeave,
        onFocus,
        onBlur,
        onKeyDown,
      }
    : {
        ref,
        "aria-describedby": descId,
        onMouseEnter,
        onMouseLeave,
        onFocus,
        onBlur,
        onKeyDown,
      };

  const renderTooltip = (content: JSX.Element): JSX.Element => (
    <NativeTooltip
      anchorRef={anchorNode() ?? undefined}
      isEnabled={isEnabled()}
      isOpen={openState()}
      placement={options.placement}
      alignment={options.alignment}
      maxWidth={options.maxWidth}
      delay={options.delay}
      hideDelay={options.hideDelay}
      focusTrigger={options.focusTrigger}
      touchTrigger={options.touchTrigger}
      hasHoverIndication={options.hasHoverIndication}
      content={content}
      onOpenChange={(next) => setOpen(next)}
    />
  );

  return {
    ref,
    positionRef: ref,
    interactionRef: ref,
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
