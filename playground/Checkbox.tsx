import { mount, signal, Text, View } from "nsh";
import { Checkbox } from "astryx-nsh";

function App() {
  const enabled = signal(false);
  return (
    <View class="flex-1 gap-4 p-6">
      <Checkbox
        label="Notifications"
        checked={enabled()}
        onChange={({ checked }) => enabled.set(checked)}
      />
      <Text>{enabled() ? "On" : "Off"}</Text>
    </View>
  );
}

mount(App);
