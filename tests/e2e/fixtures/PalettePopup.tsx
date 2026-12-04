import { mount, signal, Text, View } from "nsh";
import { Button, CommandPaletteInput } from "astryx-nsh";
import { CommandPalette } from "astryx-nsh/CommandPalette";

const files = [{id: "read", label: "Read file"}];
const source = {bootstrap: () => files, search: () => files};

function App() {
  const open = signal(false);
  return <View>
    <Button label="Toggle caller popup" onClick={() => open.set(!open())} />
    <CommandPaletteInput hasAutoFocus={false} label="Fallback name" aria-label="File finder"
      aria-controls={open() ? "files" : undefined} aria-expanded={open() || undefined} />
    <CommandPaletteInput hasAutoFocus={false} label="Explicit closed" aria-expanded="false"
      aria-controls="files" aria-activedescendant="read" aria-autocomplete="both" aria-haspopup="listbox" />
    <CommandPaletteInput hasAutoFocus={false} label="Controls only" aria-controls="files" />
    <CommandPaletteInput hasAutoFocus={false} label="Owns only" aria-owns="files" />
    <CommandPaletteInput hasAutoFocus={false} label="Explicit combo" role="combobox" />
    <CommandPaletteInput hasAutoFocus={false} label="Native popup" role="combobox"
      popup={{expanded: open(), hasListbox: true}} />
    <CommandPaletteInput hasAutoFocus={false} label="Plain field" aria-haspopup="false" />
    <CommandPaletteInput hasAutoFocus={false} label="Explicit text" role="textbox" aria-controls="files" />
    <CommandPaletteInput hasAutoFocus={false} label="Dialog trigger" aria-haspopup="dialog" />
    <View nativeID="files" role="listbox" accessibilityLabel="Caller results">
      <View nativeID="read" role="option" accessibilityLabel="Read"><Text>Read</Text></View>
    </View>
    <CommandPalette isInline isOpen searchSource={source} input={
      <CommandPaletteInput hasAutoFocus={false} label="Unused" aria-label="Palette field" role="searchbox"
        aria-expanded={false} aria-controls="files" aria-activedescendant="read" />
    } />
  </View>;
}
mount(App);
