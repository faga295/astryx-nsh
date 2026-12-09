import { mount, signal, View } from "nsh";
import { MultiSelector } from "astryx-nsh";

const options = [
  { value: "apple", label: "Apple" },
  { value: "orange", label: "Orange" },
  { value: "banana", label: "Banana" },
];

function App() {
  const value = signal<string[]>([]);
  return (
    <View class="p-6">
      <MultiSelector
        label="Fruit"
        options={options}
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
