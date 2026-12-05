import {mount, signal, Text, View} from "nsh";
import {BaseTypeahead as RootBase, Button, createStaticSource, type BaseTypeaheadHandle, type BaseTypeaheadRef} from "astryx-nsh";
import {BaseTypeahead} from "astryx-nsh/Typeahead";

const items = [
  {id: "a", label: "Alpha", tag: "first"},
  {id: "b", label: "Beta", tag: "second"},
];
const source = createStaticSource(items);
function App() {
  let input: BaseTypeaheadRef | undefined;
  const handle: {current: BaseTypeaheadHandle | null} = {current: null};
  const selected = signal(items[0]);
  const typed = signal("");
  const disabled = signal(false);
  const requests = signal(0);
  const focusEvent = signal("");
  return <View style={{width: 340}}>
    <BaseTypeahead aria-label="Member" value={selected()} searchSource={source}
      handleRef={handle} hasEntriesOnFocus debounceMs={0} menuWidth={350}
      isDisabled={disabled()} isFocusableDisabled={disabled()}
      onFocus={e => focusEvent.set("Focused [" + e.target.value + "]")}
      onBlur={e => focusEvent.set("Blurred [" + e.target.value + "]")}
      onChangeQuery={typed.set} onChange={item => { if (item) selected.set(item); }} />
    <Text>{"Selection " + selected().tag}</Text><Text>{"Query [" + typed() + "]"}</Text>
    <Text>{focusEvent()}</Text>
    <Button label="Open members" onClick={() => handle.current?.open()} />
    <Button label="Toggle members" onClick={() => disabled.set(!disabled())} />
    <Button label="Focus symbols" onClick={() => input?.focus()} />
    <RootBase ref={node => { input = node; }} aria-label="Symbols" minQueryLength={2} debounceMs={0}
      searchSource={{bootstrap: () => [], search: q => { requests.update(n => n + 1); return [{id:q, label:q}]; }}} />
    <Text>{"Symbol requests " + requests()}</Text>
  </View>;
}
mount(App);
