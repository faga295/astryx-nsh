import { mount, signal, View } from "nsh";
import { ToggleButton, ToggleButtonGroup } from "astryx-nsh";

function App() {
  const formatting = signal<string[]>(["bold"]);
  return <View class="p-6">
    <ToggleButtonGroup
      label="Text formatting"
      type="multiple"
      value={formatting()}
      onChange={next => formatting.set((next as string[] | null) ?? [])}
    >
      <ToggleButton label="Bold" value="bold" />
      <ToggleButton label="Italic" value="italic" />
      <ToggleButton label="Underline" value="underline" />
    </ToggleButtonGroup>
  </View>;
}

mount(App);
