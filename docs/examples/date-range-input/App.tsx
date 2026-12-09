import { mount, signal, View } from "nsh";
import { DateRangeInput, Stack, type DateRange } from "astryx-nsh";

const presets = [
  {
    label: "Last 7 days",
    getRange: () => ({ start: "2026-07-01", end: "2026-07-07" }),
  },
  {
    label: "Last 30 days",
    getRange: () => ({ start: "2026-06-08", end: "2026-07-07" }),
  },
];

function App() {
  const range = signal<DateRange | null>(null);

  return (
    <View class="p-6">
      <Stack width="100%" maxWidth={400}>
        <DateRangeInput
          label="Date range"
          value={range()}
          onChange={(next) => range.set(next)}
          presets={presets}
        />
      </Stack>
    </View>
  );
}

mount(App);
