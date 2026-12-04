import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead, Tokenizer, Typeahead, type SearchSource, type SearchableItem} from "astryx-nsh";

function App() {
  const calls = signal<string[]>([]);
  const alternate = signal(false);
  let finish: (() => void) | undefined;
  let publish: (() => void) | undefined;
  const log = (value: string) => calls.update(values => [...values, value]);
  function source(name: string): SearchSource {
    const row = (label: string) => ({id: label, label: name + " " + label});
    return {
      bootstrap() { log(name + " focus"); return [row("focus")]; },
      search(q, context) {
        log(name + " " + q);
        if (q === "now") return [row(q)];
        return new Promise<SearchableItem[]>((resolve, reject) => {
          publish = () => { context?.update([row(q + " partial")]); log("published"); };
          finish = () => {
            if (q === "failed") reject(new Error("cancelled"));
            else if (q === "many") resolve([row("first"), row("second"), row("third")]);
            else resolve(q === "empty" ? [] : [row(q)]);
            log("finished");
          };
        });
      },
    };
  }
  const a = source("A"), b = source("B");
  return <View>
    <View style={{flexDirection: "row", gap: 12}}>
      <View onMouseEnter={() => finish?.()}><Text>Finish request</Text></View>
      <View onMouseEnter={() => publish?.()}><Text>Publish batch</Text></View>
      <View onMouseEnter={() => alternate.update(current => !current)}><Text>Switch source</Text></View>
    </View>
    <BaseTypeahead aria-label="Lookup" value={null} onChange={() => {}} hasEntriesOnFocus
      searchSource={alternate() ? b : a} debounceMs={0} maxMenuItems={2} />
    <BaseTypeahead aria-label="Delayed" value={null} onChange={() => {}} searchSource={a} debounceMs={30000} />
    <Typeahead label="Person" searchSource={a} debounceMs={0} />
    <Tokenizer label="Tags" value={[]} searchSource={a} debounceMs={0} presentation="popover" />
    <View role="group" accessibilityLabel={"Calls " + calls().join(" / ")}>
      <Text>{"Calls " + calls().join(" / ")}</Text>
    </View>
  </View>;
}
mount(App);
