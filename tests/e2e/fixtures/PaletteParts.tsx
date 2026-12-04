import {mount, signal, Text, View} from "nsh";
import {Button, Dialog, CommandPaletteEmpty as RootEmpty, CommandPaletteFooter as RootFooter,
  CommandPaletteItem as RootItem, CommandPaletteList as RootList} from "astryx-nsh";
import {CommandPalette, CommandPaletteInput, CommandPaletteEmpty, CommandPaletteFooter,
  CommandPaletteItem, CommandPaletteList} from "astryx-nsh/CommandPalette";
import type {SearchSource} from "astryx-nsh/Typeahead";

const commands = [{id: "first", label: "First command"}, {id: "last", label: "Last command"}];
function App() {
  const pending = signal(false);
  const defaultEmpty = signal(false);
  let finish: (() => void) | undefined;
  const source: SearchSource = {
    bootstrap: () => [],
    search(query) {
      defaultEmpty.set(query === "default");
      if (query === "pending") return new Promise(resolve => {
        finish = () => { pending.set(false); resolve([]); };
        pending.set(true);
      });
      return query === "all" ? commands : [];
    },
  };
  const panel = signal(false);
  const chosen = signal("none");
  const open = signal(true);
  const inline = signal(true);
  const nested = signal(false);
  const typed = signal("");
  const changed = signal("");
  return <View style={{width: 400}}>
    {panel() ? <CommandPalette isInline={inline()} isOpen={open()} onOpenChange={open.set} searchSource={source}
      onValueChange={chosen.set}
      emptySearchText={defaultEmpty() ? undefined : <CommandPaletteEmpty><Button label="Retry" onClick={() => chosen.set("retry")} /></CommandPaletteEmpty>}
      footer={<CommandPaletteFooter><Text>Custom footer</Text>
        {pending() ? <Button label="Finish search" onClick={() => finish?.()} /> : null}
        <Button label="More help" tooltip="Show command help" onClick={() => nested.set(true)} />
        <Dialog isOpen={nested()} label="Command help" onOpenChange={nested.set}>
          <Button label="Done" onClick={() => nested.set(false)} />
        </Dialog>
      </CommandPaletteFooter>} />
      : <View>
        <CommandPaletteInput label="Standalone query" onValueChange={typed.set}
          onChange={event => changed.set(event.target.value)} />
        <Text>{"Typed " + typed() + " / " + changed()}</Text>
        <CommandPaletteList label="Pinned commands">
          <CommandPaletteItem value="edit" isSelected onSelect={chosen.set}><Text>Edit</Text></CommandPaletteItem>
          <CommandPaletteItem value="cancel" onClick={event => { chosen.set("cancelled"); event.preventDefault(); }} onSelect={chosen.set}><Text>Cancel selection</Text></CommandPaletteItem>
          <CommandPaletteItem value="locked" isHighlighted isDisabled onSelect={chosen.set}><Text>Locked</Text></CommandPaletteItem>
        </CommandPaletteList>
        <CommandPaletteFooter />
        <Text>{RootEmpty === CommandPaletteEmpty && RootFooter === CommandPaletteFooter &&
          RootItem === CommandPaletteItem && RootList === CommandPaletteList ? "Shared exports" : "Different exports"}</Text>
        <Button label="Show palette" onClick={() => panel.set(true)} />
      </View>}
    {panel() && !open() ? <Button label="Open modal palette" onClick={() => { inline.set(false); open.set(true); }} /> : null}
    <Text>{"Chosen " + chosen()}</Text>
  </View>;
}
mount(App);
