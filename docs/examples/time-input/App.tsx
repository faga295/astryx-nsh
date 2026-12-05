import { mount, signal, View } from "nsh";
import { Text, TimeInput, VStack } from "astryx-nsh";

function App() {
  const time = signal<string | undefined>("09:30");
  return (
    <View class="p-6">
      <VStack gap={3}>
        <TimeInput
          label="Daily standup"
          value={time()}
          hourFormat="12h"
          increment={15}
          hasClear
          onChange={(next) => time.set(next ?? undefined)}
        />
        <Text size="sm" color="secondary">
          {`ISO time: ${time() ?? "none"}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
