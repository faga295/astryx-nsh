import { mount, signal, View } from "nsh";
import { Switch } from "astryx-nsh";

function App() {
  const enabled = signal(true);
  return (
    <View class="p-6">
      <Switch
        label="Enable notifications"
        value={enabled()}
        onChange={(next) => enabled.set(next)}
      />
    </View>
  );
}

mount(App);
