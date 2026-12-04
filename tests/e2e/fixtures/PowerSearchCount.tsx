import { keymap, mount, signal, View } from "nsh";
import { Button, Dialog, PowerSearch, type PowerSearchConfig, type PowerSearchFilter,
  type PowerSearchPresentation } from "astryx-nsh";

const config: PowerSearchConfig = {name: "records", fields: [
  {key: "name", label: "Name", operators: [{key: "contains", value: {type: "string"}}]},
  {key: "star", label: "Starred", operators: [{key: "yes", label: "is set", value: {type: "empty"}}]},
]};
const initial: PowerSearchFilter = {field: "name", operator: "contains", value: {type: "string", value: "Ada"}};

function Search(props: {label: string}) {
  const filters = signal([initial]);
  const count = signal<number | string | undefined>(12);
  const mode = signal<PowerSearchPresentation>("bottom-sheet");
  const switchMode = () => mode.set(mode() === "popover" ? "bottom-sheet" : "popover");
  keymap.bind("ctrl+alt+m", switchMode, {when: "always"});
  let sequence = 0;
  const readings = [1, "1 result", 3, "About five matches", undefined, 0, 1234];
  keymap.bind("ctrl+alt+r", () => count.set(readings[sequence++ % readings.length]), {when: "always"});
  return <View>
    <PowerSearch label={props.label} placeholder="Find projects" config={config} filters={filters()} resultCount={count()}
      presentation={mode()} onChange={next => { filters.set(next); count.set(240); }} />
    <Button label="Load fixed filter" onClick={() => filters.set([initial, {...initial, value: {type: "string", value: "fixed"}, isReadOnly: true}])} />
    <Button label="Switch mode" onClick={switchMode} />
  </View>;
}

function App() {
  const hosted = signal(false);
  return <View>
    {hosted() ? <Dialog label="Settings" isOpen><Search label="Hosted projects" /></Dialog>
      : <View><Search label="Projects" /><Button label="Open settings" onClick={() => hosted.set(true)} /></View>}
  </View>;
}
mount(App);
