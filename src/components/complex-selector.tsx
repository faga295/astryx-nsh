import { computed, signal, untracked, type JSX } from "nsh";
import {
  ComplexSelector as NativeComplexSelector,
  type ComplexSelectorHandle,
  type ComplexSelectorProps as NativeComplexSelectorProps,
  type ComplexSelectorVariant,
  type FieldSize,
  type InputStatus,
} from "astryx-nsh/native";
import { resetMediaScope } from "./media-scope";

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
  "aria-busy"?: boolean;
  "aria-required"?: "true";
  "aria-disabled"?: "true";
  onClick: () => void;
  onKeyDown: (event: { key?: string; defaultPrevented?: boolean; preventDefault?: () => void }) => void;
}

let nextComplexSelectorId = 0;

export type ComplexSelectorProps<Value> = Omit<
  NativeComplexSelectorProps,
  "content" | "customTrigger" | "isOpenControlled" | "__contentId"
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

const TypedNativeComplexSelector = NativeComplexSelector as unknown as (
  props: NativeComplexSelectorProps & Record<string, unknown>,
) => JSX.Element;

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
  const isOpen = () => !props.isDisabled && open();

  const setOpen = (next: boolean) => {
    if (next && props.isDisabled) {
      open.set(false);
      return;
    }
    const prev = open();
    open.set(next);
    if (prev !== next) {
      props.onOpenChange?.(next);
    }
  };

  const commitValue = (next: Value) => {
    if (props.isDisabled) return;
    props.onChange?.(next);
    if (props.changeAction) {
      pendingCount.update((n) => n + 1);
      optimistic.set({ active: true, value: next });
      const settle = () => {
        pendingCount.update((n) => {
          const left = Math.max(0, n - 1);
          if (left === 0) optimistic.set({ active: false, value: next });
          return left;
        });
      };
      let result: void | Promise<void>;
      try {
        result = props.changeAction(next);
      } catch (err) {
        settle();
        throw err;
      }
      Promise.resolve(result).finally(settle);
    }
  };

  const close = () => setOpen(false);
  const handleTriggerKeyDown = (event: {
    key?: string;
    defaultPrevented?: boolean;
    preventDefault?: () => void;
  }) => {
    if (props.isDisabled || event.defaultPrevented) return;
    if (event.key === "ArrowDown" && !isOpen()) {
      event.preventDefault?.();
      setOpen(true);
    }
  };

  const content = computed((): JSX.Element => {
    const rendered = props.children(currentValue(), commitValue, close, {
      isOpen: isOpen(),
      isBusy: isBusy(),
      triggerId,
      contentId,
    });
    return rendered == null ? rendered : untracked(() => resetMediaScope(rendered));
  });

  return (
    <TypedNativeComplexSelector
      {...props}
      value={undefined}
      onChange={undefined}
      changeAction={undefined}
      children={undefined}
      renderTrigger={undefined}
      isLoading={isBusy()}
      isOpenControlled={isOpen()}
      __contentId={contentId}
      onOpenChange={(next) => setOpen(next)}
      customTrigger={
        props.renderTrigger
          ? props.renderTrigger({
              id: triggerId,
              role: "combobox",
              "aria-haspopup": "dialog",
              "aria-expanded": isOpen(),
              "aria-controls": contentId,
              "aria-label": props.label,
              "aria-busy": isBusy() || undefined,
              "aria-required": props.isRequired && !props.isOptional ? "true" : undefined,
              "aria-disabled": props.isDisabled ? "true" : undefined,
              onClick: () => setOpen(!isOpen()),
              onKeyDown: handleTriggerKeyDown,
            })
          : undefined
      }
      content={content()}
    />
  );
}
