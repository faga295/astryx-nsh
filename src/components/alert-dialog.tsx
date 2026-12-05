import { signal, type JSX } from "nsh";
import { AlertDialog, type AlertDialogProps } from "astryx-nsh/native";

export { AlertDialog };
export type { AlertDialogProps };

type AlertDialogOptions = Omit<AlertDialogProps, "isOpen" | "onOpenChange">;

export interface ImperativeAlertDialogReturn {
  /** Show the alert dialog with the provided configuration. */
  show: (options: AlertDialogOptions) => void;
  /** Hide the alert dialog. */
  hide: () => void;
  /** Whether the alert dialog is currently open. */
  readonly isOpen: boolean;
  /** Element to render in your JSX tree. */
  readonly element: JSX.Element;
}

/**
 * Imperative alert dialog helper for showing confirmations without manual state.
 * Clicking the action button invokes `options.onAction()` and does not auto-close.
 */
export function useImperativeAlertDialog(): ImperativeAlertDialogReturn {
  const isOpen = signal(false);
  const options = signal<AlertDialogOptions | null>(null);

  const show = (newOptions: AlertDialogOptions) => {
    options.set(newOptions);
    isOpen.set(true);
  };

  const hide = () => {
    isOpen.set(false);
  };

  const element = (
    <AlertDialog
      isOpen={isOpen() && options() !== null}
      title={options()?.title ?? ""}
      description={options()?.description ?? ""}
      actionLabel={options()?.actionLabel ?? ""}
      cancelLabel={options()?.cancelLabel}
      actionVariant={options()?.actionVariant}
      isActionLoading={options()?.isActionLoading}
      isInline={options()?.isInline}
      width={options()?.width}
      onAction={() => options()?.onAction?.()}
      onOpenChange={(next) => {
        if (!next) {
          isOpen.set(false);
        }
      }}
    />
  );

  return {
    show,
    hide,
    get isOpen() {
      return isOpen();
    },
    element,
  };
}
