import {mount, Scroll, signal, Text, View} from "nsh";
import {Button, TextInput, CommandPalette, CommandPaletteInput, useCommandPaletteContext,
  type CommandPaletteContextValue} from "astryx-nsh";
import * as root from "astryx-nsh";
import * as palette from "astryx-nsh/CommandPalette";

for (const name of ["CommandPalette", "CommandPaletteInput", "CommandPaletteList", "CommandPaletteItem",
  "CommandPaletteGroup", "CommandPaletteFooter", "CommandPaletteEmpty", "useCommandPaletteContext"] as const) {
  if (root[name] === undefined || root[name] !== palette[name]) throw Error("Different palette exports: " + name);
}

const commands = [
  {id: "overview", label: "Overview", shortcut: "O"},
  {id: "save", label: "Save", shortcut: "S", auxiliaryData: {group: "File"}},
];
let previous: CommandPaletteContextValue | null = null;

function Input(props: {name: string}) {
  const ctx = palette.useCommandPaletteContext();
  if (!ctx) return <Text>Missing input context</Text>;
  if (props.name === "B") {
    return <TextInput label="Custom B query" isLabelHidden value={ctx.search}
      onChange={ctx.setSearch} onKeyDown={ctx.onKeyDown} />;
  }
  return <CommandPaletteInput label={props.name + " query"} value={ctx.search}
    onValueChange={ctx.setSearch} />;
}

function Footer(props: {name: string}) {
  const ctx = useCommandPaletteContext();
  if (!ctx) return <Text>Missing footer context</Text>;
  return <View>
    <Text>{props.name + " state " + JSON.stringify([ctx.search, ctx.value, ctx.highlightedIndex,
      ctx.isOpen, ctx.isBusy, ctx.selectableItems.map(item => item.value),
      ctx.searchResults.map(item => item.id), ctx.searchResults.every(item => commands.some(x => x === item))])}</Text>
    <View testID={props.name + "-ids"} accessibilityLabel={ctx.listId + " " + ctx.getItemId(0)} />
    <Button label={props.name + " highlight"} onClick={() => ctx.setHighlightedIndex(1)} />
    <Button label={props.name + " select"} onClick={() => ctx.selectItem("save")} />
    <Button label={props.name + " keys"} onClick={() => {
      ctx.onKeyDown({key: "PageUp"});
      ctx.onKeyDown({key: "Enter", defaultPrevented: true});
      ctx.onKeyDown({key: "Enter", nativeEvent: {isComposing: true}});
    }} />
    <Button label={props.name + " close"} onClick={() => { previous = ctx; ctx.onClose(); }} />
  </View>;
}

function CommandLabel(props: {name: string; shortcut: string}) {
  const palette = useCommandPaletteContext();
  return <Text>{palette ? props.name + " " + props.shortcut : "Missing option context"}</Text>;
}

function Panel(props: {name: string}) {
  const open = signal(true);
  const chosen = signal("none");
  const controlled = signal<string | undefined>(undefined);
  const waiting = signal(false);
  const observed = signal("");
  let finish: (() => void) | undefined;
  const PanelComponent = props.name === "A" ? CommandPalette : palette.CommandPalette;
  const source = {
    bootstrap: () => commands,
    search(term: string) {
      if (term === "wait") return new Promise<typeof commands>(resolve => {
        finish = () => { waiting.set(false); resolve(commands); };
        waiting.set(true);
      });
      return commands.filter(item => item.label.toLowerCase().includes(term.toLowerCase()));
    },
  };
  return <View style={{flex: 1, minWidth: 0}}>
    {open() ? <PanelComponent isOpen isInline width="100%" searchSource={source} onOpenChange={open.set}
      contextListId={props.name === "A" ? "file-commands" : undefined}
      onContextChange={snapshot => observed.set(snapshot.search)}
      value={controlled()} onValueChange={chosen.set} input={<Input name={props.name} />} footer={<Footer name={props.name} />}
      renderItem={item => <CommandLabel name={props.name} shortcut={item.shortcut} />} /> : null}
    {waiting() ? <Button label={props.name + " finish"} onClick={() => finish?.()} /> : null}
    <Button label={props.name + " control"} onClick={() => controlled.set("overview")} />
    <Text>{props.name + " chosen " + chosen()}</Text>
    <Text>{props.name + " observed [" + observed() + "]"}</Text>
  </View>;
}

function App() {
  return <Scroll style={{flex: 1}}>
    <Text>{useCommandPaletteContext() === null ? "Outside palette" : "Leaked context"}</Text>
    <Button label="Use old context" onClick={() => previous?.setValue("stale")} />
    <View style={{flexDirection: "row"}}><Panel name="A"/><Panel name="B"/></View>
  </Scroll>;
}
mount(App);
