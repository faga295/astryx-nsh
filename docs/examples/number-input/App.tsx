import { mount, signal, View } from "nsh";
import { NumberInput } from "astryx-nsh";

function App() {
  const value = signal<number | null>(0);
  return (
    <View class="p-6">
      <NumberInput
        width={300}
        label="Quantity"
        placeholder="Enter quantity"
        value={value()}
        onChange={(next) => value.set(next)}
        formatValue={(number) => `${number} items`}
        hasNumberSteppers
      />
    </View>
  );
}

mount(App);
