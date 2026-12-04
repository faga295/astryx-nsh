import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Typeahead, Tokenizer, type SearchSource, type SearchableItem} from "astryx-nsh";

function App() {
  const provider = signal("A");
  const selected = signal<SearchableItem[]>([]);
  const reads = signal<string[]>([]);
  const delivered = signal("");
  const chosen = signal("");
  let release: (() => void) | undefined;
  function source(name: string): SearchSource {
    const row = (id: string) => ({id, label: name + " " + id});
    const read = (query: string) => reads.update(previous => [...previous, name + " " + query]);
    return {
      bootstrap() { read("focus"); return [row("first"), row("second")]; },
      search(query, context) {
        read(query);
        if (query !== "pending" && query !== "stream") return query === "empty" ? [] : [row(query)];
        if (query === "stream") context?.update([row("partial"), row("more")]);
        return new Promise<SearchableItem[]>(resolve => {
          release = () => {
            context?.update([row("obsolete batch")]);
            resolve([row("obsolete final")]);
            delivered.set(name + " " + query);
          };
        });
      },
    };
  }
  const a = source("A"), b = source("B");
  const current = () => provider() === "A" ? a : b;
  return <View>
    <View style={{flexDirection:"row", gap:12}}>
      <View onMouseEnter={() => provider.set("A")}><Text>Use A</Text></View>
      <View onMouseEnter={() => provider.set("B")}><Text>Use B</Text></View>
      <View onMouseEnter={() => release?.()}><Text>Deliver old answer</Text></View>
      <View onMouseEnter={() => {
        provider.set("A");
        selected.set([{id:"first", label:"Selected first"}]);
      }}><Text>Select first with A</Text></View>
    </View>
    <BaseTypeahead aria-label="Lookup" value={null} onChange={item => chosen.set(item?.label ?? "")} hasEntriesOnFocus searchSource={current()} debounceMs={0} />
    <Typeahead label="Person" searchSource={current()} debounceMs={0} />
    <Tokenizer label="Members" value={selected()} hasEntriesOnFocus searchSource={current()} debounceMs={0} presentation="popover" />
    <Text>{"Provider " + provider()}</Text>
    <Text>{"Chosen " + chosen()}</Text>
    <Text>{"Delivered " + delivered()}</Text>
    <View role="group" accessibilityLabel={"Reads " + reads().join(" / ")}><Text>{"Reads " + reads().join(" / ")}</Text></View>
  </View>;
}
mount(App);
