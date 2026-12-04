import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Button, Tokenizer, type SearchableItem, type SearchSource} from "astryx-nsh";

function App() {
  const disabled = signal(false);
  const external = signal(false);
  const tags = signal<SearchableItem[]>([]);
  const events = signal<string[]>([]);
  const record = (entry: string) => events.update(previous => [...previous, entry]);
  const search: SearchSource = {
    bootstrap: () => [],
    search(q) { record("search " + q); return [{id: q, label: "Match " + q}]; },
    cancel() { record("cancel"); },
  };
  const choices: SearchSource = {
    bootstrap() { record("load choices"); return ["Maple", "Oak", "Pine"].map(id => ({id, label: id})); },
    search: () => [],
    cancel() { record("cancel choices"); },
  };
  return <View>
    <BaseTypeahead aria-label="First search" isDisabled={disabled()} value={null}
      onChange={() => record("first selected")} onOpenChange={open => record(open ? "first opened" : "first closed")}
      searchSource={search} debounceMs={0} />
    <Button label="Disable first field" onClick={() => { record("disable first"); disabled.set(true); }} />
    <Tokenizer label="Trees" value={tags()} onChange={(items, change) => {
      if (change.type === "add") record("choose " + change.item.label);
      tags.set(external() ? [{id: "elm", label: "Elm"}] : items);
    }} hasEntriesOnFocus searchSource={choices} presentation="popover" />
    <Button label="Use external selection" onClick={() => { external.set(true); tags.set([]); }} />
    <View role="group" accessibilityLabel={"Trace: " + events().join(" / ")}>
      <Text>{"Trace: " + events().join(" / ")}</Text>
    </View>
  </View>;
}
mount(App);
