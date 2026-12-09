import { mount, signal, View } from "nsh";
import {
  BottomSheet,
  Button,
  Heading,
  Section,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const open = signal(false);

  return (
    <View class="p-6">
      <Button label="Open sheet" onClick={() => open.set(true)} />
      <BottomSheet
        isOpen={open()}
        onOpenChange={(next) => open.set(next)}
        label="Filters"
        height="hug"
      >
        <Section padding={4}>
          <VStack gap={2}>
            <Heading level={3}>Filters</Heading>
            <Text type="body">
              Choose filters to narrow the results.
            </Text>
            <Button label="Done" onClick={() => open.set(false)} />
          </VStack>
        </Section>
      </BottomSheet>
    </View>
  );
}

mount(App);
