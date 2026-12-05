import { mount, signal } from "nsh";
import { SelectableCard } from "astryx-nsh";

function App() {
  const selected = signal(false);
  return <SelectableCard label="Daily digest" isSelected={selected()} onChange={next => selected.set(next)}>
    Receive a daily digest
  </SelectableCard>;
}
mount(App);
