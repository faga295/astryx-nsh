import {mount, signal, Text, View} from "nsh";
import {Button, Dialog, Drawer, PowerSearch, Tokenizer, type PowerSearchConfig,
  type PowerSearchFilter, type SearchableItem} from "astryx-nsh";

const people = ["Alice", "Bob"].map(label => ({id: label, label}));
const source = {bootstrap: () => people, search: (q: string) => people.filter(p => p.label.includes(q))};

function Tags(props: {label: string; onAfterRemove?: () => void}) {
  const value = signal<SearchableItem[]>([]);
  return <View>
    <Tokenizer label={props.label} value={value()} onChange={(next, detail) => {
      value.set(next);
      if (detail.type === "remove") props.onAfterRemove?.();
    }} searchSource={source}
      hasClear hasCreate hasEntriesOnFocus debounceMs={0} presentation="popover" />
    <Button label={"Set " + props.label} onClick={() => value.set([...people])} />
    <Text>{props.label + " selection " + value().map(p => p.label).join(",")}</Text>
  </View>;
}

const config: PowerSearchConfig = {name:"projects", fields:[{key:"name",label:"Name",
  operators:[{key:"contains",label:"contains",value:{type:"string"}}]}]};
const filter = (text: string, locked: boolean): PowerSearchFilter => ({
  field:"name", operator:"contains", value:{type:"string",value:text}, isReadOnly:locked,
});

function App() {
  const scope = signal("");
  const filters = signal<PowerSearchFilter[]>([]);
  const nested = signal(false);
  const closeOnRemove = signal(false);
  const burst = signal<SearchableItem[]>([...people]);
  const removers = new Map<string, () => void>();
  return <View>
    <Tags label="People" />
    <Button label="Open dialog" onClick={() => scope.set("dialog")} />
    <Button label="Open drawer" onClick={() => scope.set("drawer")} />
    <Button label="Load filters" onClick={() => filters.set([filter("one",false),filter("two",false)])} />
    <Button label="Load locked filter" onClick={() => filters.set([filter("one",true),filter("two",false)])} />
    <PowerSearch label="Filters" hasClear config={config} filters={filters()} onChange={filters.set} />
    <Text>{"Filters left " + filters().length}</Text>
    <View style={{flexDirection: "row", gap: 8, alignItems: "center"}}>
      <Tokenizer label="Burst people" value={burst()} onChange={burst.set} searchSource={source}
        presentation="popover" renderToken={(item, remove) => {
          removers.set(item.id, remove);
          return <Button label={"Burst " + item.label} onClick={remove} />;
        }} />
      <Button label="Remove burst" onClick={() => {
        removers.get("Alice")?.();
        removers.get("Bob")?.();
        removers.get("Alice")?.();
      }} />
    </View>
    <Dialog label="Edit in dialog" isOpen={scope()==="dialog"} onOpenChange={open => {if (!open) scope.set("");}}>
      <Dialog isInline isOpen><Tags label="Dialog people" /></Dialog>
      <Button label="Edit nested tags" onClick={() => { closeOnRemove.set(false); nested.set(true); }} />
      <Button label="Edit closing tags" onClick={() => { closeOnRemove.set(true); nested.set(true); }} />
      <Dialog label="Nested tags" isOpen={nested()} onOpenChange={open => nested.set(open)}>
        <Tags label="Inner people" onAfterRemove={() => { if (closeOnRemove()) nested.set(false); }} />
        <Button label="Close nested" onClick={() => nested.set(false)} />
      </Dialog>
      <Button label="Done" onClick={() => scope.set("")} />
    </Dialog>
    <Drawer label="Edit in drawer" hasScrim isOpen={scope()==="drawer"} onOpenChange={open => {if (!open) scope.set("");}}>
      <Tags label="Drawer people" />
      <Button label="Done" onClick={() => scope.set("")} />
    </Drawer>
  </View>;
}
mount(App);
