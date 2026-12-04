import {mount, signal, Text, View} from "nsh";
import {Tokenizer, type SearchableItem, type SearchSource} from "astryx-nsh";

const alice = {id: "Alice", label: "Alice"};
const bob = {id: "Bob", label: "Bob"};
const charlie = {id: "Charlie", label: "Charlie"};
const members = [alice, bob, charlie];

function App() {
  const value = signal<SearchableItem[]>([alice]);
  const reads = signal<string[]>([]);
  const delay = signal(0);
  const cap = signal(4);
  const batches = signal<number[]>([]);
  let hold = false;
  let previous: (() => void) | undefined;
  let finish: (() => void) | undefined;
  let fail: (() => void) | undefined;
  let publish: (() => void) | undefined;
  let previousPublish: (() => void) | undefined;

  function read(query: string, update?: (items: SearchableItem[]) => void) {
    reads.update(log => [...log, query || "focus"]);
    const n = reads().length;
    const snapshot = {id: "snapshot", label: "Snapshot " + n};
    const rows = query === "none" ? [] : [...members, snapshot];
    if (!hold) return rows;
    return new Promise<SearchableItem[]>((resolve, reject) => {
      previous = finish;
      previousPublish = publish;
      finish = () => resolve(rows);
      fail = () => reject(new Error("Offline"));
      publish = () => { update?.([charlie, snapshot]); batches.update(log => [...log, n]); };
    });
  }
  const source: SearchSource = {
    bootstrap: () => read(""),
    search: (query, context) => read(query, rows => context?.update(rows)),
  };
  const action = (label: string, apply: () => void) =>
    <View onMouseEnter={apply}><Text>{label}</Text></View>;
  return <View>
    <View style={{flexDirection: "row", flexWrap: "wrap", gap: 8}}>
      {action("Select Alice", () => value.set([alice]))}
      {action("Select Bob", () => value.set([bob]))}
      {action("Select Charlie", () => value.set([charlie]))}
      {action("Rename Bob", () => value.set([{id: "Bob", label: "Robert"}]))}
      {action("Select all", () => value.set([...members, {id: "snapshot", label: "Snapshot"}]))}
      {action("Reach limit", () => value.set([...members, {id: "d", label: "D"}, {id: "e", label: "E"}]))}
      {action("Hold replies", () => { hold = true; })}
      {action("Show one", () => cap.set(1))}
      {action("Show four", () => cap.set(4))}
      {action("Delay searches", () => delay.set(30000))}
      {action("Finish latest", () => finish?.())}
      {action("Finish previous", () => previous?.())}
      {action("Fail latest", () => fail?.())}
      {action("Publish previous", () => previousPublish?.())}
      {action("Publish latest", () => publish?.())}
    </View>
    <Tokenizer label="Members" value={value()} onChange={items => value.set(items)}
      searchSource={source} maxEntries={5} maxMenuItems={cap()} hasEntriesOnFocus debounceMs={delay()} presentation="popover" />
    <Text>{"Reads " + reads().length + " " + reads().join("/")}</Text>
    <Text>{"Published " + batches().join("/")}</Text>
    <Text>{"Selected " + value().map(item => item.id).join(",")}</Text>
  </View>;
}
mount(App);
