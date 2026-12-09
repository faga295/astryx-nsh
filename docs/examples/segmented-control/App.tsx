import { mount, signal, View } from "nsh";
import { SegmentedControl, SegmentedControlItem } from "astryx-nsh";

function App() {
  const value = signal("option-1");
  return (
    <View class="p-6">
      <SegmentedControl
        label="Range"
        value={value()}
        onChange={(next) => value.set(next)}
      >
        <SegmentedControlItem value="option-1" label="Day" />
        <SegmentedControlItem value="option-2" label="Week" />
      </SegmentedControl>
    </View>
  );
}

mount(App);
