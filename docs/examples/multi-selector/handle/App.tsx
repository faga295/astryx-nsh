import { mount, signal, Text, View } from "nsh";
import { Button, MultiSelector, type MultiSelectorHandle } from "astryx-nsh";

function App() {
  const panel = { current: null as MultiSelectorHandle | null };
  const disabled = signal(false);
  const open = signal(false);
  const readOnly = signal(false);
  const observed = signal("");
  const values = signal<string[]>([]);
  return <View>
    <Button label="Open labels" onClick={() => panel.current?.open()} />
    <Button label="Toggle labels" onClick={() => panel.current?.toggle()} />
    <Button label="Close labels" onClick={() => panel.current?.close()} />
    <Button label="Read panel" onClick={() => observed.set(panel.current?.isOpen() ? "Reported open" : "Reported closed")} />
    <Button label="Toggle disabled" onClick={() => disabled.update(v => !v)} />
    <Button label="Toggle read-only" onClick={() => readOnly.update(v => !v)} />
    <MultiSelector label="Labels" options={["Design", "Docs"]} value={values()}
      onChange={items => {
        values.set(items);
        if (items.includes("Docs")) panel.current?.close();
      }} onOpenChange={value => {
        open.set(value);
        observed.set(panel.current?.isOpen() ? "Reported open" : "Reported closed");
      }} handleRef={panel}
      isDisabled={disabled()} isReadOnly={readOnly()} hasSearch
      renderTrigger={props => <Button label={props["aria-readonly"] ? "Read-only labels" : "Choose labels"} {...props} />} />
    <Text>{open() ? "Panel opened" : "Panel closed"}</Text>
    <Text>{observed()}</Text>
  </View>;
}
mount(App);
