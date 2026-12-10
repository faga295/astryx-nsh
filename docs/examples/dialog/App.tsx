import { mount, View } from "nsh";
import { Dialog, Heading, Text, VStack } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <Dialog isOpen isInline width={400}>
        <VStack gap={2}>
          <Heading level={3}>Dialog Title</Heading>
          <Text type="body">
            Are you sure you want to proceed? This action can be undone later from settings.
          </Text>
        </VStack>
      </Dialog>
    </View>
  );
}

mount(App);
