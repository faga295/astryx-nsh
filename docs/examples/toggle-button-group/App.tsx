import { mount, signal, View } from "nsh";
import { ToggleButton, ToggleButtonGroup } from "astryx-nsh";

function App() {
  const view = signal<string | null>("grid");
  return (
    <View class="p-6">
      <ToggleButtonGroup
        label="View mode"
        value={view()}
        onChange={(next) => view.set(next as string | null)}
      >
        <ToggleButton value="list" label="List" />
        <ToggleButton value="grid" label="Grid" />
        <ToggleButton value="board" label="Board" />
      </ToggleButtonGroup>
    </View>
  );
}

mount(App);
