import {
  DateRangeInput as NativeDateRangeInput,
  type DateRange,
  type DateRangeInputProps as NativeDateRangeInputProps,
  type DateRangePreset as NativeDateRangePreset,
} from "astryx-nsh/native";

export interface DateRangePreset {
  label: string;
  getRange?: () => DateRange;
  range?: DateRange;
  start?: string;
  end?: string;
}

export interface DateRangeInputProps
  extends Omit<NativeDateRangeInputProps, "presets"> {
  presets?: readonly DateRangePreset[];
}

function resolvePresets(
  presets: readonly DateRangePreset[] | undefined,
): NativeDateRangePreset[] | undefined {
  if (!presets) return undefined;
  return presets.map((preset) => {
    if (typeof preset.getRange === "function") {
      const range = preset.getRange();
      return { label: preset.label, range, start: range.start, end: range.end };
    }
    if (preset.range) {
      return {
        label: preset.label,
        range: preset.range,
        start: preset.range.start,
        end: preset.range.end,
      };
    }
    return {
      label: preset.label,
      start: preset.start ?? "",
      end: preset.end ?? "",
    };
  });
}

export function DateRangeInput(props: DateRangeInputProps) {
  return (
    <NativeDateRangeInput
      {...(props as NativeDateRangeInputProps)}
      presets={resolvePresets(props.presets)}
    />
  );
}
