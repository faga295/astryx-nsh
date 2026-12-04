import {mount, signal, Text, View} from "nsh";
import {Tokenizer} from "astryx-nsh/Tokenizer";
import type {SearchableItem, SearchSource} from "astryx-nsh";

const people = ["Terry", "Teo", "Tessa"].map(label => ({id: label, label}));
const directory = Array.from({length: 65}, (_, i) => {
  const label = "Member " + String(i + 1);
  return {id: label, label};
});
const directorySource: SearchSource = {bootstrap: () => directory, search: () => directory};

function App() {
  const lateReplies = signal(0);
  const source: SearchSource = {
    bootstrap: () => [],
    search: query => query === "slow"
      ? new Promise(resolve => setTimeout(() => {
          resolve([{id: "late", label: "Late answer"}]);
          lateReplies.update(n => n + 1);
        }, 750))
      : people.filter(i => i.label.toLowerCase().includes(query.toLowerCase())),
  };
  const value = signal<SearchableItem[]>([people[2]]);
  return <View class="gap-2">
    <Tokenizer label="People" presentation="bottom-sheet" value={value()} onChange={value.set}
      searchSource={source} maxMenuItems={1} minQueryLength={2} debounceMs={0}
      emptySearchText={<Text>Try a surname</Text>} />
    <Tokenizer label="Places" presentation="bottom-sheet" value={[]} onChange={() => {}}
      searchSource={source} debounceMs={0} />
    <Tokenizer label="Directory" presentation="bottom-sheet" value={[directory[0]]}
      onChange={() => {}} searchSource={directorySource} maxEntries={1} maxMenuItems={65} />
    <Text>{"Late replies: " + lateReplies()}</Text>
  </View>;
}
mount(App);
