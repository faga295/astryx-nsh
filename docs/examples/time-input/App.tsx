import { mount, signal, View } from "nsh";
import { TimeInput } from "astryx-nsh";

function App() {
  const value = signal<string | null>(null);
  return (
    <View class="p-6">
      <TimeInput
        label="Time"
        placeholder="Select a time"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
