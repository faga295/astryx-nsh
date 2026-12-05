import { signal, type JSX } from "nsh";
import {
  ComplexSelector as NativeComplexSelector,
  type ComplexSelectorHandle,
  type ComplexSelectorProps as NativeComplexSelectorProps,
  type ComplexSelectorVariant,
  type FieldSize,
  type InputStatus,
} from "astryx-nsh/native";

export type ComplexSelectorSize = FieldSize;
export type ComplexSelectorStatus = InputStatus;
export type { ComplexSelectorHandle, ComplexSelectorVariant };

export interface ComplexSelectorRenderState {
  isOpen: boolean;
  isBusy: boolean;
  triggerId: string;
  contentId: string;
}

export interface ComplexSelectorRenderTriggerProps {
  id: string;
  role: "combobox";
  "aria-haspopup": "dialog";
  "aria-expanded": boolean;
  "aria-controls": string;
  "aria-label": string;
  "aria-disabled"?: "true";
  onClick: () => void;
}

let nextComplexSelectorId = 0;

export type ComplexSelectorProps<Value> = Omit<
  NativeComplexSelectorProps,
  "content" | "customTrigger" | "isOpenControlled"
> & {
  value: Value;
  onChange?: (value: Value) => void;
  changeAction?: (value: Value) => void | Promise<void>;
  children: (
    value: Value,
    onChange: (value: Value) => void,
    close: () => void,
    state: ComplexSelectorRenderState,
  ) => JSX.Element;
  renderTrigger?: (props: ComplexSelectorRenderTriggerProps) => JSX.Element;
};

export function ComplexSelector<Value>(props: ComplexSelectorProps<Value>): JSX.Element {
  const instanceId = ++nextComplexSelectorId;
  const triggerId = `astryx-complex-selector-${instanceId}-trigger`;
  const contentId = `astryx-complex-selector-${instanceId}-content`;
  const open = signal(false);
  const pendingCount = signal(0);
  const optimistic = signal<{ active: boolean; value: Value }>({
    active: false,
    value: props.value,
  });

  const currentValue = () => (optimistic().active ? optimistic().value : props.value);
  const isBusy = () => Boolean(props.isLoading) || pendingCount() > 0;

  const setOpen = (next: boolean) => {
    if (next && props.isDisabled) return;
    open.set(next);
    props.onOpenChange?.(next);
  };

  const commitValue = (next: Value) => {
    if (props.isDisabled) return;
    props.onChange?.(next);
    if (props.changeAction) {
      pendingCount.update((n) => n + 1);
      optimistic.set({ active: true, value: next });
      Promise.resolve(props.changeAction(next)).finally(() => {
        pendingCount.update((n) => {
          const left = Math.max(0, n - 1);
          if (left === 0) optimistic.set({ active: false, value: next });
          return left;
        });
      });
    }
  };

  const close = () => setOpen(false);
  const { value: _v, onChange: _oc, changeAction: _ca, children, renderTrigger, ...nativeProps } = props;

  const customTrigger = renderTrigger
    ? renderTrigger({
        id: triggerId,
        role: "combobox",
        "aria-haspopup": "dialog",
        "aria-expanded": open(),
        "aria-controls": contentId,
        "aria-label": props.label,
        "aria-disabled": props.isDisabled ? "true" : undefined,
        onClick: () => setOpen(!open()),
      })
    : undefined;

  return (
    <NativeComplexSelector
      {...nativeProps}
      isLoading={isBusy()}
      isOpenControlled={open()}
      onOpenChange={(next) => setOpen(next)}
      customTrigger={customTrigger}
      content={children(currentValue(), commitValue, close, {
        isOpen: open(),
        isBusy: isBusy(),
        triggerId,
        contentId,
      })}
    />
  );
}
