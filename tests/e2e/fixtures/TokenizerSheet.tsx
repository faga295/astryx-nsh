import {mount, signal, Text, View} from "nsh";
import {Button, type SearchableItem, type TokenizerHandle} from "astryx-nsh";
import {Tokenizer, type TokenizerPresentation} from "astryx-nsh/Tokenizer";

const people = [
  {id: "lin", label: "Lin"},
  {id: "ada", label: "Ada"},
  {id: "sam", label: "Sam"},
];
const source = {
  bootstrap: () => people,
  search: (query: string) => people.filter(person =>
    person.label.toLowerCase().includes(query.trim().toLowerCase())),
};

function App() {
  const values = signal<SearchableItem[]>([people[2]]);
  const handle = {current: null as TokenizerHandle | null};
  const mode = signal<TokenizerPresentation>("bottom-sheet");
  const opened = signal(0);
  const commits = signal(0);
  const limit = signal(2);
  const event = signal("None");
  return <View class="gap-3 p-2">
    <Tokenizer label="Team" presentation={mode()} handleRef={handle} hasAutoFocus
      renderItem={item => <Text>{"Popover choice " + item.label}</Text>}
      value={values()} searchSource={source} debounceMs={0} hasCreate maxEntries={limit()}
      onOpenChange={() => opened.update(n => n + 1)}
      onChange={(items, change) => {
        commits.update(n => n + 1);
        values.set(items);
        event.set(change.type === "reorder" ? change.type : change.type + " " + change.item.label);
      }} />
    <Button label="Focus team" onClick={() => handle.current?.focus()} />
    <Button label="Open via handle" onClick={() => handle.current?.open()} />
    <Button label="Limit to one" onClick={() => limit.set(1)} />
    <Button label="Use adaptive" onClick={() => mode.set("adaptive")} />
    <Button label="Use popover" onClick={() => mode.set("popover")} />
    <Text>{"Open events: " + opened()}</Text>
    <Text>{"Saved: " + values().map(item => item.label).join(",")}</Text>
    <Text>{"Change: " + event()}</Text>
    <Text>{"Commits: " + commits()}</Text>
  </View>;
}
mount(App);
