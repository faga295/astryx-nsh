import { mount, View } from "nsh";
import { ScrollableArea, Text, VStack } from "astryx-nsh";

const ITEMS = [
  "Q3 launch brief",
  "Pricing rework",
  "Onboarding flow",
  "Support macros",
  "Brand refresh",
  "Checkout audit",
  "Partner deck",
  "Research synthesis",
];

function App() {
  return (
    <View class="p-6">
      <ScrollableArea
        axis="block"
        label="Scrollable example"
        height={180}
        padding={3}
      >
        <VStack gap={2}>
          {ITEMS.map((item) => (
            <Text>{item}</Text>
          ))}
        </VStack>
      </ScrollableArea>
    </View>
  );
}

mount(App);
