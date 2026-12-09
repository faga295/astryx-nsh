import { mount, signal, View } from "nsh";
import { Button, Drawer, DrawerHeader, Text, VStack } from "astryx-nsh";

function App() {
  const open = signal(false);

  return (
    <View class="p-6">
      <Button label="Open drawer" onClick={() => open.set(true)} />
      <Drawer
        isOpen={open()}
        onOpenChange={(next) => open.set(next)}
        label="Details"
        width={360}
      >
        <VStack gap={3}>
          <DrawerHeader
            title="Details"
            onOpenChange={(next) => open.set(next)}
          />
          <Text type="body">
            Close with Escape, the scrim, or the close button.
          </Text>
        </VStack>
      </Drawer>
    </View>
  );
}

mount(App);
