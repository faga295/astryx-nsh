import {mount, signal, Text, View} from "nsh";
import {Button, CommandPalette, type SearchableItem, type SearchSource} from "astryx-nsh";

const initial = [
  {id: "plan", label: "Plan"},
  {id: "apple", label: "Apple", auxiliaryData: {group: "Fruit"}},
  {id: "plum", label: "Plum", auxiliaryData: {group: "Fruit"}},
];
function App() {
  const open = signal(true);
  const alternate = signal(false);
  const pending = signal<string[]>([]);
  const completed = signal("");
  const cancellations = signal("");
  const cancelled = (source: string) => cancellations.update(value => value + source);
  const resolvers = new Map<string, (items: SearchableItem[]) => void>();
  const source: SearchSource = {
    cancel: () => cancelled("A"),
    bootstrap: () => initial,
    search(query) {
      if (query === "failed") return Promise.reject(new Error("Search unavailable"));
      return new Promise(resolve => {
        resolvers.set(query, resolve);
        pending.set([...resolvers.keys()]);
      });
    },
  };
  const second: SearchSource = {
    cancel: () => cancelled("B"),
    bootstrap: () => [{id: "axe", label: "Axe"}],
    search: query => query === "many" ? initial.slice(1) : [{id: "new", label: "New " + query}],
  };
  function settle(query: string) {
    const resolve = resolvers.get(query);
    if (!resolve) return;
    resolvers.delete(query);
    pending.set([...resolvers.keys()]);
    completed.set(query);
    resolve(query === "missing" ? [] : [{id: "answer", label: "Answer " + query}]);
  }
  return <View style={{width: 460}}>
    <CommandPalette isInline isOpen={open()} onOpenChange={open.set} value="plum"
      searchSource={alternate() ? second : source}
      emptySearchText={<View><Text>Nothing here</Text><Text>Try another name</Text></View>} />
    <Button label="Switch source" onClick={() => alternate.set(!alternate())} />
    <Button label={open() ? "Hide palette" : "Show palette"} onClick={() => open.set(!open())} />
    {pending().map(query => <Button label={"Finish [" + query + "]"} onClick={() => settle(query)} />)}
    <Text>{"Cancellations " + cancellations()}</Text>
    <Text>{"Finished [" + completed() + "]"}</Text>
  </View>;
}
mount(App);
