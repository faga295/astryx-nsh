import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Typeahead, type SearchSource, type SearchableItem} from "astryx-nsh/Typeahead";
import {Button, CommandPaletteGroup as RootGroup} from "astryx-nsh";
import {CommandPalette, CommandPaletteGroup} from "astryx-nsh/CommandPalette";
import {Tokenizer} from "astryx-nsh/Tokenizer";

const members = {group: "Members"};
const initial = [
  {id: "a", label: "Alpha", auxiliaryData: members},
  {id: "overview", label: "Overview"},
  {id: "s", label: "Settings", auxiliaryData: {group: "Actions"}},
  {id: "b", label: "Beta", auxiliaryData: members},
];
const more = [...initial, {id: "guide", label: "Guide"}, {id: "hidden", label: "Outside cap"}];

function App() {
  const selected = signal<SearchableItem | null>(null);
  const tags = signal<SearchableItem[]>([]);
  const change = signal("");
  const palette = signal(false);
  const heading = signal("Recent");
  const requests = signal(0);
  let finish: (() => void) | undefined;
  const shortRequests = signal(0);
  const source: SearchSource = {
    bootstrap: () => initial,
    search(query, context) {
      requests.update(n => n + 1);
      if (query === "Q" || query === "QA") shortRequests.update(n => n + 1);
      if (query !== "stream") return more;
      context?.update(initial);
      return new Promise(resolve => { finish = () => resolve(more); });
    },
  };
  return <View style={{width: 380, gap: 8}}>
    {palette() ? <View>
      <CommandPalette isInline isOpen label="Directory commands" searchSource={source}
        onValueChange={id => change.set("command " + id)} />
      <CommandPaletteGroup heading={heading()}><Text>Custom command</Text></CommandPaletteGroup>
      <Button label="Rename group" onClick={() => heading.set("Pinned")} />
      <Text>{RootGroup === CommandPaletteGroup ? "Shared command group" : "Different command group"}</Text>
    </View> : <View style={{gap: 8}}>
      <BaseTypeahead aria-label="Directory" value={selected()} onChange={selected.set}
        searchSource={source} hasEntriesOnFocus maxMenuItems={5} debounceMs={0} />
      <Typeahead label="Project" value={selected()} onChange={selected.set}
        searchSource={source} hasEntriesOnFocus maxMenuItems={5} debounceMs={0} />
      <Tokenizer label="Tags" searchSource={source} value={tags()} hasCreate maxMenuItems={5}
        minQueryLength={3} debounceMs={0}
        renderItem={item => {
          const data = item.auxiliaryData;
          const value = data && typeof data === "object" && "__createdValue" in data ? data.__createdValue : "";
          return <View testID={item.id + ":" + value}><Text>{item.label}</Text></View>;
        }}
        onChange={(items, action) => { tags.set(items); change.set(action.type + " " + items.map(i => i.id).join(",")); }} />
      <Text>{"Chosen " + (selected()?.id ?? "none")}</Text>
      <Text>{"Searches " + requests()}</Text>
      <Text>{"QA requests " + shortRequests()}</Text>
      <View onMouseEnter={() => finish?.()}><Text>Finish stream</Text></View>
      <Button label="Show commands" onClick={() => palette.set(true)} />
    </View>}
    <Text>{"Change " + change()}</Text>
  </View>;
}
mount(App);
