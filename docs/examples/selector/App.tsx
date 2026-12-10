import { mount, signal, View } from "nsh";
import { Selector } from "astryx-nsh";

function App() {
  const value = signal<string | null>(null);

  return (
    <View class="p-6">
      <Selector
        controlStyle={{ width: 300 }}
        label="Fruit"
        options={["Apple", "Banana", "Orange", "Mango", "Pineapple"]}
        placeholder="Select a fruit..."
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
