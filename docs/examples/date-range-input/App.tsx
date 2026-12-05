import { mount, signal, View } from "nsh";
import { DateRangeInput, Text, VStack, type DateRange } from "astryx-nsh";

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

function App() {
  const range = signal<DateRange | null>({
    start: "2026-07-01",
    end: "2026-07-07",
  });
  return (
    <View class="p-6">
      <VStack gap={3}>
        <DateRangeInput
          label="Reporting period"
          value={range() ?? undefined}
          presets={PRESETS}
          onChange={(next) => range.set(next ?? null)}
        />
        <Text size="sm" color="secondary">
          {(() => {
            const current = range();
            return current
              ? `Range: ${current.start} to ${current.end}`
              : "Range: none";
          })()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
