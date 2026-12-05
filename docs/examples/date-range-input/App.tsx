import { useState } from "react";
import { DateRangeInput, VStack, Text, type DateRange } from "astryx-nsh";

const PRESETS = [
  {
    label: "First week of July",
    getRange: () => ({ start: "2026-07-01", end: "2026-07-07" }),
  },
  {
    label: "Mid July sprint",
    getRange: () => ({ start: "2026-07-08", end: "2026-07-14" }),
  },
];

export default function App() {
  const [range, setRange] = useState<DateRange | null>({
    start: "2026-07-01",
    end: "2026-07-07",
  });
  return (
    <VStack gap={3}>
      <DateRangeInput
        label="Reporting period"
        value={range}
        presets={PRESETS}
        onChange={setRange}
      />
      <Text size="small" color="secondary">
        Range: {range ? `${range.start} to ${range.end}` : "none"}
      </Text>
    </VStack>
  );
}
