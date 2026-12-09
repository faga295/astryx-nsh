import { mount, View } from "nsh";
import { Section, Text, VStack } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <Section variant="section" padding={5}>
        <VStack gap={1}>
          <Text type="body" weight="bold">
            Section
          </Text>
          <Text type="supporting" color="secondary">
            White background.
          </Text>
        </VStack>
      </Section>
    </View>
  );
}

mount(App);
