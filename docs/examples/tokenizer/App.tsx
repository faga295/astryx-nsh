import { mount, signal, View } from "nsh";
import { Tokenizer, createStaticSource, type SearchableItem } from "astryx-nsh";

const teams = ["Design", "Docs", "Engineering", "Support", "Operations"].map(
  label => ({ id: label, label }),
);

const source = createStaticSource(teams);

function App() {
  const value = signal<SearchableItem[]>(teams.slice(0, 4));
  return <View style={{ maxWidth: 260 }}>
    <Tokenizer label="Tags" value={value()} tokenOverflowBehavior="unfocusedLayer"
      searchSource={source}
      hasEntriesOnFocus hasCreate hasClear onChange={items => value.set(items)} />
  </View>;
}
mount(App);
