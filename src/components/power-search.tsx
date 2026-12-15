import { computed, effect } from "nsh";
import {
  PowerSearch as NativePowerSearch,
  PowerSearchFilterEditor,
  PowerSearchToken,
  type PowerSearchOperator,
  type PowerSearchProps,
} from "astryx-nsh/native";

declare const process: { env?: { NODE_ENV?: string } } | undefined;
const warned = new Set<string>();
function warnOnce(key: string, message: string) {
  if ((typeof process !== "undefined" && process.env?.NODE_ENV === "production") || warned.has(key)) return;
  warned.add(key);
  console.warn("PowerSearch: " + message);
}

export function PowerSearch(props: PowerSearchProps) {
  effect(() => {
    if (props.presentation !== "bottom-sheet") return;
    if (props.menuWidth != null) {
      warnOnce(
        "sheet-menu-width",
        "`menuWidth` has no surface in the bottom-sheet presentation: the sheet flow has no typeahead popover to size. Pass `presentation=\"popover\"` to keep the popover on every device, or leave it out.",
      );
    }
    if (props.tokenOverflowBehavior != null) {
      warnOnce(
        "sheet-token-overflow",
        "`tokenOverflowBehavior` has no surface in the bottom-sheet presentation: the trigger wraps its display-only tokens. Pass `presentation=\"popover\"` to keep the tokenizer field on every device, or leave it out.",
      );
    }
  });
  // Keep mounted slot controls and their keyboard focus across unrelated field updates.
  const start = computed(() => props.startIcon);
  const end = computed(() => props.endContent);
  return <NativePowerSearch {...props} startIcon={start()} endContent={end()} />;
}

export { PowerSearchFilterEditor, PowerSearchToken };
export { createPowerSearchConfig, usePowerSearchConfig } from "./power_search/config";
export type { FieldDefinition, InferData } from "./power_search/config";
export type {
  PowerSearchChangeType, PowerSearchComponentOverride, PowerSearchConfig,
  PowerSearchCustomEditorProps, PowerSearchEditorMode, PowerSearchEditorProps, PowerSearchField,
  PowerSearchFilter, PowerSearchFilterEditorProps, PowerSearchFilterValue, PowerSearchHandle,
  PowerSearchOperator, PowerSearchOperatorValue, PowerSearchPartialFilter, PowerSearchPresentation,
  PowerSearchProps, PowerSearchTokenOverrideProps, PowerSearchTokenProps,
  FieldSize as PowerSearchSize,
} from "astryx-nsh/native";

export function resolveOperatorLabel(
  operator: PowerSearchOperator, translate: (key: string) => string,
): string {
  return operator.label ?? (operator.i18nKey ? translate(operator.i18nKey) : operator.key);
}
