import { mount, signal, View } from "nsh";
import {
  Stack,
  Typeahead,
  type SearchSource,
  type SearchableItem,
} from "astryx-nsh";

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

const fruitSource: SearchSource = {
  search: (query) =>
    fruits.filter((f) => f.label.toLowerCase().includes(query.toLowerCase())),
  bootstrap: () => fruits.slice(0, 5),
};

function App() {
  const value = signal<SearchableItem | null>(null);
  return (
    <View class="p-6">
      <Stack width={320}>
        <Typeahead
          label="Fruit"
          placeholder="Search fruits..."
          searchSource={fruitSource}
          value={value()}
          onChange={(next) => value.set(next)}
        />
      </Stack>
    </View>
  );
}

mount(App);
