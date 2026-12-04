import {mount, signal, Text, View} from "nsh";
import {Button, CommandPalette, CommandPaletteInput} from "astryx-nsh";

const commands = [{id: "open", label: "Open file"}, {id: "save", label: "Save file"}];
const source = {bootstrap: () => commands, search: () => commands};
function App() {
  const open = signal(true);
  const inline = signal(true);
  const blocked = signal(true);
  const chosen = signal("none");
  const keys = signal<string[]>([]);
  const focus = signal("");
  const standaloneKeys = signal<string[]>([]);
  return <View style={{width: 400}}>
    <CommandPalette value="save" isInline={inline()} isOpen={open()} onOpenChange={open.set} searchSource={source}
      onValueChange={chosen.set}
      footer={!inline() ? <Button label="Allow dismissal" onClick={() => blocked.set(false)} /> : undefined}
      input={<CommandPaletteInput label="Filter files"
        onFocus={e => focus.set("Focused [" + e.target.value + "]")}
        onBlur={e => focus.set("Blurred [" + e.target.value + "]")}
        onKeyDown={event => {
          keys.update(previous => [...previous, event.key + (event.shiftKey ? "+Shift" : "")]);
          if (blocked()) event.preventDefault();
          else Promise.resolve().then(() => event.preventDefault());
        }} />} />
    <Button label="Allow keys" onClick={() => blocked.set(false)} />
    {!open() ? <CommandPaletteInput label="Standalone search" hasAutoFocus={false}
      onKeyDown={event => standaloneKeys.update(keys => [...keys, event.key + (event.shiftKey ? "+Shift" : "")])} /> : null}
    {!open() ? <Button label="Open modal" onClick={() => {
      inline.set(false); blocked.set(true); keys.set([]); open.set(true);
    }} /> : null}
    <Text>{"Standalone keys [" + standaloneKeys().join(",") + "]"}</Text>
    <Text>{focus()}</Text>
    <Text>{"Keys [" + keys().join(",") + "]"}</Text>
    <Text>{"Chosen " + chosen()}</Text>
  </View>;
}
mount(App);
