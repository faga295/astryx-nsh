import {mount, signal, Text, View, type ViewRef} from "nsh";
import {Button, CommandPaletteItem as RootItem} from "astryx-nsh";
import {CommandPaletteItem, CommandPaletteList} from "astryx-nsh/CommandPalette";

const domAttributes = {id: "standalone-alias", "aria-label": "Via ARIA", "data-kind": "command"};

function App() {
  const name = signal<string | undefined>("Open settings");
  const shown = signal(true);
  const disabled = signal(false);
  const entry = signal("none");
  const chosen = signal("none");
  const measured = signal("");
  const option = signal<ViewRef | undefined>(undefined);
  return <View style={{width: 320, gap: 4}}>
    <Button label="Rename option" onClick={() => name.set(name() === "Open settings" ? "Preferences" : undefined)} />
    <Button label="Toggle disabled" onClick={() => disabled.set(!disabled())} />
    <Button label="Toggle option" onClick={() => shown.set(!shown())} />
    <Button label="Measure option" onClick={async () => {
      const result = await option()?.measure();
      measured.set(result ? Math.round(result.bounds.size.width) + "x" + Math.round(result.bounds.size.height) : "unmounted");
    }} />
    <CommandPaletteList label="Actions">
      {shown() ? <CommandPaletteItem value="settings" isDisabled={disabled()} accessibilityLabel={name()} testID="settings-option"
        ref={node => option.set(node)} className="w-[190px]" style={{height: 42, flexShrink: 0}}
        onMouseEnter={event => entry.set([
          event.pointerType, event.type, event.currentTarget === option(),
          event.position.x >= 0 && event.position.y >= 0,
          event.shiftKey === event.modifiers.shift, event.shiftKey,
        ].join(" "))} onSelect={chosen.set}>
        <Text>Settings icon</Text>
      </CommandPaletteItem> : null}
      <CommandPaletteItem value="alias" accessibilityLabel="Fallback name" {...domAttributes}>
        <Text>Alias content</Text>
      </CommandPaletteItem>
      <RootItem value="back" accessibilityLabel="Back to files" onSelect={chosen.set}><Text>Back</Text></RootItem>
    </CommandPaletteList>
    <View testID="option-owner" role="group" accessibilityLabel="Option owner" accessibilityControls={shown() ? option() : undefined} />
    <Text>{"Pointer " + entry()}</Text>
    <Text>{"Chosen " + chosen()}</Text>
    <Text>{"Measured " + measured()}</Text>
  </View>;
}

mount(App);
