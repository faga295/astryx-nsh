import { mount, signal, Text, View } from "nsh";
import { Checkbox } from "astryx-nsh";

function App() {
  const enabled = signal(false);
  const mixed = signal(true);
  const allSelected = signal(false);
  return (
    <View class="flex-1 gap-4 p-6">
      <Checkbox
        label="Notifications"
        checked={enabled()}
        onChange={({ checked }) => enabled.set(checked)}
      />
      <Text>{enabled() ? "On" : "Off"}</Text>
      <Checkbox
        label="Select all files"
        size="sm"
        checked={allSelected()}
        indeterminate={mixed()}
        onChange={({ checked }) => {
          allSelected.set(checked);
          mixed.set(false);
        }}
      />
      <Checkbox label="Required by your organization" checked disabled />
    </View>
  );
}

mount(App);
