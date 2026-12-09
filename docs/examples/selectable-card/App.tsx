import { mount, signal, View } from "nsh";
import { Heading, SelectableCard, Text, VStack } from "astryx-nsh";

function App() {
  const isSelected = signal(true);
  return (
    <View class="p-6">
      <SelectableCard
        label="Pro plan"
        isSelected={isSelected()}
        padding={4}
        onChange={(next) => isSelected.set(next)}
      >
        <VStack gap={1}>
          <Heading level={3}>Pro plan</Heading>
          <Text type="body">
            $29/month, unlimited projects and priority support.
          </Text>
        </VStack>
      </SelectableCard>
    </View>
  );
}

mount(App);
