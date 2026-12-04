import { mount, signal, Text, View } from "nsh";
import { Button, Typeahead, Tokenizer, type BaseTypeaheadMenu, type BaseTypeaheadHandle,
  type TokenizerHandle, type SearchableItem, type SearchContext, type SearchSource } from "astryx-nsh";

const rows = ["Apple", "Apricot", "See all results"].map(label => ({id: label, label}));
let append: (() => void) | undefined;
let rejectSearch: (() => void) | undefined;
const source: SearchSource = {
  bootstrap: () => [],
  search: (query, context?: SearchContext<SearchableItem>) => {
    append = rejectSearch = undefined;
    if (query === "stream") {
      context?.update(rows);
      append = () => {
        context?.update([]);
        context?.update([...rows, {id: "pear", label: "Pear"}]);
      };
      return new Promise<SearchableItem[]>((_, reject) => {
        rejectSearch = () => reject(new Error("Search unavailable"));
      });
    }
    if (query === "pending") return new Promise<SearchableItem[]>(() => {});
    return query === "none" ? [] : rows;
  },
};

function App() {
  const single = signal<SearchableItem | null>(null);
  const tokens = signal<SearchableItem[]>([]);
  function layout(name: string): BaseTypeaheadMenu {
    return {
      role: "listbox",
      render: ({listbox, query, isBusy, isEmptySearch, close}) => <View>
        <View onMouseEnter={() => append?.()}><Text>{name + " results for " + query}</Text></View>
        {listbox}
        <View onMouseEnter={() => query === "dismiss" ? close() : rejectSearch?.()}>
          <Text>{isBusy ? "Searching" : isEmptySearch ? "Search complete with no matches" : "Arrow keys move"}</Text>
        </View>
      </View>,
    };
  }
  const singleRef = {current: null as BaseTypeaheadHandle | null};
  const multiRef = {current: null as TokenizerHandle | null};
  const singleOpens = signal("");
  const multiOpens = signal("");
  function focusSource() {
    const loads = signal(0);
    const started = signal("");
    const tracked: SearchSource = {
      search(query, context) {
        started.set(query);
        return source.search(query, context);
      },
      bootstrap() {
        loads.update(n => n + 1);
        return loads() === 1 ? [] : rows;
      },
    };
    return {loads, started, source: tracked};
  }
  const fruit = focusSource();
  const basket = focusSource();
  const singleMenu = layout("Single");
  const multiMenu = layout("Multi");
  return <View class="gap-3 p-3">
    <Typeahead label="Fruit" value={single()} handleRef={singleRef} hasEntriesOnFocus searchSource={fruit.source}
      onOpenChange={v => singleOpens.update(s => s + (v ? "+" : "-"))} onChange={single.set} emptySearchText="No results found" menu={singleMenu} debounceMs={500} />
    <Tokenizer label="Basket" value={tokens()} handleRef={multiRef} hasEntriesOnFocus searchSource={basket.source}
      onOpenChange={v => multiOpens.update(s => s + (v ? "+" : "-"))} onChange={tokens.set} emptySearchText="No results found" menu={multiMenu} debounceMs={500} />
    <Button label="Reload Fruit" onClick={() => singleRef.current?.open()} />
    <Button label="Reload Basket" onClick={() => multiRef.current?.open()} />
    <Text>{"Fruit loads " + fruit.loads() + " events " + singleOpens()}</Text>
    <Text>{"Basket loads " + basket.loads() + " events " + multiOpens()}</Text>
    <Text>{"Fruit search " + fruit.started()}</Text>
    <Text>{"Basket search " + basket.started()}</Text>
    <Text>{"Picked " + (single()?.label ?? "nothing")}</Text>
    <Text>{"Basket contains " + tokens().map(t => t.label).join(", ")}</Text>
  </View>;
}
mount(App);
