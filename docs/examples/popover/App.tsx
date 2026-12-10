import { mount, signal, View } from "nsh";
import { Button, Divider, Heading, Popover, Text, VStack } from "astryx-nsh";

function App() {
  const isOpen = signal(false);

  return (
    <View class="p-6">
      <Popover
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        hasAutoFocus={false}
        placement="below"
        label="Settings"
        width={280}
        content={
          <VStack gap={3}>
            <Heading level={4}>Settings</Heading>
            <Divider />
            <Text type="body">
              Notifications, dark mode, and sound preferences.
            </Text>
          </VStack>
        }
      >
        <Button label="Settings">Settings</Button>
      </Popover>
    </View>
  );
}

mount(App);
