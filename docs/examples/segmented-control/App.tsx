import { mount, signal } from "nsh";
import { SegmentedControl, SegmentedControlItem } from "astryx-nsh";

function App() {
  const mode = signal("list");
  return <SegmentedControl label="Display" value={mode()} onChange={next => mode.set(next)}>
    <SegmentedControlItem label="List" value="list" />
    <SegmentedControlItem label="Grid" value="grid" />
  </SegmentedControl>;
}
mount(App);
