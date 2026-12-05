import { signal, type JSX } from "nsh";
import {
  Lightbox,
  type LightboxMedia,
  type LightboxMediaType,
  type LightboxProps,
} from "astryx-nsh/native";

export { Lightbox };
export type { LightboxMedia, LightboxMediaType, LightboxProps };

export type UseLightboxOptions = Omit<
  LightboxProps,
  "isOpen" | "onOpenChange" | "media" | "index" | "defaultIndex" | "onIndexChange"
> & {
  media: LightboxMedia | LightboxMedia[];
};

export interface LightboxTriggerProps {
  role: "button";
  tabIndex: 0;
  "aria-haspopup": "dialog";
  onClick: () => void;
  onKeyDown: (event: { key?: string; preventDefault?: () => void }) => void;
}

export interface UseLightboxReturn {
  open: (index?: number) => void;
  close: () => void;
  readonly isOpen: boolean;
  readonly index: number;
  readonly element: JSX.Element;
  triggerProps: LightboxTriggerProps;
  getTriggerProps: (index: number) => LightboxTriggerProps;
}

export function useLightbox(options: UseLightboxOptions): UseLightboxReturn {
  const { media, ...rest } = options;
  const isOpen = signal(false);
  const index = signal(0);

  const open = (i = 0) => {
    index.set(i);
    isOpen.set(true);
  };
  const close = () => {
    isOpen.set(false);
  };

  const makeTrigger = (target: number): LightboxTriggerProps => ({
    role: "button",
    tabIndex: 0,
    "aria-haspopup": "dialog",
    onClick: () => open(target),
    onKeyDown: (event) => {
      if (event.key === "Enter" || event.key === " ") {
        event.preventDefault?.();
        open(target);
      }
    },
  });

  const element = (
    <Lightbox
      {...rest}
      media={media}
      isOpen={isOpen()}
      index={index()}
      onOpenChange={(next) => {
        if (!next) isOpen.set(false);
      }}
      onIndexChange={(next) => index.set(next)}
    />
  );

  return {
    open,
    close,
    get isOpen() {
      return isOpen();
    },
    get index() {
      return index();
    },
    element,
    triggerProps: makeTrigger(0),
    getTriggerProps: makeTrigger,
  };
}
