import { batch, signal, type JSX } from "nsh";
import {
  Dialog as NativeDialog,
  DialogHeader as NativeDialogHeader,
  type DialogProps as NativeDialogProps,
  type DialogHeaderProps as NativeDialogHeaderProps,
} from "astryx-nsh/native";

export * from "astryx-nsh/native";

export interface DialogProps extends Omit<NativeDialogProps, "onOpenChange"> {
  /** Called with false when the dialog requests to close. */
  onOpenChange: (isOpen: boolean) => void;
}

/** A dialog whose opening and closing are controlled by the caller. */
export function Dialog(props: DialogProps): JSX.Element {
  return <NativeDialog {...props} />;
}

export interface DialogHeaderProps
  extends Omit<NativeDialogHeaderProps, "showCloseButton" | "onCloseRequested"> {
  /** Adds a close button that calls this handler with false. */
  onOpenChange?: (isOpen: boolean) => void;
}

/** A heading with optional subtitle and actions. */
export function DialogHeader(props: DialogHeaderProps): JSX.Element {
  return (
    <NativeDialogHeader
      {...props}
      showCloseButton={typeof props.onOpenChange === "function"}
      onCloseRequested={(isOpen) => props.onOpenChange?.(isOpen)}
    />
  );
}

export type DialogOptions = Omit<DialogProps, "isOpen" | "onOpenChange" | "children">;

export interface ImperativeDialogReturn {
  show(content: JSX.Element, options?: DialogOptions): void;
  hide(): void;
  readonly isOpen: boolean;
  readonly element: JSX.Element;
}

/** Owns a dialog's visibility and lets each show call supply its content and options. */
export function useImperativeDialog(defaultOptions?: DialogOptions): ImperativeDialogReturn {
  const options = signal<DialogOptions>(defaultOptions ?? {});
  const content = signal<JSX.Element>(undefined);
  const open = signal(false);

  function show(nextContent: JSX.Element, overrides?: DialogOptions) {
    batch(() => {
      if (overrides) options.update((previous) => ({ ...previous, ...overrides }));
      content.set(nextContent);
      open.set(true);
    });
  }

  function hide() {
    open.set(false);
  }

  const controlled: DialogProps = {
    get isOpen() {
      return open();
    },
    onOpenChange: hide,
    get header() {
      return options().header;
    },
    // Let mounted lazy children follow later show calls.
    children: content,
  };
  // Keep options live through the native component's prop reads.
  const props = new Proxy(controlled, {
    get(target, key, receiver) {
      return Object.hasOwn(target, key)
        ? Reflect.get(target, key, receiver)
        : Reflect.get(options(), key);
    },
    has(target, key) {
      return Object.hasOwn(target, key) || Object.hasOwn(options(), key);
    },
  });
  const element = <Dialog {...props} />;

  return {
    show,
    hide,
    get isOpen() {
      return open();
    },
    element,
  };
}
