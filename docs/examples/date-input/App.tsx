import { mount, signal, View } from "nsh";
import { DateInput, Text, VStack } from "astryx-nsh";

function App() {
  const date = signal<string | undefined>("2026-04-12");
  return (
    <View class="p-6">
      <VStack gap={3}>
        <DateInput
          label="Launch date"
          value={date()}
          min="2026-01-01"
          max="2026-12-31"
          hasClear
          onChange={(next) => date.set(next ?? undefined)}
        />
        <Text size="sm" color="secondary">
          {`ISO value: ${date() ?? "none"}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
