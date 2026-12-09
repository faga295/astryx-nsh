import { mount, signal, View } from "nsh";
import { NumberInput } from "astryx-nsh";

function App() {
  const value = signal<number | null>(3);
  return (
    <View class="p-6">
      <NumberInput
        label="Count"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
