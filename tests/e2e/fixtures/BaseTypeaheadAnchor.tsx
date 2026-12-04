import { mount, signal, Text, View, type ViewRef } from "nsh";
import { BaseTypeahead, Button, type BaseTypeaheadHandle } from "astryx-nsh";

const matches = [{id: "a", label: "Alpha"}];
const source = {
  search: (query: string) => query === "long" ? [...matches, {
    id: "long", label: "A result with enough text to need considerably more space than the anchor",
  }] : matches,
  bootstrap: () => matches,
};

function App() {
  const query = signal("");
  const hoverWide = signal(false);
  const dialog = signal(false);
  const handle = {current: null as BaseTypeaheadHandle | null};
  const holder = {current: null as ViewRef | null};
  const measured = signal(0);
  const direct = signal<ViewRef | null>(null);
  const anchor = () => query() === "fallback" ? null : query() === "direct" ? direct() : holder;
  return <View style={{padding: 20}}>
    <View style={{width: 120}}>
      <BaseTypeahead aria-label="Anchored field" searchSource={source} debounceMs={0}
        anchorRef={anchor()} menuWidth={query() === "larger" ? 320 : query() === "cap" ? 2000 : query() === "tiny" ? 40 : undefined}
        handleRef={handle} menu={dialog() ? {role: "dialog", label: "Anchor details", render: () => <Text>Details</Text>} : {role: "listbox", render: ({listbox}) =>
          <View onLayout={event => measured.set(Math.round(event.bounds.size.width))}>{listbox}</View>}}
        onChangeQuery={value => { hoverWide.set(false); query.set(value); }} />
    </View>
    <View testID="external-anchor" ref={node => { holder.current = node; direct.set(node); }}
      onMouseEnter={() => hoverWide.set(true)}
      style={{marginLeft: 35, marginTop: 8, width: query() === "wider" ? 270 : hoverWide() ? 250 : 210, height: 20}} />
    <Button label="Show details" onClick={() => { dialog.set(true); handle.current?.open(); }} />
    <Text>{"Popup width " + measured()}</Text>
  </View>;
}
mount(App);
