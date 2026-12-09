import { mount, signal, View } from "nsh";
import { Switch } from "astryx-nsh";

function App() {
  const value = signal(true);
  return (
    <View class="p-6">
      <Switch
        label="Notify my team"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
