import { mount, signal, Text, View } from "nsh";
import { BottomSheet, Button } from "astryx-nsh";

function App() {
  const open = signal(false);
  return <View class="gap-3 p-6">
    <Button label="Open bottom sheet" onClick={() => open.set(true)} />
    <BottomSheet
      isOpen={open()}
      label="Share options"
      snapPoints={[0.45, 0.85]}
      onOpenChange={next => open.set(next)}
    >
      <View class="gap-3">
        <Text>Choose how to share this project.</Text>
        <Button label="Done" onClick={() => open.set(false)} />
      </View>
    </BottomSheet>
  </View>;
}

mount(App);
