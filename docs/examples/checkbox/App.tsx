import { mount, signal, View } from "nsh";
import { CheckboxInput } from "astryx-nsh";

function App() {
  const value = signal(true);

  return (
    <View class="p-6">
      <CheckboxInput
        label="Add to calendar"
        value={value()}
        onChange={(checked) => value.set(checked)}
      />
    </View>
  );
}

mount(App);
