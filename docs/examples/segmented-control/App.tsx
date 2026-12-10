import { mount, signal, View } from "nsh";
import { SegmentedControl, SegmentedControlItem } from "astryx-nsh";

function App() {
  const value = signal("grid");

  return (
    <View class="p-6">
      <SegmentedControl
        value={value()}
        onChange={(next) => value.set(next)}
        label="View mode"
      >
        <SegmentedControlItem value="grid" label="Grid" />
        <SegmentedControlItem value="list" label="List" />
        <SegmentedControlItem value="table" label="Table" />
      </SegmentedControl>
    </View>
  );
}

mount(App);
