import {mount, signal} from "nsh";
import {Typeahead, createStaticSource, type SearchableItem} from "astryx-nsh";
const projects = [{id:"docs",label:"Documentation"},{id:"editor",label:"Editor"}];
const source = createStaticSource(projects);
function App() {
  const value = signal<SearchableItem | null>(null);
  return <Typeahead label="Project" value={value()} searchSource={source} hasEntriesOnFocus onChange={next=>value.set(next)} />;
}
mount(App);
