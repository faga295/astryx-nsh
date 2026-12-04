import {mount, signal, Text, View} from "nsh";
import {Sheet} from "nsh/base";
import {Button, type SearchableItem} from "astryx-nsh";
import {Tokenizer} from "astryx-nsh/Tokenizer";

const tags = ["Design", "Engineering"].map(label => ({id: label, label}));
const source = {bootstrap: () => tags, search: () => tags};

function App() {
  const open = signal(false);
  const selected = signal<SearchableItem[]>([tags[0]]);
  return <View class="p-4">
    <Button label="Open step" onClick={() => open.set(true)} />
    <Sheet open={open()} accessibilityLabel="Value" onOpenChange={event => open.set(event.open)}>
      <View class="p-4">
        <Tokenizer label="Tags" presentation="bottom-sheet" value={selected()}
          onChange={selected.set} searchSource={source} debounceMs={0} />
        <Text>{"Saved tags: " + selected().map(item => item.label).join(",")}</Text>
      </View>
    </Sheet>
  </View>;
}
mount(App);
