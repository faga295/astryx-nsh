import { computed, untracked, type JSX } from "nsh";
import {
  LabelFieldHost,
  SelectableCard as NativeSelectableCard,
  type SelectableCardProps,
} from "astryx-nsh/native";

export type { SelectableCardProps };

function wrapLabelField(value: JSX.Element): JSX.Element {
  if (value == null) {
    return value;
  }
  if (typeof value === "function") {
    const renderFn = value as () => JSX.Element;
    return () => {
      const rendered = renderFn();
      return untracked(() => wrapLabelField(rendered));
    };
  }
  if (typeof value !== "object") {
    return value;
  }
  if (Array.isArray(value)) {
    return value.map((item) => wrapLabelField(item));
  }
  return <LabelFieldHost>{value}</LabelFieldHost>;
}

/** An Astryx Neutral selectable card that propagates label-field context across JS slots. */
export function SelectableCard(props: SelectableCardProps): JSX.Element {
  const labelField = computed((): JSX.Element => {
    const value = props.labelField;
    return value == null ? value : untracked(() => wrapLabelField(value));
  });

  if ("labelField" in props) {
    return <NativeSelectableCard {...props} labelField={labelField()} />;
  }
  return <NativeSelectableCard {...props} />;
}
