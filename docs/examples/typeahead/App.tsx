import { mount, signal, View } from "nsh";
import { Typeahead, createStaticSource, type SearchableItem } from "astryx-nsh";

const fruits: SearchableItem[] = [
  { id: "1", label: "Apple" },
  { id: "2", label: "Banana" },
  { id: "3", label: "Cherry" },
  { id: "4", label: "Date" },
  { id: "5", label: "Elderberry" },
  { id: "6", label: "Fig" },
  { id: "7", label: "Grape" },
  { id: "8", label: "Honeydew" },
];

const source = createStaticSource(fruits);

function App() {
  const value = signal<SearchableItem | null>(null);
  return (
    <View class="p-6">
      <Typeahead
        label="Fruit"
        placeholder="Search fruits..."
        searchSource={source}
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
