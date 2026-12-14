import { mount, View } from "nsh";
import { Section, Text, VStack } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <VStack gap={4}>
        <Section
          variant="section"
          padding={4}
          dividers={["top", "bottom", "start", "end"]}
        >
          <VStack gap={4}>
            <VStack gap={1}>
              <Text type="body" weight="bold">
                Section
              </Text>
              <Text type="supporting" color="secondary">
                White background.
              </Text>
            </VStack>
            <Section variant="muted" padding={4} dividers={["top"]}>
              <VStack gap={1}>
                <Text type="body" weight="bold">
                  Wash
                </Text>
                <Text type="supporting" color="secondary">
                  Gray background.
                </Text>
              </VStack>
            </Section>
          </VStack>
        </Section>
        <Section variant="transparent" padding={4}>
          <VStack gap={1}>
            <Text type="body" weight="bold">
              Transparent
            </Text>
            <Text type="supporting" color="secondary">
              No background, shows the color behind it.
            </Text>
          </VStack>
        </Section>
      </VStack>
    </View>
  );
}

mount(App);
