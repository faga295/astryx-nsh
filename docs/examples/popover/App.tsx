import { mount, signal, View } from "nsh";
import { Button, Popover, Text } from "astryx-nsh";

function App() {
  const isOpen = signal(false);
  return (
    <View class="p-6">
      <Popover
        isOpen={isOpen()}
        onOpenChange={(next) => isOpen.set(next)}
        content={<Text type="body">Popover content goes here.</Text>}
      >
        <Button label="Open popover" variant="secondary" />
      </Popover>
    </View>
  );
}

mount(App);
