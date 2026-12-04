import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Tokenizer, type SearchSource} from "astryx-nsh";
import {BaseTypeahead as SubpathBase} from "astryx-nsh/Typeahead";

const group = {group: "Team"};
const a = {id: "a", label: "Alpha", tag: "a", auxiliaryData: group};
const b = {id: "b", label: "Beta", tag: "b", auxiliaryData: undefined};
const hidden = {...b, id: "h", label: "Hidden"};
type Item = typeof a | typeof b;

function App() {
  const switched = signal(false);
  const selected = signal<Item | null>(null);
  const started = signal("");
  const searches = signal(0);
  const derived = signal("");
  let finish: (() => void) | undefined;
  let reject: (() => void) | undefined;
  let lastEntry: Item | undefined;
  const source: SearchSource<Item> = {
    bootstrap: () => [a],
    search(query, context) {
      searches.update(n => n + 1);
      started.set(query);
      if (query === "empty") return [];
      if (query === "failed") return Promise.reject(new Error("Offline"));
      context?.update([a, b]);
      return new Promise((yes, no) => {
        finish = () => yes([a, b, hidden]);
        reject = () => no(new Error("Offline"));
      });
    },
  };
  if (SubpathBase !== BaseTypeahead) throw Error("Base entry mismatch");
  return <View>
    <View onMouseEnter={() => switched.set(true)}><Text>Switch entry handler</Text></View>
    <View onMouseEnter={() => finish?.()}><Text>Finish answer</Text></View>
    <View onMouseEnter={() => reject?.()}><Text>Reject answer</Text></View>
    <BaseTypeahead<Item> aria-label="Derived" searchSource={source} value={selected()}
      hasEntriesOnFocus minQueryLength={3} maxMenuItems={2} debounceMs={0}
      __queryEntries={switched() ? query => [{...b, label: "New " + query}] : (query, items) => {
        if (items.length && (items[0] !== a || items[1] !== b || items.length !== 2))
          throw Error("Expected capped originals in source order");
        derived.set("Derived " + query + " from " + items.length);
        if (query === "x") return [];
        lastEntry = {id: "entry", label: "Use " + query, tag: query, auxiliaryData: group};
        return [lastEntry];
      }} onChange={item => {
        if (item?.id === "entry" && item !== lastEntry) throw Error("Lost the caller's original entry");
        selected.set(item);
      }} />
    <Tokenizer<Item> label="Creatable" value={[]} searchSource={source}
      presentation="popover" hasCreate maxMenuItems={2} debounceMs={0} />
    <SubpathBase<Item> aria-label="Zero cap" searchSource={source} maxMenuItems={0} debounceMs={0}
      value={null} onChange={() => {}} __queryEntries={() => [{...a, label: "Zero entry"}]} />
    <Text>{"Started " + started()}</Text>
    <Text>{"Requests " + searches()}</Text><Text>{derived()}</Text>
    <Text>{"Selected " + (selected()?.tag ?? "none")}</Text>
  </View>;
}
mount(App);
