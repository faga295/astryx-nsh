import { mount, signal, View } from "nsh";
import { Selector } from "astryx-nsh";

function App() {
  const value = signal<string | null>(null);
  return (
    <View class="p-6">
      <Selector
        label="Fruit"
        options={[
          { value: "apple", label: "Apple" },
          { value: "orange", label: "Orange" },
          { value: "banana", label: "Banana" },
        ]}
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
