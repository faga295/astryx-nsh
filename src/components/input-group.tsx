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
  const labelID = props.labelID ?? `astryx-input-group-label-${seq}`;
  const descriptionID = `astryx-input-group-desc-${seq}`;
  const statusID = `astryx-input-group-status-${seq}`;

  const value: InputGroupContextValue = {
    isInGroup: true,
    labelID,
    get describedByIDs() {
      const ids: string[] = [];
      if (props.description) ids.push(descriptionID);
      if (props.status?.message) ids.push(statusID);
      return ids.length > 0 ? ids.join(" ") : undefined;
    },
  };

  return (
    <inputGroupContext.Provider value={value}>
      <NativeInputGroup
        {...props}
        labelID={labelID}
        descriptionID={props.description ? descriptionID : undefined}
        statusID={props.status?.message ? statusID : undefined}
      />
    </inputGroupContext.Provider>
  );
}
