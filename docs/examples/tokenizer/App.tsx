import { mount, signal, View } from "nsh";
import { Tokenizer, createStaticSource, type SearchableItem } from "astryx-nsh";

const tags: SearchableItem[] = [
  { id: "1", label: "Design" },
  { id: "2", label: "Engineering" },
  { id: "3", label: "Marketing" },
  { id: "4", label: "Product" },
  { id: "5", label: "Research" },
  { id: "6", label: "Sales" },
];

const source = createStaticSource(tags);

function App() {
  const value = signal<SearchableItem[]>([tags[0], tags[1]]);
  return (
    <View class="p-6">
      <Tokenizer
        label="Tags"
        placeholder="Search..."
        searchSource={source}
        value={value()}
        onChange={(items) => value.set(items)}
      />
    </View>
  );
}

mount(App);
