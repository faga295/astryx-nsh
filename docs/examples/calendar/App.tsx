import { mount, signal, View } from "nsh";
import { Calendar, Text, VStack, type CalendarValue } from "astryx-nsh";

function App() {
  const date = signal<CalendarValue>("2026-03-15");
  return (
    <View class="p-6">
      <VStack gap={3}>
        <Calendar
          value={date()}
          hasWeekNumbers
          onChange={(next) => date.set(next)}
        />
        <Text size="sm" color="secondary">
          {(() => {
            const current = date();
            return typeof current === "string"
              ? `Selected: ${current}`
              : `Selected: ${current.start} – ${current.end}`;
          })()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
