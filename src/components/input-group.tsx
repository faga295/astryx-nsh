import { context, type JSX } from "nsh";
import {
  InputGroup as NativeInputGroup,
  InputGroupText,
  type FieldSize,
  type InputGroupProps as NativeInputGroupProps,
  type InputGroupTextProps,
} from "astryx-nsh/native";

export { InputGroupText };
export type { InputGroupTextProps };

export type InputGroupSize = FieldSize;

export type InputGroupProps = NativeInputGroupProps;

export interface InputGroupContextValue {
  isInGroup: true;
  labelID: string;
  describedByIDs?: string;
}

const inputGroupContext = context<InputGroupContextValue | null>(null);
let nextInputGroupId = 0;

/** Read the nearest InputGroup context, or null when outside a group. */
export function useInputGroup(): InputGroupContextValue | null {
  return inputGroupContext();
}

export function InputGroup(props: InputGroupProps): JSX.Element {
  const seq = ++nextInputGroupId;
  const fallbackLabelID = `astryx-input-group-label-${seq}`;
  const fallbackDescriptionID = `astryx-input-group-desc-${seq}`;
  const fallbackStatusID = `astryx-input-group-status-${seq}`;
  const resolveLabelID = () => props.labelID ?? fallbackLabelID;
  const resolveDescriptionID = () => props.descriptionID ?? fallbackDescriptionID;
  const resolveStatusID = () => props.statusID ?? fallbackStatusID;

  const value: InputGroupContextValue = {
    isInGroup: true,
    get labelID() {
      return resolveLabelID();
    },
    get describedByIDs() {
      const ids: string[] = [];
      if (props.description) ids.push(resolveDescriptionID());
      if (props.status?.message) ids.push(resolveStatusID());
      return ids.length > 0 ? ids.join(" ") : undefined;
    },
  };

  return (
    <inputGroupContext.Provider value={value}>
      <NativeInputGroup
        {...props}
        labelID={resolveLabelID()}
        descriptionID={props.description ? resolveDescriptionID() : undefined}
        statusID={props.status?.message ? resolveStatusID() : undefined}
      />
    </inputGroupContext.Provider>
  );
}
