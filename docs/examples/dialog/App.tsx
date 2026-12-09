import { mount, signal, View } from "nsh";
import { Button, Dialog, DialogHeader, Text } from "astryx-nsh";

function App() {
  const open = signal(false);

  return (
    <View class="p-6">
      <Button label="Open dialog" onClick={() => open.set(true)} />
      <Dialog
        isOpen={open()}
        onOpenChange={(next) => open.set(next)}
        width={400}
      >
        <DialogHeader
          title="Dialog Title"
          onOpenChange={(next) => open.set(next)}
        />
        <Text type="body">
          Are you sure you want to proceed? This action can be undone later from settings.
        </Text>
      </Dialog>
    </View>
  );
}

mount(App);
