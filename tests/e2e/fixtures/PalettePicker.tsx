import {mount, Scroll, signal, Text, View} from "nsh";
import {Button, Dialog} from "astryx-nsh";
import {CommandPalette, CommandPaletteInput, CommandPaletteItem} from "astryx-nsh/CommandPalette";

const commands = Array.from({length: 32}, (_, i) => ({id: String(i), label: "Command " + i}));
const source = {bootstrap: () => Promise.resolve(commands), search: () => commands};

function App() {
  const open = signal(false);
  const inline = signal(false);
  const chosen = signal("");
  const standalone = signal(false);
  const highlighted = signal(true);
  function show(embedded: boolean) {
    inline.set(embedded);
    open.set(true);
  }
  return <View style={{width: 420}}>
    <Button label="Open inline picker" onClick={() => show(true)} />
    <Button label="Open modal picker" onClick={() => show(false)} />
    <Button label="Open inline dialog" onClick={() => standalone.set(true)} />
    <Text>{"Chosen [" + chosen() + "]"}</Text>
    <CommandPalette isOpen={open()} isInline={inline()} onOpenChange={open.set}
      value="30" searchSource={source} onValueChange={chosen.set}
      renderItem={(item, selected) => <Text>{(selected ? "Current " : "Run ") + item.id}</Text>} />
    <Dialog isOpen={standalone()} isInline>
      <CommandPaletteInput label="Standalone command" />
      <Button label="Toggle highlight" onClick={() => highlighted.set(!highlighted())} />
      <Scroll style={{height: 120, flexShrink: 0}}>
        <View style={{height: 300, flexShrink: 0}} />
        <CommandPaletteItem value="end" isHighlighted={highlighted()}>
          <Text>Standalone end</Text>
        </CommandPaletteItem>
      </Scroll>
    </Dialog>
  </View>;
}
mount(App);
