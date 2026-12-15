import { mount, signal, View } from "nsh";
import { DateRangeInput, Stack, type DateRange } from "astryx-nsh";

function toISO(date: Date): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `${y}-${m}-${d}`;
}

function relativeRange(daysAgo: number): DateRange {
  const end = new Date();
  const start = new Date(end.getFullYear(), end.getMonth(), end.getDate() - daysAgo);
  return { start: toISO(start), end: toISO(end) };
}

const presets = [
  {
    label: "Last 7 days",
    getRange: () => relativeRange(6),
  },
  {
    label: "Last 30 days",
    getRange: () => relativeRange(29),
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
