import { mount, signal, View } from "nsh";
import { DateTimeInput, Text, VStack } from "astryx-nsh";

function App() {
  const dateTime = signal<string | undefined>("2026-08-10T09:00");
  return (
    <View class="p-6">
      <VStack gap={3}>
        <DateTimeInput
          label="Release window"
          value={dateTime()}
          hourFormat="24h"
          timeOptionInterval={30}
          hasClear
          onChange={(next) => dateTime.set(next ?? undefined)}
        />
        <Text size="sm" color="secondary">
          {`ISO datetime: ${dateTime() ?? "none"}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
